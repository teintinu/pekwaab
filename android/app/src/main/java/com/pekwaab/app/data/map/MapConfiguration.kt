package com.pekwaab.app.data.map

import android.content.Context
import com.pekwaab.app.BuildConfig
import org.osmdroid.config.Configuration
import java.io.File

/**
 * osmdroid setup shared by the map view and the offline downloader.
 *
 * The tile cache is a [org.osmdroid.tileprovider.modules.SqlTileWriter] database capped at
 * [CACHE_MAX_BYTES]. It lives in the app's private files directory, not in the system cache, so a
 * downloaded offline area survives the "clear cache" action and low-storage trimming.
 */
object MapConfiguration {

    const val CACHE_MAX_BYTES = 200L * 1024L * 1024L
    private const val CACHE_TRIM_BYTES = 180L * 1024L * 1024L

    /** OSM asks for an identifying User-Agent; see the tile policy note in android/README.md. */
    val userAgent: String = "Pekwaab/${BuildConfig.VERSION_NAME} (contact: pekwaab.com)"

    fun configure(context: Context) {
        val basePath = File(context.applicationContext.filesDir, "osmdroid")
        val tileCache = File(basePath, "tiles")
        Configuration.getInstance().apply {
            userAgentValue = userAgent
            osmdroidBasePath = basePath
            osmdroidTileCache = tileCache
            tileFileSystemCacheMaxBytes = CACHE_MAX_BYTES
            tileFileSystemCacheTrimBytes = CACHE_TRIM_BYTES
        }
    }
}
