package com.pekwaab.app.util

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GeoTest {

    @Test
    fun `haversine matches a known distance`() {
        // São Paulo (Praça da Sé) to Rio de Janeiro (Cristo Redentor) is about 357 km.
        val distance = Geo.haversineMeters(-23.5505, -46.6333, -22.9519, -43.2105)
        assertEquals(357_000.0, distance, 5_000.0)
    }

    @Test
    fun `haversine is zero for the same point`() {
        assertEquals(0.0, Geo.haversineMeters(-23.55, -46.63, -23.55, -46.63), 0.0001)
    }

    @Test
    fun `query string uses dots and four decimals of precision`() {
        val box = BoundingBox(minLon = -46.64, minLat = -23.56, maxLon = -46.62, maxLat = -23.54)
        assertEquals("-46.640000,-23.560000,-46.620000,-23.540000", box.toQuery())
    }

    @Test
    fun `padded box adds the requested corridor`() {
        val box = BoundingBox(minLon = -46.64, minLat = -23.56, maxLon = -46.62, maxLat = -23.54)
        val padded = box.paddedByMeters(3_000.0)

        // The vertical padding is 3 km / 111.32 km per degree.
        assertEquals(box.minLat - 3_000.0 / Geo.METERS_PER_DEGREE_LAT, padded.minLat, 1e-6)
        assertEquals(box.maxLat + 3_000.0 / Geo.METERS_PER_DEGREE_LAT, padded.maxLat, 1e-6)
        assertTrue(padded.minLon < box.minLon)
        assertTrue(padded.maxLon > box.maxLon)
        assertTrue(padded.maxLat - padded.minLat > box.maxLat - box.minLat)
    }

    @Test
    fun `box around a point stays within valid coordinates`() {
        val box = BoundingBox.around(lat = 0.0, lon = 180.0, radiusMeters = 5_000.0)
        assertTrue(box.minLon >= -180.0 && box.maxLon <= 180.0)
        assertTrue(box.minLat >= -90.0 && box.maxLat <= 90.0)
    }
}
