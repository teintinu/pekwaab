package com.pekwaab.app.ui.map

import com.pekwaab.app.data.model.HazardKind

/** Fixed marker colours, shared by the map overlay and its legend-free marker drawing. */
object MapPalette {

    fun hazard(kind: HazardKind): Int = when (kind) {
        HazardKind.ACCIDENT -> 0xFFD32F2F.toInt()
        HazardKind.HAZARD -> 0xFFF57C00.toInt()
        HazardKind.POTHOLE -> 0xFF6D4C41.toInt()
        HazardKind.ROAD_CLOSURE -> 0xFFB71C1C.toInt()
        HazardKind.CONSTRUCTION -> 0xFFFBC02D.toInt()
        HazardKind.STOPPED_VEHICLE -> 0xFF1976D2.toInt()
        HazardKind.FLOODING -> 0xFF0097A7.toInt()
        HazardKind.DEBRIS -> 0xFF757575.toInt()
        HazardKind.ANIMAL -> 0xFF7B1FA2.toInt()
    }

    /** Traffic severity 1 (light) to 3 (blocked); anything outside the range is clamped. */
    fun trafficSeverity(severity: Int): Int = when (severity.coerceIn(1, 3)) {
        1 -> 0xFFFBC02D.toInt()
        2 -> 0xFFF57C00.toInt()
        else -> 0xFFD32F2F.toInt()
    }
}
