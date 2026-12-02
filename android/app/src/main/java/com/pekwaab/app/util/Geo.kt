package com.pekwaab.app.util

import java.util.Locale
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.sin

/** Geographic helpers shared by the repositories and the UI. */
object Geo {

    private const val EARTH_RADIUS_M = 6_371_000.0
    const val METERS_PER_DEGREE_LAT = 111_320.0

    /** Great-circle distance in meters between two WGS84 points. */
    fun haversineMeters(lat1: Double, lon1: Double, lat2: Double, lon2: Double): Double {
        val phi1 = Math.toRadians(lat1)
        val phi2 = Math.toRadians(lat2)
        val dPhi = Math.toRadians(lat2 - lat1)
        val dLambda = Math.toRadians(lon2 - lon1)
        val a = Math.sin(dPhi / 2).let { it * it } +
            Math.cos(phi1) * Math.cos(phi2) * Math.sin(dLambda / 2).let { it * it }
        return 2 * EARTH_RADIUS_M * Math.asin(a.coerceIn(0.0, 1.0).let { Math.sqrt(it) })
    }

    /**
     * Initial bearing from the first point to the second, in degrees clockwise from north.
     *
     * Always in `[0, 360)`, which is the range `GET /v1/alerts` expects for `heading`.
     */
    fun initialBearingDegrees(lat1: Double, lon1: Double, lat2: Double, lon2: Double): Double {
        val phi1 = Math.toRadians(lat1)
        val phi2 = Math.toRadians(lat2)
        val deltaLon = Math.toRadians(lon2 - lon1)
        val y = sin(deltaLon) * cos(phi2)
        val x = cos(phi1) * sin(phi2) - sin(phi1) * cos(phi2) * cos(deltaLon)
        return (Math.toDegrees(atan2(y, x)) + 360.0) % 360.0
    }

    /** Format a decimal number with a dot, so the API query string stays machine readable. */
    fun apiNumber(value: Double, decimals: Int = 6): String =
        String.format(Locale.US, "%.${decimals}f", value)
}

/**
 * Bounding box used by `GET /v1/hazards?bbox=minLon,minLat,maxLon,maxLat`.
 */
data class BoundingBox(
    val minLon: Double,
    val minLat: Double,
    val maxLon: Double,
    val maxLat: Double,
) {
    fun toQuery(): String = listOf(minLon, minLat, maxLon, maxLat)
        .joinToString(",") { Geo.apiNumber(it) }

    /**
     * Expands the box by [meters] on every side, keeping valid coordinates.
     *
     * The domain pads a route bbox by a 3 km corridor before caching the offline area; the app uses
     * the same rule for the recorded trip box.
     */
    fun paddedByMeters(meters: Double): BoundingBox {
        val latDelta = meters / Geo.METERS_PER_DEGREE_LAT
        val midLat = (minLat + maxLat) / 2.0
        val cosLat = cos(Math.toRadians(midLat)).coerceAtLeast(0.01)
        val lonDelta = meters / (Geo.METERS_PER_DEGREE_LAT * cosLat)
        return BoundingBox(
            minLon = (minLon - lonDelta).coerceIn(-180.0, 180.0),
            minLat = (minLat - latDelta).coerceIn(-90.0, 90.0),
            maxLon = (maxLon + lonDelta).coerceIn(-180.0, 180.0),
            maxLat = (maxLat + latDelta).coerceIn(-90.0, 90.0),
        )
    }

    companion object {
        /** Square box of [radiusMeters] around a point, clamped to valid coordinates. */
        fun around(lat: Double, lon: Double, radiusMeters: Double): BoundingBox {
            val latDelta = radiusMeters / Geo.METERS_PER_DEGREE_LAT
            val cosLat = cos(Math.toRadians(lat)).coerceAtLeast(0.01)
            val lonDelta = radiusMeters / (Geo.METERS_PER_DEGREE_LAT * cosLat)
            return BoundingBox(
                minLon = (lon - lonDelta).coerceIn(-180.0, 180.0),
                minLat = (lat - latDelta).coerceIn(-90.0, 90.0),
                maxLon = (lon + lonDelta).coerceIn(-180.0, 180.0),
                maxLat = (lat + latDelta).coerceIn(-90.0, 90.0),
            )
        }
    }
}
