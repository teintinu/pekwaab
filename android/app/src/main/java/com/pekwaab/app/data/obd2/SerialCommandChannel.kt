package com.pekwaab.app.data.obd2

import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeout

/**
 * Serializes adapter commands: one request/response exchange at a time, each bounded by
 * [timeoutMs].
 *
 * ELM327 clones are half duplex, so writing a second command while one response is still in flight
 * garbles both answers. The mutex is therefore held for the whole exchange. A timed-out exchange
 * releases the mutex so the caller can retry or disconnect instead of deadlocking the link.
 */
class SerialCommandChannel(
    private val timeoutMs: Long = DEFAULT_TIMEOUT_MS,
    private val exchange: suspend (String) -> String,
) {
    private val mutex = Mutex()

    suspend fun execute(command: String): String = mutex.withLock {
        try {
            withTimeout(timeoutMs) { exchange(command) }
        } catch (e: TimeoutCancellationException) {
            throw Obd2Exception("No response to \"$command\" within $timeoutMs ms", e)
        }
    }

    companion object {
        /** ELM327 clones usually answer a PID in under a second; two seconds is the safety net. */
        const val DEFAULT_TIMEOUT_MS = 2_000L
    }
}
