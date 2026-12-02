package com.pekwaab.app.util

import com.pekwaab.app.data.model.TripPoint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RouteGeometryTest {

    private fun point(lat: Double, lon: Double, altitude: Double? = null, timestampMs: Long = 0L) =
        TripPoint(lat = lat, lon = lon, altitudeM = altitude, timestampMs = timestampMs)

    private fun line(count: Int): List<TripPoint> = (0 until count).map { index ->
        point(lat = -23.56 + index * 0.0001, lon = -46.64 + index * 0.0001)
    }

    @Test
    fun `thin caps dense geometry at 120 evenly spaced points`() {
        val geometry = line(1_000)
        val thinned = RouteGeometry.thin(geometry)

        assertEquals(RouteGeometry.MAX_ESTIMATE_POINTS, thinned.size)
        assertEquals(geometry.first().lat, thinned.first().lat, 0.0)
        assertEquals(geometry.first().lon, thinned.first().lon, 0.0)
        assertEquals(geometry.last().lat, thinned.last().lat, 0.0)
        assertEquals(geometry.last().lon, thinned.last().lon, 0.0)
        // Samples move monotonically along the polyline.
        thinned.zipWithNext().forEach { (a, b) -> assertTrue(b.lat >= a.lat) }
    }

    @Test
    fun `thin assigns one second between consecutive points`() {
        val thinned = RouteGeometry.thin(line(400))

        assertEquals(0L, thinned.first().timestampMs)
        thinned.zipWithNext().forEach { (a, b) ->
            assertEquals(RouteGeometry.SAMPLE_INTERVAL_MS, b.timestampMs - a.timestampMs)
        }
        assertEquals((thinned.size - 1) * RouteGeometry.SAMPLE_INTERVAL_MS, thinned.last().timestampMs)
    }

    @Test
    fun `thin preserves a short polyline unchanged`() {
        val geometry = listOf(
            point(-23.56, -46.64, 760.0),
            point(-23.55, -46.63, 765.0),
            point(-23.54, -46.62, 770.0),
        )

        val thinned = RouteGeometry.thin(geometry)

        assertEquals(3, thinned.size)
        assertEquals(geometry.map { it.lat }, thinned.map { it.lat })
        assertEquals(geometry.map { it.lon }, thinned.map { it.lon })
        assertEquals(760.0, thinned.first().altitudeM!!, 0.0)
        assertEquals(765.0, thinned[1].altitudeM!!, 0.0)
    }

    @Test
    fun `thin keeps altitude when present and null when missing`() {
        val geometry = listOf(point(1.0, 2.0, 500.0), point(1.1, 2.1, null), point(1.2, 2.2, 520.0))

        val thinned = RouteGeometry.thin(geometry)

        assertEquals(500.0, thinned.first().altitudeM!!, 0.0)
        assertNull(thinned[1].altitudeM)
        assertEquals(520.0, thinned.last().altitudeM!!, 0.0)
    }

    @Test
    fun `thin collapses coincident vertices`() {
        val geometry = List(240) { point(-23.55, -46.63) }

        val thinned = RouteGeometry.thin(geometry)

        assertEquals(1, thinned.size)
    }

    @Test
    fun `thin handles empty and single point geometry`() {
        assertTrue(RouteGeometry.thin(emptyList()).isEmpty())

        val single = RouteGeometry.thin(listOf(point(1.0, 2.0)), startTimestampMs = 5_000L)
        assertEquals(1, single.size)
        assertEquals(5_000L, single.first().timestampMs)
    }

    @Test
    fun `average speed ignores unusable durations`() {
        assertEquals(100.0, RouteGeometry.averageSpeedKmh(100_000.0, 3_600.0), 1e-9)
        assertEquals(0.0, RouteGeometry.averageSpeedKmh(100_000.0, 0.0), 0.0)
        assertEquals(0.0, RouteGeometry.averageSpeedKmh(Double.NaN, 10.0), 0.0)
        assertEquals(0.0, RouteGeometry.averageSpeedKmh(10.0, Double.POSITIVE_INFINITY), 0.0)
    }

    @Test
    fun `bounding box spans every point`() {
        val points = listOf(
            point(-23.56, -46.64),
            point(-23.54, -46.62),
            point(-23.55, -46.63),
        )

        val box = RouteGeometry.boundingBox(points)!!

        assertEquals(-46.64, box.minLon, 0.0)
        assertEquals(-23.56, box.minLat, 0.0)
        assertEquals(-46.62, box.maxLon, 0.0)
        assertEquals(-23.54, box.maxLat, 0.0)
        assertNull(RouteGeometry.boundingBox(emptyList()))
    }

    @Test
    fun `route box padded by the corridor grows on every side`() {
        val box = RouteGeometry.boundingBox(listOf(point(-23.56, -46.64), point(-23.54, -46.62)))!!

        val padded = box.paddedByMeters(3_000.0)

        assertEquals(box.minLat - 3_000.0 / Geo.METERS_PER_DEGREE_LAT, padded.minLat, 1e-6)
        assertEquals(box.maxLat + 3_000.0 / Geo.METERS_PER_DEGREE_LAT, padded.maxLat, 1e-6)
        assertTrue(padded.minLon < box.minLon)
        assertTrue(padded.maxLon > box.maxLon)
    }
}
