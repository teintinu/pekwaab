package com.pekwaab.app.ui

import android.content.res.Resources
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalResources
import com.pekwaab.app.R
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.roundToInt

/** One decimal place by default, using the current app locale's separators: `42,0` or `42.0`. */
fun formatNumber(value: Double, decimals: Int = 1): String =
    String.format(Locale.getDefault(), "%.${decimals}f", value)

/** Distance adapts the unit and the locale: `850 m`, `3,21 km`. */
fun Resources.formatDistance(meters: Double): String =
    if (meters < 1_000.0) {
        getString(R.string.unit_distance_m, formatNumber(meters, 0))
    } else {
        getString(R.string.unit_distance_km, formatNumber(meters / 1_000.0, 2))
    }

/** Duration in whole minutes: `12 min`, with the locale's plural form. */
fun Resources.formatDuration(seconds: Double): String {
    val minutes = (seconds / 60.0).roundToInt()
    return getQuantityString(R.plurals.minutes_short, minutes, minutes)
}

/** Wall clock for cache timestamps: `14:32`. */
fun formatClock(epochMs: Long): String =
    SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date(epochMs))

/** Wall-clock arrival time for a route that starts now: `14:32`. */
fun formatEta(nowMs: Long, durationSeconds: Double): String =
    formatClock(nowMs + (durationSeconds * 1_000.0).toLong())

/** How old a report is: whole minutes below one hour, whole hours above. */
fun Resources.formatAge(reportedAtMs: Long, nowMs: Long = System.currentTimeMillis()): String {
    val minutes = ((nowMs - reportedAtMs).coerceAtLeast(0L)) / 60_000L
    return if (minutes < 60) {
        val whole = minutes.toInt()
        getQuantityString(R.plurals.minutes_short, whole, whole)
    } else {
        val hours = (minutes / 60L).toInt()
        getQuantityString(R.plurals.hours_short, hours, hours)
    }
}

@Composable
fun formatDistance(meters: Double): String = LocalResources.current.formatDistance(meters)

@Composable
fun formatDuration(seconds: Double): String = LocalResources.current.formatDuration(seconds)

@Composable
fun formatAge(reportedAtMs: Long, nowMs: Long = System.currentTimeMillis()): String =
    LocalResources.current.formatAge(reportedAtMs, nowMs)
