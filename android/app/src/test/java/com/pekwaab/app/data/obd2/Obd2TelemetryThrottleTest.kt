package com.pekwaab.app.data.obd2

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Upload cadence of the OBD-II sync. The clock is passed explicitly, so every case is deterministic
 * and no test waits for real time.
 */
class Obd2TelemetryThrottleTest {

    private val throttle = Obd2TelemetryThrottle()

    @Test
    fun `the first sample with a state of charge is sent`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 61.0))
    }

    @Test
    fun `samples without a state of charge never send`() {
        assertFalse(throttle.shouldSend(nowMs = 0L, socPercent = null))
        assertFalse(throttle.shouldSend(nowMs = 60_000L, socPercent = null))

        // A later sample that does carry a state of charge is still the first successful one.
        assertTrue(throttle.shouldSend(nowMs = 60_000L, socPercent = 40.0))
    }

    @Test
    fun `the cadence is at most one sample every 30 seconds`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 50.0))
        assertFalse(throttle.shouldSend(nowMs = 1_000L, socPercent = 50.0))
        assertFalse(throttle.shouldSend(nowMs = 29_999L, socPercent = 50.0))
        assertTrue(throttle.shouldSend(nowMs = 30_000L, socPercent = 50.0))
    }

    @Test
    fun `a state of charge change of one point is sent immediately`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 60.0))
        assertTrue(throttle.shouldSend(nowMs = 1_000L, socPercent = 61.0))
    }

    @Test
    fun `a drop of one point is also sent immediately`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 60.0))
        assertTrue(throttle.shouldSend(nowMs = 1_000L, socPercent = 59.0))
    }

    @Test
    fun `a change below one point waits for the interval`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 50.0))
        assertFalse(throttle.shouldSend(nowMs = 5_000L, socPercent = 50.9))
        assertFalse(throttle.shouldSend(nowMs = 29_999L, socPercent = 50.9))
        assertTrue(throttle.shouldSend(nowMs = 30_000L, socPercent = 50.9))
    }

    @Test
    fun `reset makes the next sample immediate`() {
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 50.0))
        assertFalse(throttle.shouldSend(nowMs = 1_000L, socPercent = 50.0))

        throttle.reset()

        assertTrue(throttle.shouldSend(nowMs = 1_000L, socPercent = 50.0))
    }

    @Test
    fun `a non-finite state of charge never sends`() {
        assertFalse(throttle.shouldSend(nowMs = 0L, socPercent = Double.NaN))
        assertFalse(throttle.shouldSend(nowMs = 0L, socPercent = Double.POSITIVE_INFINITY))
        assertFalse(throttle.shouldSend(nowMs = 0L, socPercent = Double.NEGATIVE_INFINITY))
        assertTrue(throttle.shouldSend(nowMs = 0L, socPercent = 30.0))
    }
}
