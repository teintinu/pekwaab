package com.pekwaab.app.ui.map

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.data.ConnectivityMonitor
import com.pekwaab.app.R
import com.pekwaab.app.data.map.MapTileCache
import com.pekwaab.app.data.map.OfflineMapDownloader
import com.pekwaab.app.data.map.TileDownloadProgress
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.RouteRepository
import com.pekwaab.app.data.repo.TrafficRepository
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.util.BoundingBox
import com.pekwaab.app.util.MapTiles
import com.pekwaab.app.util.RouteGeometry
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** A WGS84 coordinate kept free of osmdroid types so the ViewModel stays plain Kotlin. */
data class LatLon(val lat: Double, val lon: Double)

/** Map camera as last left by the user, restored when the tab is opened again. */
data class MapCamera(val lat: Double, val lon: Double, val zoom: Double)

/** Progress and outcome of one "download offline map" action. */
data class MapDownloadState(
    val running: Boolean = false,
    val done: Int = 0,
    val total: Int = 0,
    val zoom: Int? = null,
    val capped: Boolean = false,
    val requestedTiles: Long = 0L,
    val resultTiles: Int = 0,
    val message: UiText? = null,
    val error: UiText? = null,
)

data class MapUiState(
    val camera: MapCamera? = null,
    val follow: Boolean = false,
    val position: LatLon? = null,
    val locating: Boolean = false,
    val pendingDestination: LatLon? = null,
    val download: MapDownloadState = MapDownloadState(),
    val cachedTiles: Long? = null,
    val cacheBytes: Long? = null,
)

/**
 * State holder for the Map tab: camera/follow state, the long-press destination, nearby hazards and
 * traffic, and the capped offline tile download.
 *
 * The ViewModel is activity-scoped (like the other tab ViewModels), so the camera, the pending
 * destination and a running download survive switching tabs.
 */
