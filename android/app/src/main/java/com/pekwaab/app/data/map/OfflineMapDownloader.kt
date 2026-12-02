package com.pekwaab.app.data.map

import com.pekwaab.app.util.MapTile
import com.pekwaab.app.util.TileDownloadPlan
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.IOException
import java.util.concurrent.TimeUnit

/** One progress tick for the offline download UI. */
data class TileDownloadProgress(val done: Int, val total: Int, val tile: MapTile)

/** Result of a download; failures are counted, not thrown, unless the server looks unreachable. */
data class TileDownloadSummary(
    val downloaded: Int,
    val skipped: Int,
    val failed: Int,
    val total: Int,
)

/**
 * Downloads a capped [TileDownloadPlan] into osmdroid's [MapTileCache].
 *
 * osmdroid's own `CacheManager` refuses the Mapnik source because of its no-bulk-download policy,
 * and it cannot enforce a per-request tile cap, so this small coroutine downloader is used instead.
 * It is deliberately sequential and spaced by [requestSpacingMs] to stay gentle on the public OSM
 * tile servers; see the caveat in android/README.md.
 */
class OfflineMapDownloader(
    private val cache: MapTileCache,
    private val client: OkHttpClient = defaultClient(),
    private val requestSpacingMs: Long = REQUEST_SPACING_MS,
) {

    suspend fun download(
        plan: TileDownloadPlan,
        onProgress: (TileDownloadProgress) -> Unit,
    ): TileDownloadSummary = withContext(Dispatchers.IO) {
        var downloaded = 0
        var skipped = 0
        var failed = 0
        var consecutiveFailures = 0
        for ((index, tile) in plan.tiles.withIndex()) {
            ensureActive()
            if (cache.has(tile)) {
                skipped += 1
                consecutiveFailures = 0
            } else {
                val request = Request.Builder()
                    .url(cache.tileUrl(tile))
                    .header("User-Agent", MapConfiguration.userAgent)
                    .header("Accept", "image/png,image/*;q=0.8")
                    .build()
                try {
                    client.newCall(request).execute().use { response ->
                        val contentType = response.header("Content-Type").orEmpty()
                        if (!response.isSuccessful || !contentType.startsWith("image/", ignoreCase = true)) {
                            failed += 1
                            consecutiveFailures += 1
                        } else {
                            val bytes = response.body?.bytes()
                            if (bytes != null && cache.save(tile, bytes)) {
                                downloaded += 1
                                consecutiveFailures = 0
                            } else {
                                failed += 1
                                consecutiveFailures += 1
                            }
                        }
                    }
                } catch (e: IOException) {
                    failed += 1
                    consecutiveFailures += 1
                }
                if (consecutiveFailures >= MAX_CONSECUTIVE_FAILURES) {
                    throw IOException("offline map download stopped after $failed failed tiles")
                }
                if (requestSpacingMs > 0) delay(requestSpacingMs)
            }
            onProgress(TileDownloadProgress(done = index + 1, total = plan.tiles.size, tile = tile))
        }
        TileDownloadSummary(
            downloaded = downloaded,
            skipped = skipped,
            failed = failed,
            total = plan.tiles.size,
        )
    }

    private companion object {
        /** OSM's policy allows at most two concurrent downloads; one spaced request is safer. */
        const val REQUEST_SPACING_MS = 100L
        const val MAX_CONSECUTIVE_FAILURES = 5

        fun defaultClient(): OkHttpClient = OkHttpClient.Builder()
            .connectTimeout(20, TimeUnit.SECONDS)
            .readTimeout(20, TimeUnit.SECONDS)
            .callTimeout(30, TimeUnit.SECONDS)
            .build()
    }
}
