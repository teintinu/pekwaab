package com.pekwaab.app.data.obd2

import java.util.Collections
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Serialization and timeout behaviour of the channel that guards the half-duplex adapter link.
 * Real time is used (a few hundred milliseconds at most) to exercise the actual `withTimeout`.
 */
class SerialCommandChannelTest {

    @Test
    fun `only one exchange runs at a time and they keep their order`() = runBlocking {
        val active = AtomicInteger()
        val maxActive = AtomicInteger()
        val order = Collections.synchronizedList(mutableListOf<String>())
        val channel = SerialCommandChannel(1_000L) { command ->
            val now = active.incrementAndGet()
            maxActive.updateAndGet { maxOf(it, now) }
            order += command
            delay(20)
            active.decrementAndGet()
            "OK:$command"
        }

        val results = (1..4)
            .map { index -> async(Dispatchers.Unconfined) { channel.execute("AT$index") } }
            .awaitAll()

        assertEquals(listOf("OK:AT1", "OK:AT2", "OK:AT3", "OK:AT4"), results)
        assertEquals(1, maxActive.get())
        assertEquals(listOf("AT1", "AT2", "AT3", "AT4"), order.toList())
    }

    @Test
    fun `a hung command times out and the channel stays usable`() = runBlocking {
        val channel = SerialCommandChannel(100L) { command ->
            if (command == "ATZ") awaitCancellation() else "OK"
        }

        val startedAt = System.nanoTime()
        val failure = runCatching { channel.execute("ATZ") }.exceptionOrNull()
        val elapsedMs = (System.nanoTime() - startedAt) / 1_000_000

        assertTrue("expected an Obd2Exception, got $failure", failure is Obd2Exception)
        assertTrue(
            "expected the message to name the timeout, got ${failure?.message}",
            failure?.message?.contains("100") == true,
        )
        assertTrue("expected at least the 100 ms timeout, waited $elapsedMs ms", elapsedMs >= 90)
        assertEquals("OK", channel.execute("010D"))
    }

    @Test
    fun `a fast exchange returns its response untouched`() = runBlocking {
        val channel = SerialCommandChannel(1_000L) { "41 0D 32\r\r>" }

        assertEquals("41 0D 32\r\r>", channel.execute("010D"))
    }
}