class MapViewModel(
    private val cache: MapTileCache,
    private val downloader: OfflineMapDownloader,
    private val hazards: HazardsRepository,
    private val traffic: TrafficRepository,
    private val routes: RouteRepository,
    private val tracking: TrackingRepository,
    private val connectivity: ConnectivityMonitor,
) : ViewModel() {

    private val _state = MutableStateFlow(MapUiState())
    val state: StateFlow<MapUiState> = _state.asStateFlow()

    init {
        viewModelScope.launch {
            // Offline cold start: room caches first, then a live refresh when the API answers.
            runCatching { routes.loadCached() }
            runCatching { hazards.loadCached() }
            runCatching { traffic.loadCached() }
            refreshStats()
            refreshCoverage()
            val fix = runCatching { tracking.currentLatLon() }.getOrNull()
            if (fix != null) {
                _state.update { it.copy(position = LatLon(fix.first, fix.second)) }
                refreshCoverage()
            }
        }
        // While the Drive tab records, keep following the live fix.
        viewModelScope.launch {
            tracking.state.collect { snapshot ->
                val lat = snapshot.latitude
                val lon = snapshot.longitude
                if (lat != null && lon != null) {
                    _state.update { it.copy(position = LatLon(lat, lon)) }
                }
            }
        }
    }

    fun saveCamera(lat: Double, lon: Double, zoom: Double) {
        if (!lat.isFinite() || !lon.isFinite() || !zoom.isFinite()) return
        _state.update { it.copy(camera = MapCamera(lat, lon, zoom)) }
    }

    /** Reads a fresh fix for the recenter button when no tracked position exists yet. */
    fun refreshPosition() {
        viewModelScope.launch {
            _state.update { it.copy(locating = true) }
            val fix = runCatching { tracking.currentLatLon() }.getOrNull()
            _state.update {
                it.copy(
                    position = fix?.let { pair -> LatLon(pair.first, pair.second) } ?: it.position,
                    locating = false,
                )
            }
        }
    }

    fun setFollow(enabled: Boolean) = _state.update { it.copy(follow = enabled) }

    fun setDestination(lat: Double, lon: Double) {
        if (!lat.isFinite() || !lon.isFinite() || lat !in -90.0..90.0 || lon !in -180.0..180.0) return
        _state.update { it.copy(pendingDestination = LatLon(lat, lon)) }
    }

    fun clearDestination() = _state.update { it.copy(pendingDestination = null) }

    /** Refreshes hazards and traffic for the current route, or around the last fix. */
    fun refreshCoverage() {
        viewModelScope.launch {
            if (!connectivity.online.value) return@launch
            val box = coverageBox() ?: return@launch
            runCatching { hazards.refreshForBox(box) }
            runCatching { traffic.refreshForBox(box) }
        }
    }

    /**
     * Downloads the capped tile plan for [box] (the route bbox or the current viewport).
     *
     * The pure [MapTiles.planDownload] decides which whole zoom levels fit under
     * [MapTiles.TILE_CAP]; this only drives progress and reports when the cap cut the area short.
     */
    fun downloadFor(box: BoundingBox) {
        if (_state.value.download.running) return
        val plan = MapTiles.planDownload(
            box = box,
            minZoom = MapTiles.MIN_ZOOM,
            maxZoom = MapTiles.MAX_ZOOM,
            cap = MapTiles.TILE_CAP,
        )
        if (plan.tiles.isEmpty()) {
            _state.update {
                it.copy(
                    download = MapDownloadState(
                        capped = true,
                        requestedTiles = plan.requestedTiles,
                        message = UiText.plural(
                            R.plurals.map_download_too_large,
                            plan.requestedTiles.coerceAtMost(Int.MAX_VALUE.toLong()).toInt(),
                            plan.requestedTiles,
                            MapTiles.TILE_CAP,
                        ),
                    ),
                )
            }
            return
        }
        _state.update {
            it.copy(
                download = MapDownloadState(
                    running = true,
                    total = plan.tiles.size,
                    capped = plan.capped,
                    requestedTiles = plan.requestedTiles,
                ),
            )
        }
        viewModelScope.launch {
            try {
                val summary = downloader.download(plan) { progress -> onProgress(progress) }
                refreshStats()
                val message = when {
                    summary.failed > 0 -> null
                    plan.capped -> UiText.res(R.string.map_download_capped, MapTiles.TILE_CAP)
                    else -> UiText.plural(R.plurals.map_download_done, summary.total, summary.total)
                }
                val error = if (summary.failed > 0) {
                    UiText.res(R.string.map_download_partial, summary.failed, summary.total)
                } else {
                    null
                }
                _state.update {
                    it.copy(
                        download = it.download.copy(
                            running = false,
                            done = summary.total,
                            resultTiles = summary.total - summary.failed,
                            message = message,
                            error = error,
                        ),
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                refreshStats()
                _state.update {
                    it.copy(
                        download = it.download.copy(
                            running = false,
                            error = UiText.res(R.string.map_download_failed, e.message.orEmpty()),
                        ),
                    )
                }
            }
        }
    }

    private fun onProgress(progress: TileDownloadProgress) {
        _state.update {
            it.copy(
                download = it.download.copy(
                    done = progress.done,
                    zoom = progress.tile.zoom,
                ),
            )
        }
    }

    private fun refreshStats() {
        viewModelScope.launch {
            val stats = cache.stats()
            _state.update { it.copy(cachedTiles = stats.tiles, cacheBytes = stats.bytes) }
        }
    }

    /** Route bbox plus the domain's 3 km corridor, or a box around the last fix. */
    private fun coverageBox(): BoundingBox? {
        val geometry = routes.snapshot.value.plan?.route?.geometry.orEmpty()
        val routeBox = RouteGeometry.boundingBox(geometry)
            ?.paddedByMeters(RouteRepository.ROUTE_CORRIDOR_M)
        if (routeBox != null) return routeBox
        val position = _state.value.position ?: return null
        return BoundingBox.around(position.lat, position.lon, TrafficRepository.DEFAULT_RADIUS_M)
    }

    companion object {
        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                MapViewModel(
                    cache = container.mapTileCache,
                    downloader = container.offlineMapDownloader,
                    hazards = container.hazardsRepository,
                    traffic = container.trafficRepository,
                    routes = container.routeRepository,
                    tracking = container.trackingRepository,
                    connectivity = container.connectivity,
                )
            }
        }
    }
}
