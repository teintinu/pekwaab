package com.pekwaab.app.util

import com.pekwaab.app.data.model.TripPoint

/**
 * Polyline helpers for the route planner.
 *
 * The energy and charging endpoints accept a bounded number of points, so the route geometry is
 * thinned before those calls. Everything here is pure Kotlin, which keeps it unit-testable without
 * an Android device.
 */
object RouteGeometry {

    /**
     * The energy estimate and charging plan accept at most this many route points.
     *
     * The backend has no hard cap on `points`, but 120 samples are enough for the road-load model
     * while keeping the request small (the web client uses the same bound).
     */
    const val MAX_ESTIMATE_POINTS = 120

    /** Sampling cadence assigned to the thinned points, in milliseconds (one per second). */
    const val SAMPLE_INTERVAL_MS = 1_000L

    /**
     * Picks at most [maxPoints] vertices spaced evenly along [geometry] and assigns timestamps one
     * second apart.
     *
     * The estimate uses timestamps only to derive a sampling cadence; the route's real duration
     * comes from the routing service. The first and last vertices are always kept, coincident
     * vertices are collapsed, and altitude is preserved as-is (the demo routing provider returns
     * `null`, which the domain treats as a flat road).
     */
    fun thin(
        geometry: List<TripPoint>,
        maxPoints: Int = MAX_ESTIMATE_POINTS,
        startTimestampMs: Long = 0L,
    ): List<TripPoint> {
        if (geometry.isEmpty() || maxPoints < 1) return emptyList()
        if (geometry.size <= maxPoints) {
            // Nothing to drop: keep every vertex, only assign the sampling cadence.
            return geometry.mapIndexed { index, point ->
                point.copy(timestampMs = startTimestampMs + index * SAMPLE_INTERVAL_MS)
            }
        }
        if (maxPoints == 1) return listOf(geometry.last().copy(timestampMs = startTimestampMs))
        val count = maxPoints

        val cumulative = DoubleArray(geometry.size)
        for (index in 1 until geometry.size) {
            cumulative[index] = cumulative[index - 1] + Geo.haversineMeters(
                geometry[index - 1].lat,
                geometry[index - 1].lon,
                geometry[index].lat,
                geometry[index].lon,
            )
        }
        val total = cumulative.last()

        val points = ArrayList<TripPoint>(count)
        var cursor = 0
        var lastIndex = -1
        for (sample in 0 until count) {
            val target = total * sample / (count - 1)
            while (cursor < geometry.size - 1 && cumulative[cursor] < target) {
                cursor += 1
            }
            if (cursor == lastIndex) continue
            lastIndex = cursor
            val point = geometry[cursor]
            points.add(
                point.copy(timestampMs = startTimestampMs + points.size * SAMPLE_INTERVAL_MS),
            )
        }
        // A dense cluster can map the final target onto a vertex already sampled; keep the real end.
        val end = geometry.last()
        if (points.size > 1 && !points.last().samePosition(end)) {
            points[points.lastIndex] = end.copy(
                timestampMs = startTimestampMs + (points.size - 1) * SAMPLE_INTERVAL_MS,
            )
        }
        return points
    }

    /** Average speed of a planned route in km/h, or `0.0` when the duration is unusable. */
    fun averageSpeedKmh(distanceM: Double, durationS: Double): Double =
        if (!distanceM.isFinite() || !durationS.isFinite() || durationS <= 0.0) {
            0.0
        } else {
            distanceM / durationS * 3.6
        }

    /** Bounding box of a polyline, or `null` when there is no point. */
    fun boundingBox(points: List<TripPoint>): BoundingBox? {
        if (points.isEmpty()) return null
        var minLat = Double.MAX_VALUE
        var minLon = Double.MAX_VALUE
        var maxLat = -Double.MAX_VALUE
        var maxLon = -Double.MAX_VALUE
        points.forEach { point ->
            if (point.lat < minLat) minLat = point.lat
            if (point.lat > maxLat) maxLat = point.lat
            if (point.lon < minLon) minLon = point.lon
            if (point.lon > maxLon) maxLon = point.lon
        }
        return BoundingBox(minLon = minLon, minLat = minLat, maxLon = maxLon, maxLat = maxLat)
    }

    private fun TripPoint.samePosition(other: TripPoint): Boolean =
        lat == other.lat && lon == other.lon
}
