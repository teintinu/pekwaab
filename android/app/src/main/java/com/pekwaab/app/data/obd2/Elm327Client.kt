package com.pekwaab.app.data.obd2

import java.util.Locale

/** Snapshot of the standard PIDs the dashboard polls. */
data class Obd2Telemetry(
    val speedKmh: Double? = null,
    val rpm: Double? = null,
    val fuelPercent: Double? = null,
    val coolantC: Double? = null,
    val voltage: Double? = null,
    /**
     * Battery state of charge, when the vehicle exposes it through a manufacturer-specific PID.
     *
     * No standard PID carries it, so [Elm327Client] leaves this `null`; the sync falls back to the
     * last saved profile's state of charge.
     */
    val socPercent: Double? = null,
)

/**
 * ELM327 command layer on top of an [Obd2Transport].
 *
 * Adapter responses are noisy: with echo on they repeat the command, protocol auto-detection emits
 * `SEARCHING...`/`BUS INIT`, every response ends with the `>` prompt and unsupported PIDs answer
 * `NO DATA` or `?`. All of that is normalized here so the UI only sees numbers, and so the parsing
 * can be unit tested with a fake transport.
 *
 * A `null` result means "the vehicle did not answer this PID", which is normal for PIDs a car does
 * not implement.
 */
class Elm327Client(private val transport: Obd2Transport) {

    /** Sends the ELM327 initialization sequence: reset, echo off, linefeeds off, auto protocol. */
    suspend fun initialize() {
        // ATZ answers with the adapter banner (for example "ELM327 v1.5") or "OK"; both mean alive.
        transport.command("ATZ")
        transport.command("ATE0")
        transport.command("ATL0")
        transport.command("ATSP0")
    }

    /** Vehicle speed, PID `01 0D`, in km/h. */
    suspend fun readSpeedKmh(): Double? = readPid(PID_SPEED)?.firstOrNull()?.toDouble()

    /** Engine speed, PID `01 0C`, in rpm: `((A * 256) + B) / 4`. */
    suspend fun readRpm(): Double? =
        readPid(PID_RPM)?.takeIf { it.size >= 2 }?.let { ((it[0] shl 8) or it[1]) / 4.0 }

    /** Fuel tank level, PID `01 2F`, as a percentage of the full range (A / 255). */
    suspend fun readFuelPercent(): Double? =
        readPid(PID_FUEL_LEVEL)?.firstOrNull()?.let { it * 100.0 / 255.0 }

    /** Engine coolant temperature, PID `01 05`, in degrees Celsius (A - 40). */
    suspend fun readCoolantC(): Double? = readPid(PID_COOLANT)?.firstOrNull()?.let { it - 40.0 }

    /** Adapter-measured battery voltage, `AT RV`, in volts. */
    suspend fun readVoltage(): Double? {
        val lines = cleanedLines(COMMAND_VOLTAGE, transport.command(COMMAND_VOLTAGE))
        for (line in lines) {
            VOLTAGE.find(line)?.groupValues?.get(1)?.let { value ->
                return value.replace(',', '.').toDoubleOrNull()
            }
            line.replace(',', '.').toDoubleOrNull()?.let { return it }
        }
        return null
    }

    /** Stored diagnostic trouble codes, mode `03`, decoded to strings such as `P0133`. */
    suspend fun readDtcs(): List<String> {
        val data = extractData(COMMAND_DTC, transport.command(COMMAND_DTC), MODE_DTC)
            ?: return emptyList()
        if (data.isEmpty()) return emptyList()
        val count = data[0]
        val body = data.drop(1)
        val codes = mutableListOf<String>()
        for (index in 0 until count) {
            val high = body.getOrNull(index * 2) ?: break
            val low = body.getOrNull(index * 2 + 1) ?: break
            // Unused slots are zero-filled by the ECU.
            if (high == 0 && low == 0) break
            codes += decodeDtc(high, low)
        }
        return codes
    }

    /** Reads every dashboard value in one pass. Exceptions are reserved for link failures. */
    suspend fun readTelemetry(): Obd2Telemetry = Obd2Telemetry(
        speedKmh = readSpeedKmh(),
        rpm = readRpm(),
        fuelPercent = readFuelPercent(),
        coolantC = readCoolantC(),
        voltage = readVoltage(),
    )

    private suspend fun readPid(pid: Int): List<Int>? {
        val command = PID_REQUEST_MODE.toString(16).uppercase(Locale.US).padStart(2, '0') +
            pid.toString(16).uppercase(Locale.US).padStart(2, '0')
        return extractData(command, transport.command(command), PID_RESPONSE_MODE, pid)
    }

