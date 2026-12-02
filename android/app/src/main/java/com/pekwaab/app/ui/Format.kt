package com.pekwaab.app.ui

import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

private val PT_BR: Locale = Locale.forLanguageTag("pt-BR")
private val EN: Locale = Locale.US

/** One decimal place, pt-BR separators: `42,0`. */
fun formatNumber(value: Double, decimals: Int = 1): String =
    String.format(PT_BR, "%.${decimals}f", value)

/** English formatting for the OBD-II screen, which uses `.` decimals: `42.0`. */
fun formatEnglishNumber(value: Double, decimals: Int = 1): String =
    String.format(EN, "%.${decimals}f", value)

/** Distance adapts the unit: `850 m`, `3,21 km`. */
fun formatDistance(meters: Double): String =
    if (meters < 1_000.0) {
        String.format(PT_BR, "%.0f m", meters)
    } else {
        String.format(PT_BR, "%.2f km", meters / 1_000.0)
    }

/** Duration in whole minutes: `12 min`. */
fun formatDuration(seconds: Double): String =
    String.format(PT_BR, "%.0f min", seconds / 60.0)

/** Wall clock for cache timestamps: `14:32`. */
fun formatClock(epochMs: Long): String =
    SimpleDateFormat("HH:mm", PT_BR).format(Date(epochMs))
