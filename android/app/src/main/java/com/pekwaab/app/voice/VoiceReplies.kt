package com.pekwaab.app.voice

import com.pekwaab.app.R
import com.pekwaab.app.data.repo.TrackingState
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.ui.formatNumber

/**
 * Spoken answers for the "Talk" screen.
 *
 * The answers are [UiText], not formatted strings, so they follow the app language that is active
 * when they are spoken.
 */
object VoiceReplies {

    fun status(state: TrackingState): UiText {
        if (!state.tracking) {
            return UiText.Res(R.string.voice_reply_status_stopped)
        }
        val parts = mutableListOf<UiText>()
        parts += UiText.Res(R.string.voice_reply_status_speed, listOf(unitSpeed(state.speedKmh)))
        state.altitudeM?.let {
            parts += UiText.Res(R.string.voice_reply_status_altitude, listOf(meters(it)))
        }
        parts += UiText.Res(R.string.voice_reply_status_distance, listOf(kilometers(state.distanceM)))
        state.estimate?.let { estimate ->
            parts += UiText.Res(R.string.voice_reply_status_energy, listOf(wattHours(estimate.energyWh)))
            estimate.fuelLiters?.let {
                parts += UiText.Res(R.string.voice_reply_status_fuel, listOf(liters(it)))
            }
        }
        parts += UiText.Plural(
            R.plurals.points_recorded,
            state.pointCount,
            listOf(state.pointCount),
        )
        return UiText.Join(parts)
    }

    fun hazardReported(kindLabel: UiText): UiText =
        UiText.Res(R.string.voice_reply_hazard_reported, listOf(kindLabel))

    fun hazardQueued(kindLabel: UiText): UiText =
        UiText.Res(R.string.voice_reply_hazard_queued, listOf(kindLabel))

    fun hazardFailed(reason: UiText): UiText =
        UiText.Res(R.string.voice_reply_hazard_failed, listOf(reason))

    fun locationUnavailable(): UiText = UiText.Res(R.string.voice_reply_location_unavailable)

    fun trackingStarted(): UiText = UiText.Res(R.string.voice_reply_tracking_started)

    fun trackingStopped(): UiText = UiText.Res(R.string.voice_reply_tracking_stopped)

    fun trackingNeedsPermission(): UiText = UiText.Res(R.string.voice_reply_tracking_needs_permission)

    fun notUnderstood(text: String): UiText =
        UiText.Res(R.string.voice_reply_not_understood, listOf(text))

    private fun unitSpeed(kmh: Double): UiText =
        UiText.Res(R.string.unit_speed_kmh, listOf(formatNumber(kmh)))

    private fun meters(value: Double): UiText =
        UiText.Res(R.string.unit_distance_m, listOf(formatNumber(value, 0)))

    private fun kilometers(distanceMeters: Double): UiText =
        UiText.Res(R.string.unit_distance_km, listOf(formatNumber(distanceMeters / 1_000.0, 2)))

    private fun wattHours(value: Double): UiText =
        UiText.Res(R.string.unit_energy_wh, listOf(formatNumber(value, 0)))

    private fun liters(value: Double): UiText =
        UiText.Res(R.string.unit_liters, listOf(formatNumber(value, 2)))
}
