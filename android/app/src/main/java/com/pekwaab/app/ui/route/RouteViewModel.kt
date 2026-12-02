package com.pekwaab.app.ui.route

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.R
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.PlacesRepository
import com.pekwaab.app.data.repo.RoutePlanSnapshot
import com.pekwaab.app.data.repo.RouteRepository
import com.pekwaab.app.data.repo.TrafficRepository
import com.pekwaab.app.data.repo.TrafficSnapshot
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.data.repo.VehicleRepository
import com.pekwaab.app.i18n.UiText
import com.pekwaab.app.util.BoundingBox
import com.pekwaab.app.util.Geo
import com.pekwaab.app.util.RouteGeometry
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.Locale

/**
 * Drives the route planner: destination search, origin resolution, planning and the traffic card.
 *
 * The screen only talks to repositories through this ViewModel; JSON and HTTP stay in `PekwaabApi`.
 */
class RouteViewModel(
    private val routes: RouteRepository,
    private val traffic: TrafficRepository,
    private val places: PlacesRepository,
    private val tracking: TrackingRepository,
    private val vehicles: VehicleRepository,
    private val hazards: HazardsRepository,
) : ViewModel() {

    data class UiState(
        val query: String = "",
        val searching: Boolean = false,
        val results: List<Place> = emptyList(),
        val searchError: UiText? = null,
        val selectedPlace: Place? = null,
        val manualMode: Boolean = false,
        val manualLat: String = "",
        val manualLon: String = "",
        val originLat: Double? = null,
        val originLon: Double? = null,
        val originFromGps: Boolean = false,
        val locating: Boolean = false,
        val trafficRefreshing: Boolean = false,
        val trafficError: UiText? = null,
        val message: UiText? = null,
    )

    val plan: StateFlow<RoutePlanSnapshot> = routes.snapshot
    val trafficSnapshot: StateFlow<TrafficSnapshot> = traffic.snapshot

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    private var searchJob: Job? = null

    init {
        viewModelScope.launch {
            // Offline cold start: show the last plan and traffic until the network answers.
            routes.loadCached()
            traffic.loadCached()
        }
        viewModelScope.launch {
            updateOrigin()
            refreshTraffic()
        }
    }

    fun onQueryChange(value: String) {
        _state.update { it.copy(query = value) }
        searchJob?.cancel()
        if (value.trim().length < PlacesRepository.MIN_QUERY_CHARS) {
            _state.update { it.copy(searching = false, results = emptyList(), searchError = null) }
            return
        }
        searchJob = viewModelScope.launch {
            delay(SEARCH_DEBOUNCE_MS)
            _state.update { it.copy(searching = true, searchError = null) }
            try {
                val results = places.search(value, searchBox())
                _state.update { it.copy(searching = false, results = results) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        searching = false,
                        results = emptyList(),
                        searchError = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_search),
                    )
                }
            }
        }
    }

    fun onPickPlace(place: Place) {
        searchJob?.cancel()
        _state.update {
            it.copy(
                selectedPlace = place,
                query = place.name,
                results = emptyList(),
                searchError = null,
                searching = false,
                manualLat = "",
                manualLon = "",
                manualMode = false,
            )
        }
    }

    fun setManualMode(enabled: Boolean) = _state.update {
        it.copy(manualMode = enabled, searchError = null)
    }

    /**
     * Plans to an explicit coordinate, used by the Map tab's long-press destination.
     *
     * The coordinates are written to the manual fields first so the Route tab shows the same
     * destination and the route can be retried there if planning fails.
     */
    fun planTo(lat: Double, lon: Double) {
        if (!lat.isFinite() || !lon.isFinite() || lat !in -90.0..90.0 || lon !in -180.0..180.0) {
            _state.update { it.copy(message = UiText.Res(R.string.route_error_invalid_coordinates)) }
            return
        }
        searchJob?.cancel()
        _state.update {
            it.copy(
                selectedPlace = null,
                query = "",
                results = emptyList(),
                searching = false,
                searchError = null,
                manualMode = true,
                manualLat = Geo.apiNumber(lat),
                manualLon = Geo.apiNumber(lon),
                message = null,
            )
        }
        planRoute()
    }

    fun onManualLatChange(value: String) = _state.update { it.copy(manualLat = value) }

    fun onManualLonChange(value: String) = _state.update { it.copy(manualLon = value) }

    /** Re-reads the GPS fix (falling back to the default origin) and refreshes nearby traffic. */
    fun useCurrentPosition() {
        viewModelScope.launch {
            _state.update { it.copy(locating = true) }
            updateOrigin()
            _state.update { it.copy(locating = false) }
            refreshTraffic()
        }
    }

    fun planRoute() {
        if (plan.value.planning) return
        val destination = resolveDestination()
        if (destination == null) {
            _state.update {
                it.copy(message = UiText.Res(R.string.route_error_destination))
            }
            return
        }
        viewModelScope.launch {
            _state.update { it.copy(message = null, searchError = null) }
            val (originLat, originLon) = updateOrigin()
            val soc = runCatching { vehicles.load() }.getOrNull()?.profile?.batterySocPercent
            val snapshot = routes.plan(
                originLat = originLat,
                originLon = originLon,
                destinationLat = destination.lat,
                destinationLon = destination.lon,
                destinationLabel = destination.label,
                startSocPercent = soc,
            )
            if (snapshot.plan != null && !snapshot.fromCache) {
                preloadCoverage(snapshot)
            }
        }
    }

    fun clearRoute() {
        viewModelScope.launch {
            routes.clear()
            _state.update {
                it.copy(
                    selectedPlace = null,
                    query = "",
                    results = emptyList(),
                    manualLat = "",
                    manualLon = "",
                    manualMode = false,
                    message = null,
                    searchError = null,
                )
            }
        }
    }

    fun refreshTraffic() {
        if (_state.value.trafficRefreshing) return
        viewModelScope.launch {
            _state.update { it.copy(trafficRefreshing = true, trafficError = null) }
            try {
                val box = trafficBox()
                traffic.refreshForBox(box)
                _state.update { it.copy(trafficRefreshing = false) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _state.update {
                    it.copy(
                        trafficRefreshing = false,
                        trafficError = e.message?.let(UiText::Raw) ?: UiText.Res(R.string.route_error_traffic),
                    )
                }
            }
        }
    }

    /** Caches hazards and traffic for the route box plus the domain's 3 km corridor. */
    private suspend fun preloadCoverage(snapshot: RoutePlanSnapshot) {
        val geometry = snapshot.plan?.route?.geometry ?: return
        val box = RouteGeometry.boundingBox(geometry)
            ?.paddedByMeters(RouteRepository.ROUTE_CORRIDOR_M)
            ?: return
        runCatching { hazards.refreshForBox(box) }
        runCatching { traffic.refreshForBox(box) }
    }

    private suspend fun updateOrigin(): Pair<Double, Double> {
        val fix = tracking.currentLatLon()
        val lat = fix?.first ?: RouteRepository.DEFAULT_LAT
        val lon = fix?.second ?: RouteRepository.DEFAULT_LON
        _state.update {
            it.copy(originLat = lat, originLon = lon, originFromGps = fix != null)
        }
        return lat to lon
    }

    private data class Destination(val lat: Double, val lon: Double, val label: String)

    private fun resolveDestination(): Destination? {
        val current = _state.value
        val latText = current.manualLat.trim()
        val lonText = current.manualLon.trim()
        if (latText.isNotEmpty() || lonText.isNotEmpty()) {
            val lat = latText.toDoubleOrNull()
            val lon = lonText.toDoubleOrNull()
            if (lat == null || lon == null || lat !in -90.0..90.0 || lon !in -180.0..180.0) {
                return null
            }
            return Destination(lat, lon, String.format(Locale.getDefault(), "%.5f, %.5f", lat, lon))
        }
        val place = current.selectedPlace ?: return null
        return Destination(place.lat, place.lon, place.name)
    }

    /** Search inside a box around the origin so far-away places do not dominate the list. */
    private fun searchBox(): BoundingBox? {
        val current = _state.value
        val lat = current.originLat ?: return null
        val lon = current.originLon ?: return null
        return BoundingBox.around(lat, lon, SEARCH_RADIUS_M)
    }

    /** Incidents along the planned route when there is one, otherwise around the current origin. */
    private fun trafficBox(): BoundingBox {
        val cachedPlan = plan.value.plan
        if (cachedPlan != null) {
            val geometry = cachedPlan.route.geometry
            val box = RouteGeometry.boundingBox(geometry)
            if (box != null) return box.paddedByMeters(RouteRepository.ROUTE_CORRIDOR_M)
        }
        val current = _state.value
        return BoundingBox.around(
            current.originLat ?: RouteRepository.DEFAULT_LAT,
            current.originLon ?: RouteRepository.DEFAULT_LON,
            TrafficRepository.DEFAULT_RADIUS_M,
        )
    }

    companion object {
        /** Search is debounced so a call happens only after the user pauses typing. */
        const val SEARCH_DEBOUNCE_MS = 350L

        /** Empty search results are kept local to a 50 km box around the origin. */
        const val SEARCH_RADIUS_M = 50_000.0

        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                RouteViewModel(
                    container.routeRepository,
                    container.trafficRepository,
                    container.placesRepository,
                    container.trackingRepository,
                    container.vehicleRepository,
                    container.hazardsRepository,
                )
            }
        }
    }
}
