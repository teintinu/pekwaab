package com.pekwaab.app.data.map

import android.content.Context
import com.pekwaab.app.util.MapTile
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.osmdroid.tileprovider.MapTileProviderBasic
import org.osmdroid.tileprovider.modules.SqlTileWriter
import org.osmdroid.tileprovider.tilesource.OnlineTileSourceBase
import org.osmdroid.tileprovider.tilesource.TileSourceFactory
import org.osmdroid.util.MapTileIndex
import java.io.ByteArrayInputStream

/** Number of cached tiles and the size of the SQLite tile cache. */
data class TileCacheStats(val tiles: Long, val bytes: Long)

/**
 * The single [SqlTileWriter] used by both the map view and the offline downloader.
 *
 * They must share one writer: tiles downloaded by the downloader are read back by the map through
 * the same `Mapnik` cache rows. The writer is created lazily by the app container so opening the
 * 200 MB cache does not slow down a cold start that never opens the Map tab.
 */
class MapTileCache(context: Context) {

    private val appContext = context.applicationContext
    val tileSource: OnlineTileSourceBase = TileSourceFactory.MAPNIK

    private val writer: SqlTileWriter

    init {
        MapConfiguration.configure(appContext)
        // Startup cleanup scans the whole cache; the writer still trims it on save when needed.
        SqlTileWriter.setCleanupOnStart(false)
        writer = SqlTileWriter()
    }

    fun newProvider(context: Context): MapTileProviderBasic =
        MapTileProviderBasic(context.applicationContext, tileSource, writer)

    fun tileUrl(tile: MapTile): String =
        tileSource.getTileURLString(tileIndex(tile))

    suspend fun has(tile: MapTile): Boolean = withContext(Dispatchers.IO) {
        try {
            writer.exists(tileSource, tileIndex(tile))
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            false
        }
    }

    suspend fun save(tile: MapTile, bytes: ByteArray): Boolean =
        withContext(Dispatchers.IO) {
            if (bytes.isEmpty()) return@withContext false
            val index = tileIndex(tile)
            try {
                // saveFile's boolean result is unreliable in osmdroid 6.1.20; verify the row.
                // A far-future expiry keeps a downloaded offline area readable and avoids the live
                // map treating it as stale and re-downloading it while online.
                writer.saveFile(tileSource, index, ByteArrayInputStream(bytes), Long.MAX_VALUE)
                writer.exists(tileSource, index)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                false
            }
        }

    suspend fun stats(): TileCacheStats = withContext(Dispatchers.IO) {
        try {
            TileCacheStats(
                tiles = writer.getRowCount(tileSource.name()),
                bytes = writer.getSize(),
            )
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            TileCacheStats(tiles = 0L, bytes = 0L)
        }
    }

    private fun tileIndex(tile: MapTile): Long =
        MapTileIndex.getTileIndex(tile.zoom, tile.x, tile.y)
}