    private companion object {
        const val PID_COOLANT = 0x05
        const val PID_RPM = 0x0C
        const val PID_SPEED = 0x0D
        const val PID_FUEL_LEVEL = 0x2F

        /** Requested mode: `01`, current powertrain data. */
        const val PID_REQUEST_MODE = 0x01

        /** Response mode for [PID_REQUEST_MODE]: `41`. */
        const val PID_RESPONSE_MODE = 0x41

        /** Response mode for a stored DTC request (`03`): `43`. */
        const val MODE_DTC = 0x43

        const val COMMAND_VOLTAGE = "ATRV"
        const val COMMAND_DTC = "03"

        val VOLTAGE = Regex("""(-?\d+(?:[.,]\d+)?)\s*V""", RegexOption.IGNORE_CASE)
        val WHITESPACE = Regex("""\s+""")
        val HEX = Regex("""[0-9A-F]+""")

        /** Lines the adapter emits around a response; they carry no data. */
        val IGNORED_PREFIXES = listOf("SEARCHING", "BUS INIT", "STOPPED", "WAITING")

        val NO_DATA_MARKERS = setOf("NO DATA", "NODATA", "?")

        fun normalize(value: String): String = value.uppercase(Locale.US).replace(" ", "")

        /**
         * Splits a raw response into normalized lines: prompt and echo removed, adapter chatter
         * dropped, everything uppercased.
         */
        fun cleanedLines(command: String, raw: String): List<String> {
            val echo = normalize(command)
            return raw.replace("\r\n", "\n")
                .replace('\r', '\n')
                .lineSequence()
                .map { it.trim().removeSuffix(">").trim() }
                .filter { it.isNotEmpty() }
                .filterNot { normalize(it) == echo }
                .filterNot { line -> IGNORED_PREFIXES.any { normalize(line).startsWith(it) } }
                .map { it.uppercase(Locale.US) }
                .toList()
        }

        /**
         * Returns the data bytes that follow `mode` (and `pid`, when given) in a response.
         *
         * Lines are tried one by one first; some clones split a frame over several lines, so the
         * concatenation of all lines is the fallback.
         */
        fun extractData(command: String, raw: String, mode: Int, pid: Int? = null): List<Int>? {
            val parsed = cleanedLines(command, raw)
                .filterNot { it in NO_DATA_MARKERS }
                .mapNotNull { bytesOf(it) }
            if (parsed.isEmpty()) return null
            parsed.forEach { line -> findPayload(line, mode, pid)?.let { return it } }
            if (parsed.size > 1) findPayload(parsed.flatten(), mode, pid)?.let { return it }
            return null
        }

        fun findPayload(bytes: List<Int>, mode: Int, pid: Int?): List<Int>? {
            for (index in bytes.indices) {
                if (bytes[index] != mode) continue
                if (pid != null) {
                    if (bytes.getOrNull(index + 1) != pid) continue
                    return bytes.drop(index + 2).ifEmpty { null }
                }
                return bytes.drop(index + 1).ifEmpty { null }
            }
            return null
        }

        /**
         * Parses one line of hex tokens into bytes. An 11-bit CAN header (`7E8`) or an ISO-TP frame
         * prefix is a three-character first token and is skipped; packed tokens (`410D32`) work too.
         */
        fun bytesOf(line: String): List<Int>? {
            val tokens = line.split(WHITESPACE).filter { it.isNotEmpty() }
            if (tokens.isEmpty()) return null
            val body = if (tokens.first().length == 3 && HEX.matches(tokens.first())) {
                tokens.drop(1)
            } else {
                tokens
            }
            val bytes = ArrayList<Int>(body.size * 2)
            for (token in body) {
                if (token.length % 2 != 0 || !HEX.matches(token)) return null
                var offset = 0
                while (offset < token.length) {
                    bytes += token.substring(offset, offset + 2).toInt(16)
                    offset += 2
                }
            }
            return bytes.ifEmpty { null }
        }

        fun decodeDtc(high: Int, low: Int): String {
            val letter = when ((high shr 6) and 0x03) {
                0 -> 'P'
                1 -> 'C'
                2 -> 'B'
                else -> 'U'
            }
            val first = (high shr 4) and 0x03
            val second = high and 0x0F
            val third = (low shr 4) and 0x0F
            val fourth = low and 0x0F
            return buildString {
                append(letter)
                append(first.toString(16).uppercase(Locale.US))
                append(second.toString(16).uppercase(Locale.US))
                append(third.toString(16).uppercase(Locale.US))
                append(fourth.toString(16).uppercase(Locale.US))
            }
        }
    }
}
