package com.pekwaab.app.data.obd2

import android.annotation.SuppressLint
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCallback
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattDescriptor
import android.bluetooth.BluetoothManager
import android.bluetooth.BluetoothProfile
import android.bluetooth.BluetoothStatusCodes
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.os.Build
import com.pekwaab.app.util.hasObd2ConnectPermission
import com.pekwaab.app.util.hasObd2Permissions
import java.util.Locale
import java.util.UUID
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicReference
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withTimeout

/**
 * ELM327-class Bluetooth LE transport.
 *
 * Adapters expose a UART-like pair of characteristics: command writes go to FFE1 (or FFF1 on some
 * clones) and responses arrive as notifications from the same characteristic. Only one command may
 * be in flight at a time; [SerialCommandChannel] enforces that with a mutex and a per-command
 * timeout.
 */
class BleObd2Transport(
    context: Context,
    private val target: Target,
    commandTimeoutMs: Long = SerialCommandChannel.DEFAULT_TIMEOUT_MS,
) : Obd2Transport {

    /** A discovered adapter: the address is used to connect, the name is only shown to the user. */
    data class Target(val address: String, val name: String?)

    private val appContext = context.applicationContext
    private val _state = MutableStateFlow<LinkState>(LinkState.Idle)
    override val state: Flow<LinkState> = _state.asStateFlow()

    private val channel = SerialCommandChannel(commandTimeoutMs) { command -> exchange(command) }

    private var gatt: BluetoothGatt? = null
    private var characteristic: BluetoothGattCharacteristic? = null
    private var pending: CompletableDeferred<String>? = null
    private val buffer = StringBuilder()
    private var connection: CompletableDeferred<Unit>? = null
    private var discovery: CompletableDeferred<Unit>? = null
    private var descriptorWrite: CompletableDeferred<Unit>? = null
    private var closing = false

    override suspend fun connect() {
        if (gatt != null) closeGatt()
        _state.value = LinkState.Connecting(target.name)
        try {
            connectInternal()
        } catch (e: Exception) {
            closeGatt()
            _state.value = LinkState.Error(e.message ?: "Could not connect to the adapter")
            throw e
        }
    }

    override suspend fun command(text: String): String = channel.execute(text)

    override suspend fun disconnect() {
        closing = true
        try {
            pending?.completeExceptionally(Obd2Exception("The adapter disconnected"))
            pending = null
            characteristic = null
            closeGatt()
        } finally {
            _state.value = LinkState.Disconnected
            closing = false
        }
    }

    @SuppressLint("MissingPermission")
    private suspend fun connectInternal() {
        val adapter = appContext.getSystemService(BluetoothManager::class.java)?.adapter
            ?: throw Obd2Exception("Bluetooth is not available on this device")
        if (!appContext.hasObd2ConnectPermission()) {
            throw Obd2Exception("Bluetooth permission is required to connect to the adapter")
        }
        if (!adapter.isEnabled) {
            throw Obd2Exception("Bluetooth is turned off")
        }
        val device = try {
            adapter.getRemoteDevice(target.address)
        } catch (e: IllegalArgumentException) {
            throw Obd2Exception("Invalid adapter address ${target.address}", e)
        }
        val connected = CompletableDeferred<Unit>()
        val discovered = CompletableDeferred<Unit>()
        connection = connected
        discovery = discovered
        val activeGatt = device.connectGatt(appContext, false, callback, BluetoothDevice.TRANSPORT_LE)
            ?: throw Obd2Exception("Could not start the Bluetooth connection")
        gatt = activeGatt
        await(connected, CONNECT_TIMEOUT_MS, "Timed out connecting to ${target.name ?: target.address}")
        if (!activeGatt.discoverServices()) {
            throw Obd2Exception("Could not discover the adapter services")
        }
        await(discovered, DISCOVERY_TIMEOUT_MS, "Timed out discovering the adapter services")
        val writable = findCharacteristic(activeGatt)
            ?: throw Obd2Exception("The adapter does not expose the FFE1/FFF1 characteristic")
        enableNotifications(activeGatt, writable)
        characteristic = writable
        _state.value = LinkState.Connected(target.name, target.address)
    }

    private suspend fun await(deferred: CompletableDeferred<Unit>, timeoutMs: Long, message: String) {
        try {
            withTimeout(timeoutMs) { deferred.await() }
        } catch (e: TimeoutCancellationException) {
            throw Obd2Exception(message, e)
        }
    }

    private suspend fun exchange(command: String): String {
        val activeGatt = gatt ?: throw Obd2Exception("The adapter is not connected")
        val writable = characteristic ?: throw Obd2Exception("The adapter is not ready")
        val deferred = CompletableDeferred<String>()
        synchronized(buffer) {
            buffer.setLength(0)
            pending = deferred
        }
        val payload = (command + CARRIAGE_RETURN).toByteArray(Charsets.US_ASCII)
        val written = try {
            write(activeGatt, writable, payload)
        } catch (e: SecurityException) {
            synchronized(buffer) { pending = null }
            throw Obd2Exception("Bluetooth permission is required to talk to the adapter", e)
        }
        if (!written) {
            synchronized(buffer) { pending = null }
            throw Obd2Exception("Could not write \"$command\" to the adapter")
        }
        return try {
            deferred.await()
        } finally {
            synchronized(buffer) { if (pending === deferred) pending = null }
        }
    }

    private fun onPayload(value: ByteArray?) {
        if (value == null || value.isEmpty()) return
        val text = String(value, Charsets.US_ASCII)
        synchronized(buffer) {
            buffer.append(text)
            if (text.contains(PROMPT)) {
                val response = buffer.toString()
                buffer.setLength(0)
                pending?.complete(response)
                pending = null
            }
        }
    }

    @SuppressLint("MissingPermission")
    private fun write(
        gatt: BluetoothGatt,
        characteristic: BluetoothGattCharacteristic,
        payload: ByteArray,
    ): Boolean = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        gatt.writeCharacteristic(
            characteristic,
            payload,
            BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT,
        ) == BluetoothStatusCodes.SUCCESS
    } else {
        @Suppress("DEPRECATION")
        characteristic.writeType = BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT
        @Suppress("DEPRECATION")
        characteristic.value = payload
        @Suppress("DEPRECATION")
        gatt.writeCharacteristic(characteristic)
    }

    @SuppressLint("MissingPermission")
    private suspend fun enableNotifications(
        gatt: BluetoothGatt,
        characteristic: BluetoothGattCharacteristic,
    ) {
        gatt.setCharacteristicNotification(characteristic, true)
        val descriptor = characteristic.getDescriptor(CLIENT_CHARACTERISTIC_CONFIG) ?: return
        val deferred = CompletableDeferred<Unit>()
        descriptorWrite = deferred
        val started = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            gatt.writeDescriptor(descriptor, BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE) ==
                BluetoothStatusCodes.SUCCESS
        } else {
            @Suppress("DEPRECATION")
            descriptor.value = BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE
            @Suppress("DEPRECATION")
            gatt.writeDescriptor(descriptor)
        }
        if (!started) {
            descriptorWrite = null
            return
        }
        try {
            withTimeout(DESCRIPTOR_TIMEOUT_MS) { deferred.await() }
        } catch (e: TimeoutCancellationException) {
            // Some stacks never report the descriptor write. Keep going; a real problem surfaces as
            // a command timeout with a clearer message.
        } finally {
            descriptorWrite = null
        }
    }

    private fun findCharacteristic(gatt: BluetoothGatt): BluetoothGattCharacteristic? {
        for (serviceUuid in SERVICE_UUIDS) {
            val service = gatt.getService(serviceUuid) ?: continue
            for (characteristicUuid in CHARACTERISTIC_UUIDS) {
                service.getCharacteristic(characteristicUuid)?.let { return it }
            }
        }
        // Some clones put FFE1/FFF1 inside a vendor service with a non-standard UUID.
        gatt.services.forEach { service ->
            service.characteristics.forEach { candidate ->
                if (candidate.uuid in CHARACTERISTIC_UUIDS) return candidate
            }
        }
        // Last resort: the first characteristic that can be written and notified.
        return gatt.services.asSequence()
            .flatMap { it.characteristics.asSequence() }
            .firstOrNull { candidate ->
                candidate.properties and (
                    BluetoothGattCharacteristic.PROPERTY_WRITE or
                        BluetoothGattCharacteristic.PROPERTY_WRITE_NO_RESPONSE
                    ) != 0 &&
                    candidate.properties and BluetoothGattCharacteristic.PROPERTY_NOTIFY != 0
            }
    }

    @SuppressLint("MissingPermission")
    private fun closeGatt() {
        val current = gatt ?: return
        gatt = null
        characteristic = null
        runCatching { current.disconnect() }
        runCatching { current.close() }
    }

    private val callback = object : BluetoothGattCallback() {
        @SuppressLint("MissingPermission")
        override fun onConnectionStateChange(gatt: BluetoothGatt, status: Int, newState: Int) {
            when (newState) {
                BluetoothProfile.STATE_CONNECTED -> connection?.complete(Unit)
                BluetoothProfile.STATE_DISCONNECTED -> {
                    val message = if (status == BluetoothGatt.GATT_SUCCESS) {
                        "The adapter disconnected"
                    } else {
                        "Bluetooth connection lost (status $status)"
                    }
                    connection?.completeExceptionally(Obd2Exception(message))
                    discovery?.completeExceptionally(Obd2Exception(message))
                    pending?.completeExceptionally(Obd2Exception(message))
                    pending = null
                    closeGatt()
                    if (!closing) _state.value = LinkState.Disconnected
                }
            }
        }

        override fun onServicesDiscovered(gatt: BluetoothGatt, status: Int) {
            if (status == BluetoothGatt.GATT_SUCCESS) {
                discovery?.complete(Unit)
            } else {
                discovery?.completeExceptionally(
                    Obd2Exception("Service discovery failed (status $status)"),
                )
            }
        }

        override fun onDescriptorWrite(
            gatt: BluetoothGatt,
            descriptor: BluetoothGattDescriptor,
            status: Int,
        ) {
            descriptorWrite?.complete(Unit)
            descriptorWrite = null
        }

        @Suppress("DEPRECATION")
        override fun onCharacteristicChanged(
            gatt: BluetoothGatt,
            characteristic: BluetoothGattCharacteristic,
        ) {
            onPayload(characteristic.value)
        }

        override fun onCharacteristicChanged(
            gatt: BluetoothGatt,
            characteristic: BluetoothGattCharacteristic,
            value: ByteArray,
        ) {
            onPayload(value)
        }
    }

    companion object {
        private val SERVICE_FFE0 = UUID.fromString("0000ffe0-0000-1000-8000-00805f9b34fb")
        private val SERVICE_FFF0 = UUID.fromString("0000fff0-0000-1000-8000-00805f9b34fb")
        private val CHARACTERISTIC_FFE1 = UUID.fromString("0000ffe1-0000-1000-8000-00805f9b34fb")
        private val CHARACTERISTIC_FFF1 = UUID.fromString("0000fff1-0000-1000-8000-00805f9b34fb")
        private val CLIENT_CHARACTERISTIC_CONFIG =
            UUID.fromString("00002902-0000-1000-8000-00805f9b34fb")

        private val SERVICE_UUIDS = listOf(SERVICE_FFE0, SERVICE_FFF0)
        private val CHARACTERISTIC_UUIDS = listOf(CHARACTERISTIC_FFE1, CHARACTERISTIC_FFF1)

        /** Names advertised by common ELM327, OBD-II and V-Link clones. */
        private val NAME_HINTS = listOf("ELM", "OBD", "V-LINK", "VLINK")

        private const val SCAN_TIMEOUT_MS = 8_000L
        private const val CONNECT_TIMEOUT_MS = 15_000L
        private const val DISCOVERY_TIMEOUT_MS = 15_000L
        private const val DESCRIPTOR_TIMEOUT_MS = 3_000L
        private const val CARRIAGE_RETURN = '\r'
        private const val PROMPT = '>'

        /**
         * Scans for BLE adapters named ELM327/OBD/V-Link or advertising service FFE0/FFF0.
         *
         * Scanning without a filter is intentional: many clones only put their name in the scan
         * record, so a name filter would miss them.
         */
        @SuppressLint("MissingPermission")
        suspend fun scan(context: Context, timeoutMs: Long = SCAN_TIMEOUT_MS): List<Target> {
            // CONNECT is needed to read the address/name of each result, SCAN to receive results.
            if (!context.hasObd2Permissions()) {
                throw Obd2Exception("Bluetooth permissions are required to scan for adapters")
            }
            val adapter = context.getSystemService(BluetoothManager::class.java)?.adapter
                ?: throw Obd2Exception("Bluetooth is not available on this device")
            if (!adapter.isEnabled) {
                throw Obd2Exception("Bluetooth is turned off")
            }
            val scanner = adapter.bluetoothLeScanner
                ?: throw Obd2Exception("Bluetooth LE scanning is not available on this device")

            val found = ConcurrentHashMap<String, Target>()
            val failure = AtomicReference<Obd2Exception?>(null)
            val callback = object : ScanCallback() {
                override fun onScanResult(callbackType: Int, result: ScanResult) {
                    result.toTarget()?.let { found[it.address] = it }
                }

                override fun onBatchScanResults(results: MutableList<ScanResult>) {
                    results.forEach { result -> result.toTarget()?.let { found[it.address] = it } }
                }

                override fun onScanFailed(errorCode: Int) {
                    failure.set(Obd2Exception("Bluetooth scan failed (error $errorCode)"))
                }
            }
            val settings = ScanSettings.Builder()
                .setScanMode(ScanSettings.SCAN_MODE_LOW_LATENCY)
                .build()
            scanner.startScan(null, settings, callback)
            try {
                delay(timeoutMs)
            } finally {
                runCatching { scanner.stopScan(callback) }
            }
            failure.get()?.let { throw it }
            return found.values.sortedWith(compareBy({ it.name == null }, { it.name ?: it.address }))
        }

        @SuppressLint("MissingPermission")
        private fun ScanResult.toTarget(): Target? = runCatching {
            val name = scanRecord?.deviceName ?: device.name
            val services = scanRecord?.serviceUuids.orEmpty().map { it.uuid }
            val nameMatches = name
                ?.uppercase(Locale.US)
                ?.let { advertised -> NAME_HINTS.any { advertised.contains(it) } } == true
            val serviceMatches = services.any { it == SERVICE_FFE0 || it == SERVICE_FFF0 }
            if (!nameMatches && !serviceMatches) return@runCatching null
            Target(device.address, name)
        }.getOrNull()
    }
}
