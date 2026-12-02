package com.pekwaab.app.util

import com.pekwaab.app.data.model.TripPoint
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.ln
import kotlin.math.tan

/** One slippy-map tile: `https://tile.openstreetmap.org/{zoom}/{x}/{y}.png`. */
data class MapTile(val zoom: Int, val x: Int, val y: Int)

/** Inclusive tile rectangle at one zoom level, using the OSM/Web Mercator scheme. */
data class TileRange(
    val zoom: Int,
    val minX: Int,
    val maxX: Int,
    val minY: Int,
    val maxY: Int,
) {
    val count: Long
        get() = (maxX - minX + 1).toLong() * (maxY - minY + 1).toLong()
}

/**
 * The tiles a download would cover, already cut to the caller's cap.
 *
 * [requestedTiles] is what the whole bbox/zoom range needs; [tiles] is what will actually be
 * fetched. [capped] means the area was too large and only complete lower zooms were kept, so the
 * UI can warn that detail is missing instead of silently pretending the area is available.
 */
data class TileDownloadPlan(
    val ranges: List<TileRange>,
    val tiles: List<MapTile>,
    val requestedTiles: Long,
    val capped: Boolean,
)

/**
 * Pure bbox and OSM tile math for the map and the offline downloader.
 *
 * Kept free of Android and osmdroid types so the zoom/bbox/cap rules are tested on the JVM. The
 * tile scheme is the standard Web Mercator one used by OpenStreetMap (`z/x/y`).
 */
object MapTiles {

    /** The app downloads the route or viewport at these zooms. */
    const val MIN_ZOOM = 10
    const val MAX_ZOOM = 15

    /** Hard ceiling for one "download offline map" action. */
    const val TILE_CAP = 2_000

    /** Upper bound accepted by the helpers; z30 is the largest index that fits an Int. */
    const val MAX_SUPPORTED_ZOOM = 30

    /** Web Mercator cannot represent latitudes closer to the poles than this. */
    private const val MAX_MERCATOR_LAT = 85.05112877980659

    /** Bounding box of a polyline, or `null` when it has no finite point. */
    fun boundingBoxOf(points: List<TripPoint>): BoundingBox? {
        var minLat = Double.MAX_VALUE
        var minLon = Double.MAX_VALUE
        var maxLat = -Double.MAX_VALUE
        var maxLon = -Double.MAX_VALUE
        var found = false
        points.forEach { point ->
            if (!point.lat.isFinite() || !point.lon.isFinite()) return@forEach
            found = true
            if (point.lat < minLat) minLat = point.lat
            if (point.lat > maxLat) maxLat = point.lat
            if (point.lon < minLon) minLon = point.lon
            if (point.lon > maxLon) maxLon = point.lon
        }
        if (!found) return null
        return BoundingBox(minLon = minLon, minLat = minLat, maxLon = maxLon, maxLat = maxLat)
    }

    /** OSM tile column for a longitude, clamped to the valid columns at [zoom]. */
    fun tileX(lon: Double, zoom: Int): Int {
        if (zoom !in 0..MAX_SUPPORTED_ZOOM || !lon.isFinite()) return 0
        val columns = 1 shl zoom
        val scaled = (lon.coerceIn(-180.0, 180.0) + 180.0) / 360.0 * columns
        return floor(scaled).toInt().coerceIn(0, columns - 1)
    }

    /** OSM tile row for a latitude, clamped to the Web Mercator limits. */
    fun tileY(lat: Double, zoom: Int): Int {
        if (zoom !in 0..MAX_SUPPORTED_ZOOM || !lat.isFinite()) return 0
        val rows = 1 shl zoom
        val clamped = lat.coerceIn(-MAX_MERCATOR_LAT, MAX_MERCATOR_LAT)
        val radians = Math.toRadians(clamped)
        val mercator = (1.0 - ln(tan(radians) + 1.0 / cos(radians)) / PI) / 2.0
        return floor(mercator * rows).toInt().coerceIn(0, rows - 1)
    }

    /**
     * Inclusive tile rectangle covering [box] at [zoom].
     *
     * Coordinates are ordered defensively: a caller that builds a box from a viewport at the date
     * line may pass west/east in the opposite order, and the download must never see a negative
     * count.
     */
    fun tileRange(box: BoundingBox, zoom: Int): TileRange {
        val x0 = tileX(box.minLon, zoom)
        val x1 = tileX(box.maxLon, zoom)
        val y0 = tileY(box.maxLat, zoom)
        val y1 = tileY(box.minLat, zoom)
        return TileRange(
            zoom = zoom,
            minX = minOf(x0, x1),
            maxX = maxOf(x0, x1),
            minY = minOf(y0, y1),
            maxY = maxOf(y0, y1),
        )
    }

    /**
     * Number of tiles needed by [box] for every zoom in [minZoom]..[maxZoom].
     *
     * The result is the uncapped demand, so the UI can explain how much the area really needs.
     */
    fun estimateTileCount(
        box: BoundingBox,
        minZoom: Int = MIN_ZOOM,
        maxZoom: Int = MAX_ZOOM,
    ): Long {
        if (minZoom !in 0..MAX_SUPPORTED_ZOOM || maxZoom !in 0..MAX_SUPPORTED_ZOOM) return 0
        if (minZoom > maxZoom) return 0
        var total = 0L
        for (zoom in minZoom..maxZoom) {
            total = saturatedAdd(total, tileRange(box, zoom).count)
        }
        return total
    }

    /**
     * Plans the download for [box] at [minZoom]..[maxZoom], never selecting more than [cap] tiles.
     *
     * Zooms are added whole, from the overview down to the detail levels, so a capped plan never
     * leaves half an area cached at a given zoom. When the next zoom would not fit, the plan stops
     * and [TileDownloadPlan.capped] says so.
     */
    fun planDownload(
        box: BoundingBox,
        minZoom: Int = MIN_ZOOM,
        maxZoom: Int = MAX_ZOOM,
        cap: Int = TILE_CAP,
    ): TileDownloadPlan {
        if (minZoom !in 0..MAX_SUPPORTED_ZOOM || maxZoom !in 0..MAX_SUPPORTED_ZOOM) {
            return TileDownloadPlan(emptyList(), emptyList(), 0L, capped = false)
        }
        if (minZoom > maxZoom) return TileDownloadPlan(emptyList(), emptyList(), 0L, capped = false)

        val ranges = (minZoom..maxZoom).map { zoom -> tileRange(box, zoom) }
        val requested = ranges.fold(0L) { total, range -> saturatedAdd(total, range.count) }
        if (cap <= 0) {
            return TileDownloadPlan(emptyList(), emptyList(), requested, capped = requested > 0L)
        }

        val included = ArrayList<TileRange>(ranges.size)
        val tiles = ArrayList<MapTile>(minOf(requested, cap.toLong()).toInt())
        var remaining = cap.toLong()
        var capped = false
        for (range in ranges) {
            if (range.count > remaining) {
                capped = true
                break
            }
            included += range
            for (y in range.minY..range.maxY) {
                for (x in range.minX..range.maxX) {
                    tiles += MapTile(range.zoom, x, y)
                }
            }
            remaining -= range.count
        }
        return TileDownloadPlan(
            ranges = included,
            tiles = tiles,
            requestedTiles = requested,
            capped = capped,
        )
    }

    private fun saturatedAdd(a: Long, b: Long): Long =
        if (a > Long.MAX_VALUE - b) Long.MAX_VALUE else a + b
}
