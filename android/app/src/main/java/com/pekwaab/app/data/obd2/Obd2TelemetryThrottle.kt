package com.pekwaab.app.data.obd2

import kotlin.math.abs

/**
 * Decides when an OBD-II sample is worth uploading to `POST /v1/obd2/telemetry`.
 *
 * The backend only applies the state of charge, so a sample without one is never sent. Once a
 * sample has been accepted, the next one waits at least [intervalMs], unless the state of charge
 * moved by [socDeltaPercent] points or more: a meaningful change is sent immediately.
 *
 * The class is pure and platform-free. Callers pass the clock (`nowMs`), which keeps the cadence
 * deterministic in unit tests.
 */
class Obd2TelemetryThrottle(
    private val intervalMs: Long = DEFAULT_INTERVAL_MS,
    private val socDeltaPercent: Double = DEFAULT_SOC_DELTA_PERCENT,
) {
    private var lastSentAtMs: Long? = null
    private var lastSentSocPercent: Double? = null

    /**
     * Returns `true` when this sample must be uploaded, and records it as the new baseline.
     *
     * `false` for a `null`, `NaN` or infinite state of charge, and for a sample inside the interval
     * whose state of charge moved by less than [socDeltaPercent].
     *
     * Synchronized because a saved profile can reset the throttle from the UI thread while the
     * sample collector evaluates it.
     */
    @Synchronized
    fun shouldSend(nowMs: Long, socPercent: Double?): Boolean {
        if (socPercent == null || !socPercent.isFinite()) return false

        val sentAt = lastSentAtMs
        val sentSoc = lastSentSocPercent
        if (sentAt == null || sentSoc == null) {
            markSent(nowMs, socPercent)
            return true
        }

        val intervalElapsed = nowMs - sentAt >= intervalMs
        val socChanged = abs(socPercent - sentSoc) >= socDeltaPercent
        if (!intervalElapsed && !socChanged) return false

        markSent(nowMs, socPercent)
        return true
    }

    /** Forgets the baseline so the next sample is sent immediately, e.g. after a reconnect. */
    @Synchronized
    fun reset() {
        lastSentAtMs = null
        lastSentSocPercent = null
    }

    private fun markSent(nowMs: Long, socPercent: Double) {
        lastSentAtMs = nowMs
        lastSentSocPercent = socPercent
    }

    companion object {
        /** Normal cadence between uploads. */
        const val DEFAULT_INTERVAL_MS: Long = 30_000L

        /** State-of-charge change that bypasses [DEFAULT_INTERVAL_MS]. */
        const val DEFAULT_SOC_DELTA_PERCENT: Double = 1.0
    }
}
