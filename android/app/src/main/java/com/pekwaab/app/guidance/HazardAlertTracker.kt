package com.pekwaab.app.guidance

import com.pekwaab.app.data.model.HazardAlert

/**
 * Decides which proximity alert is announced while tracking.
 *
 * The backend already returns at most five hazards ahead, nearest first, so "the nearest new
 * hazard" is the first entry whose id was not announced yet in this tracking session. The tracker is
 * plain Kotlin with no Android APIs and no clock, so deduplication, muting and session resets are
 * unit tested on the JVM.
 *
 * * an id is announced at most once per session ([next] adds it before returning it);
 * * while [next] is called with `muted = true` nothing is announced and nothing is consumed, so
 *   unmuting can still announce the nearest hazard that is ahead;
 * * [reset] clears the announced ids when tracking stops, so a new trip can announce them again.
 */
class HazardAlertTracker {

    private val announced = mutableSetOf<String>()

    /** Ids announced since the last [reset], kept for diagnostics and tests. */
    val announcedIds: Set<String>
        get() = announced.toSet()

    /**
     * Returns the nearest alert not announced yet and marks it as announced, or `null` when muted,
     * when the list is empty or when every id was already announced.
     */
    fun next(alerts: List<HazardAlert>, muted: Boolean): HazardAlert? {
        if (muted) return null
        val alert = alerts.firstOrNull { it.hazardId.isNotBlank() && it.hazardId !in announced } ?: return null
        announced += alert.hazardId
        return alert
    }

    /** Forgets every announced id, e.g. when the tracking session stops. */
    fun reset() {
        announced.clear()
    }
}
