package com.pekwaab.app.data.obd2

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * ELM327 protocol tests against a fake transport: no Bluetooth, no device, no Android runtime.
 *
 * The fixtures reproduce what real clones send: echoed commands, `SEARCHING...`, the `>` prompt,
 * `NO DATA`, `?`, CAN headers and frames split across lines.
 */
class Elm327ClientTest {

    private class FakeTransport(private val replies: Map<String, String> = emptyMap()) : Obd2Transport {
        val commands = mutableListOf<String>()
        var defaultReply: String = "NO DATA"

        override val state: Flow<LinkState> = MutableStateFlow<LinkState>(LinkState.Idle)

        override suspend fun connect() = Unit

        override suspend fun disconnect() = Unit

        override suspend fun command(text: String): String {
            commands += text
            return replies[text] ?: defaultReply
        }
    }

    private fun client(replies: Map<String, String>) = Elm327Client(FakeTransport(replies))

    @Test
    fun `initialize sends the AT sequence in order`() = runBlocking {
        val transport = FakeTransport()
        Elm327Client(transport).initialize()

        assertEquals(listOf("ATZ", "ATE0", "ATL0", "ATSP0"), transport.commands)
    }

    @Test
    fun `speed strips the echoed command and prompt`() = runBlocking {
        val client = client(mapOf("010D" to "010D\r41 0D 32\r\r>"))

        assertEquals(50.0, client.readSpeedKmh()!!, 0.001)
    }

    @Test
    fun `speed ignores SEARCHING and BUS INIT chatter`() = runBlocking {
        val client = client(mapOf("010D" to "SEARCHING...\rBUS INIT: OK\r41 0D 1E\r\r>"))

        assertEquals(30.0, client.readSpeedKmh()!!, 0.001)
    }

    @Test
    fun `NO DATA means the PID is unavailable`() = runBlocking {
        val transport = FakeTransport(mapOf("010D" to "010D\rNO DATA\r\r>"))

        assertNull(Elm327Client(transport).readSpeedKmh())
        assertEquals("010D", transport.commands.single())
    }

    @Test
    fun `a question mark means the adapter rejected the PID`() = runBlocking {
        val client = client(mapOf("010C" to "010C\r?\r\r>"))

        assertNull(client.readRpm())
    }

    @Test
    fun `rpm uses the sixteen bit formula`() = runBlocking {
        // 0x1A 0xF8 -> (26 * 256 + 248) / 4 = 1726 rpm.
        val client = client(mapOf("010C" to "41 0C 1A F8\r\r>"))

        assertEquals(1726.0, client.readRpm()!!, 0.001)
    }

    @Test
    fun `coolant subtracts forty degrees`() = runBlocking {
        val client = client(mapOf("0105" to "41 05 7B\r\r>"))

        assertEquals(83.0, client.readCoolantC()!!, 0.001)
    }

    @Test
    fun `fuel level is a ratio of 255`() = runBlocking {
        // 0x80 / 255 = 50.196 %.
        val client = client(mapOf("012F" to "41 2F 80\r\r>"))

        assertEquals(50.196, client.readFuelPercent()!!, 0.01)
    }

    @Test
    fun `voltage parses the AT RV reply`() = runBlocking {
        val client = client(mapOf("ATRV" to "12.6V\r\r>"))

        assertEquals(12.6, client.readVoltage()!!, 0.001)
    }

    @Test
    fun `voltage accepts a reply without the unit`() = runBlocking {
        val client = client(mapOf("ATRV" to "13,8\r\r>"))

        assertEquals(13.8, client.readVoltage()!!, 0.001)
    }

    @Test
    fun `dtcs are decoded with their letter and digits`() = runBlocking {
        val client = client(mapOf("03" to "43 02 01 33 03 01 00 00\r\r>"))

        assertEquals(listOf("P0133", "P0301"), client.readDtcs())
    }

    @Test
    fun `a zero dtc count means no codes`() = runBlocking {
        val client = client(mapOf("03" to "43 00 00 00 00 00 00\r\r>"))

        assertTrue(client.readDtcs().isEmpty())
    }

    @Test
    fun `no dtc data means no codes`() = runBlocking {
        val client = client(mapOf("03" to "NO DATA\r\r>"))

        assertTrue(client.readDtcs().isEmpty())
    }

    @Test
    fun `a frame split over several lines is joined`() = runBlocking {
        val client = client(mapOf("010D" to "41 0D\r32\r>"))

        assertEquals(50.0, client.readSpeedKmh()!!, 0.001)
    }

    @Test
    fun `an eleven bit CAN header is ignored`() = runBlocking {
        val client = client(mapOf("010D" to "7E8 03 41 0D 32 00 00\r\r>"))

        assertEquals(50.0, client.readSpeedKmh()!!, 0.001)
    }

    @Test
    fun `a packed response without spaces is parsed`() = runBlocking {
        val client = client(mapOf("010D" to "410D32\r\r>"))

        assertEquals(50.0, client.readSpeedKmh()!!, 0.001)
    }

    @Test
    fun `telemetry reads every dashboard value`() = runBlocking {
        val client = client(
            mapOf(
                "010D" to "41 0D 50\r\r>",
                "010C" to "41 0C 0F A0\r\r>",
                "012F" to "41 2F FF\r\r>",
                "0105" to "41 05 5A\r\r>",
                "ATRV" to "14.1V\r\r>",
            ),
        )

        val telemetry = client.readTelemetry()

        assertEquals(80.0, telemetry.speedKmh!!, 0.001)
        assertEquals(1000.0, telemetry.rpm!!, 0.001)
        assertEquals(100.0, telemetry.fuelPercent!!, 0.01)
        assertEquals(50.0, telemetry.coolantC!!, 0.001)
        assertEquals(14.1, telemetry.voltage!!, 0.001)
    }
}
