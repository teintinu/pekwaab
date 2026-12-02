package com.pekwaab.app.data.obd2

import android.content.Context
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/** UI snapshot of the OBD-II link and the last telemetry read. */
data class Obd2State(
    val link: LinkState = LinkState.Idle,
    val scanning: Boolean = false,
    val connecting: Boolean = false,
    val adapterName: String? = null,
    val adapterAddress: String? = null,
    /** Last adapter that connected successfully; used to offer a reconnect after a restart. */
    val savedAddress: String? = null,
    val savedName: String? = null,
    val telemetry: Obd2Telemetry = Obd2Telemetry(),
    val dtcs: List<String> = emptyList(),
    val updatedAtMs: Long? = null,
    val error: String? = null,
) {
    val connected: Boolean get() = link is LinkState.Connected
}

/**
 * Owns the Bluetooth link and the polling loop, and remembers the last adapter address.
 *
 * Connection and polling live here rather than in a screen ViewModel so switching tabs does not
 * drop the link. The last address is stored in `SharedPreferences` (a single pair of values does
 * not justify a DataStore dependency) and offered again as "Reconnect".
 */
class Obd2Repository(context: Context) {

    private val appContext = context.applicationContext
    private val prefs = appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    private val _state = MutableStateFlow(Obd2State())
    val state: StateFlow<Obd2State> = _state.asStateFlow()

    private var transport: Obd2Transport? = null
    private var pollJob: Job? = null
    private var linkJob: Job? = null

    init {
        val address = prefs.getString(KEY_ADDRESS, null)
        if (address != null) {
            _state.update {
                it.copy(savedAddress = address, savedName = prefs.getString(KEY_NAME, null))
            }
        }
    }

    /** Scans for nearby adapters. Errors are reported through [Obd2State.error]. */
    suspend fun scan(): List<BleObd2Transport.Target> {
        _state.update { it.copy(scanning = true, error = null) }
        return try {
            BleObd2Transport.scan(appContext)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            _state.update { it.copy(error = e.message ?: "Could not scan for adapters") }
            emptyList()
        } finally {
            _state.update { it.copy(scanning = false) }
        }
    }

    /** Connects to [target], initializes the ELM327 and starts polling telemetry. */
    suspend fun connect(target: BleObd2Transport.Target) {
        disconnect()
        _state.update {
            it.copy(
                link = LinkState.Connecting(target.name),
                connecting = true,
                error = null,
                adapterName = target.name,
                adapterAddress = target.address,
                telemetry = Obd2Telemetry(),
                dtcs = emptyList(),
                updatedAtMs = null,
            )
        }
        val newTransport = BleObd2Transport(appContext, target)
        try {
            newTransport.connect()
            val client = Elm327Client(newTransport)
            client.initialize()
            transport = newTransport
            linkJob = scope.launch {
                newTransport.state.collect { link -> onLinkState(link) }
            }
            prefs.edit()
                .putString(KEY_ADDRESS, target.address)
                .putString(KEY_NAME, target.name)
                .apply()
            _state.update {
                it.copy(
                    connecting = false,
                    link = LinkState.Connected(target.name, target.address),
                    adapterName = target.name,
                    adapterAddress = target.address,
                    savedAddress = target.address,
                    savedName = target.name,
                    error = null,
                )
            }
            startPolling(client)
        } catch (e: CancellationException) {
            runCatching { newTransport.disconnect() }
            throw e
        } catch (e: Exception) {
            runCatching { newTransport.disconnect() }
            val message = e.message ?: "Could not connect to the adapter"
            _state.update {
                it.copy(connecting = false, link = LinkState.Error(message), error = message)
            }
        }
    }

    /** Reconnects to the last adapter. Returns `false` when there is no saved adapter. */
    suspend fun reconnect(): Boolean {
        val address = state.value.savedAddress ?: return false
        connect(BleObd2Transport.Target(address, state.value.savedName))
        return state.value.connected
    }

    /** Closes the link and clears live values, keeping the saved adapter for a later reconnect. */
    suspend fun disconnect() {
        stopPolling()
        linkJob?.cancel()
        linkJob = null
        val current = transport
        transport = null
        runCatching { current?.disconnect() }
        _state.update {
            it.copy(
                link = LinkState.Disconnected,
                connecting = false,
                telemetry = Obd2Telemetry(),
                dtcs = emptyList(),
                updatedAtMs = null,
            )
        }
    }

    fun clearError() = _state.update { it.copy(error = null) }

    private fun onLinkState(link: LinkState) {
        _state.update { current ->
            when (link) {
                is LinkState.Error -> current.copy(link = link, error = link.message)
                LinkState.Disconnected -> current.copy(
                    link = link,
                    telemetry = Obd2Telemetry(),
                    dtcs = emptyList(),
                    updatedAtMs = null,
                )
                else -> current.copy(link = link)
            }
        }
        if (link is LinkState.Error || link is LinkState.Disconnected) {
            stopPolling()
        }
    }

    private fun startPolling(client: Elm327Client) {
        stopPolling()
        pollJob = scope.launch {
            var cycles = 0
            var failures = 0
            while (isActive) {
                try {
                    val telemetry = client.readTelemetry()
                    failures = 0
                    _state.update {
                        it.copy(telemetry = telemetry, updatedAtMs = System.currentTimeMillis())
                    }
                    if (cycles % DTC_EVERY_CYCLES == 0) {
                        val dtcs = client.readDtcs()
                        _state.update { it.copy(dtcs = dtcs) }
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    failures++
                    if (failures >= MAX_CONSECUTIVE_FAILURES) {
                        val message = e.message ?: "Lost the connection to the adapter"
                        _state.update {
                            it.copy(link = LinkState.Error(message), error = message)
                        }
                        break
                    }
                }
                cycles++
                delay(POLL_INTERVAL_MS)
            }
        }
    }

    private fun stopPolling() {
        pollJob?.cancel()
        pollJob = null
    }

    private companion object {
        const val PREFS_NAME = "obd2"
        const val KEY_ADDRESS = "last_adapter_address"
        const val KEY_NAME = "last_adapter_name"

        const val POLL_INTERVAL_MS = 1_000L
        const val DTC_EVERY_CYCLES = 20
        const val MAX_CONSECUTIVE_FAILURES = 3
    }
}
