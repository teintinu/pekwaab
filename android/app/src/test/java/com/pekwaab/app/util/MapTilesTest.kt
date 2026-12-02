package com.pekwaab.app.util

import com.pekwaab.app.data.model.TripPoint
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class MapTilesTest {

    private fun point(lat: Double, lon: Double) = TripPoint(lat = lat, lon = lon, timestampMs = 0L)

    @Test
    fun `bbox of a polyline covers every vertex`() {
        val geometry = listOf(
            point(-23.60, -46.70),
            point(-23.55, -46.64),
            point(-23.50, -46.60),
        )

        val box = MapTiles.boundingBoxOf(geometry)!!

        assertEquals(-23.60, box.minLat, 0.0)
        assertEquals(-23.50, box.maxLat, 0.0)
        assertEquals(-46.70, box.minLon, 0.0)
        assertEquals(-46.60, box.maxLon, 0.0)
    }

    @Test
    fun `bbox of a single point collapses to that point`() {
        val box = MapTiles.boundingBoxOf(listOf(point(-23.55, -46.63)))!!

        assertEquals(box.minLat, box.maxLat, 0.0)
        assertEquals(box.minLon, box.maxLon, 0.0)
    }

    @Test
    fun `bbox ignores non-finite vertices and is null without finite points`() {
        assertNull(MapTiles.boundingBoxOf(emptyList()))
        assertNull(MapTiles.boundingBoxOf(listOf(point(Double.NaN, 1.0))))

        val box = MapTiles.boundingBoxOf(
            listOf(point(-23.55, -46.63), point(Double.NaN, Double.NaN), point(-23.50, -46.60)),
        )!!

        assertEquals(-23.55, box.minLat, 0.0)
        assertEquals(-23.50, box.maxLat, 0.0)
    }

    @Test
    fun `the whole world is one tile at zoom zero and four at zoom one`() {
        val world = BoundingBox(
            minLon = -180.0,
            minLat = -85.05112877980659,
            maxLon = 180.0,
            maxLat = 85.05112877980659,
        )

        assertEquals(1L, MapTiles.tileRange(world, 0).count)
        assertEquals(4L, MapTiles.tileRange(world, 1).count)
        assertEquals(16L, MapTiles.tileRange(world, 2).count)
        assertEquals(21L, MapTiles.estimateTileCount(world, 0, 2))
    }

    @Test
    fun `tile coordinates follow the web mercator grid`() {
        assertEquals(512, MapTiles.tileX(0.0, 10))
        assertEquals(512, MapTiles.tileY(0.0, 10))
        assertEquals(1, MapTiles.tileX(0.0, 1))
        assertEquals(0, MapTiles.tileX(-180.0, 1))
        assertEquals(1, MapTiles.tileX(179.999, 1))
        assertEquals(580, MapTiles.tileY(-23.55, 10))
    }

    @Test
    fun `tile coordinates clamp at the poles and the date line`() {
        assertEquals(0, MapTiles.tileX(-180.0, 5))
        assertEquals(31, MapTiles.tileX(180.0, 5))
        assertEquals(0, MapTiles.tileY(90.0, 5))
        assertEquals(31, MapTiles.tileY(-90.0, 5))
    }

    @Test
    fun `estimate is the sum of the per-zoom ranges`() {
        val box = BoundingBox(minLon = -46.65, minLat = -23.56, maxLon = -46.63, maxLat = -23.54)

        val expected = (MapTiles.MIN_ZOOM..MapTiles.MAX_ZOOM)
            .sumOf { MapTiles.tileRange(box, it).count }

        assertEquals(expected, MapTiles.estimateTileCount(box))
        assertEquals(17L, expected)
    }

    @Test
    fun `plan under the cap keeps every zoom`() {
        val box = BoundingBox(minLon = -0.1, minLat = -0.1, maxLon = 0.1, maxLat = 0.1)

        val plan = MapTiles.planDownload(box, cap = MapTiles.TILE_CAP)

        assertEquals(6, plan.ranges.size)
        assertEquals(MapTiles.estimateTileCount(box), plan.tiles.size.toLong())
        assertEquals(560L, plan.requestedTiles)
        assertFalse(plan.capped)
        assertEquals(plan.tiles.size, plan.tiles.distinct().size)
    }

    @Test
    fun `plan never exceeds the cap and stops before a partially covered zoom`() {
        val box = BoundingBox(minLon = -0.1, minLat = -0.1, maxLon = 0.1, maxLat = 0.1)

        val plan = MapTiles.planDownload(box, cap = 100)

        assertEquals(60, plan.tiles.size)
        assertEquals(listOf(10, 11, 12, 13), plan.ranges.map { it.zoom })
        assertEquals(560L, plan.requestedTiles)
        assertTrue(plan.capped)
        assertTrue(plan.tiles.size <= 100)
    }

    @Test
    fun `a huge bbox is refused instead of downloading a corner`() {
        val box = BoundingBox(minLon = -10.0, minLat = -10.0, maxLon = 10.0, maxLat = 10.0)

        val plan = MapTiles.planDownload(box, cap = MapTiles.TILE_CAP)

        assertTrue(plan.capped)
        assertTrue(plan.tiles.isEmpty())
        assertTrue(plan.requestedTiles > MapTiles.TILE_CAP)
    }

    @Test
    fun `a zero or negative cap selects no tiles`() {
        val box = BoundingBox(minLon = -0.1, minLat = -0.1, maxLon = 0.1, maxLat = 0.1)

        val plan = MapTiles.planDownload(box, cap = 0)

        assertTrue(plan.tiles.isEmpty())
        assertTrue(plan.capped)
        assertEquals(560L, plan.requestedTiles)
    }

    @Test
    fun `reversed box coordinates still produce a positive range`() {
        val reversed = BoundingBox(minLon = 10.0, minLat = 10.0, maxLon = -10.0, maxLat = -10.0)

        val range = MapTiles.tileRange(reversed, 10)

        assertTrue(range.minX < range.maxX)
        assertTrue(range.minY < range.maxY)
        assertTrue(range.count > 0L)
    }

    @Test
    fun `invalid zoom ranges produce an empty estimate and plan`() {
        val box = BoundingBox(minLon = -1.0, minLat = -1.0, maxLon = 1.0, maxLat = 1.0)

        assertEquals(0L, MapTiles.estimateTileCount(box, 12, 10))
        assertEquals(0L, MapTiles.estimateTileCount(box, -1, 10))
        assertTrue(MapTiles.planDownload(box, 12, 10, 100).tiles.isEmpty())
        assertTrue(MapTiles.planDownload(box, 0, MapTiles.MAX_SUPPORTED_ZOOM + 1, 100).tiles.isEmpty())
    }
}
