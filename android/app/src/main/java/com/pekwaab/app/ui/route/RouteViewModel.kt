package com.pekwaab.app.ui.route

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.R
import com.pekwaab.app.data.model.ManeuverKind
import com.pekwaab.app.data.model.Place
import com.pekwaab.app.data.model.RouteStep
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.PlacesRepository
import com.pekwaab.app.data.repo.RoutePlanSnapshot
import com.pekwaab.app.data.repo.RouteRepository
import com.pekwaab.app.data.repo.TrafficRepository
import com.pekwaab.app.data.repo.TrafficSnapshot
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.data.repo.VehicleRepository
import com.pekwaab.app.guidance.GuidanceAnnouncement
import com.pekwaab.app.guidance.GuidanceEvent
import com.pekwaab.app.guidance.RouteGuidance
import com.pekwaab.app.guidance.RouteInstructions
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

    /**
     * Turn-by-turn state of the route screen.
     *
     * [announcement] is the next thing to speak; it is kept until a new instruction replaces it, and
     * [announcementId] only changes when a new one is produced, so the screen speaks each instruction
     * exactly once (see [RouteGuidance] for the no-repeat rules).
     */
    data class GuidanceUiState(
        val active: Boolean = false,
        val currentStepIndex: Int = -1,
        val announcement: UiText? = null,
        val announcementId: Long = 0L,
    )

    val plan: StateFlow<RoutePlanSnapshot> = routes.snapshot
    val trafficSnapshot: StateFlow<TrafficSnapshot> = traffic.snapshot

    private val _state = MutableStateFlow(UiState())
    val state: StateFlow<UiState> = _state.asStateFlow()

    private val _guidance = MutableStateFlow(GuidanceUiState())
    val guidance: StateFlow<GuidanceUiState> = _guidance.asStateFlow()

    private var searchJob: Job? = null
    private var guidanceJob: Job? = null
    private var guidanceRunner: RouteGuidance? = null

    /** Guidance starts a tracking session only when none is running, and stops only that one. */
    private var guidanceOwnsTracking = false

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
        // A new plan replaces the geometry and the steps the running guidance was built from.
        stopGuidance()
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

    /**
     * Starts turn-by-turn guidance for the planned route.
     *
     * Guidance consumes the live GPS fixes of [TrackingRepository]: it starts a tracking session
     * when none is running (location permission is checked by the screen) and stops it again on
     * [stopGuidance], so it never stops a trip the driver started from the Drive tab. The first fix
     * announces the departure instruction; afterwards [RouteGuidance] decides what to speak, and the
     * screen speaks the [GuidanceUiState.announcement] when its id changes.
     */
    fun startGuidance() {
        if (_guidance.value.active) return
        val route = plan.value.plan?.route ?: return
        guidanceOwnsTracking = !tracking.state.value.tracking
        if (!tracking.start()) {
            guidanceOwnsTracking = false
            _state.update { it.copy(message = UiText.Res(R.string.route_guidance_permission)) }
            return
        }
        val runner = RouteGuidance(geometry = route.geometry, steps = route.steps)
        guidanceRunner = runner
        _guidance.value = GuidanceUiState(active = true)
        guidanceJob = viewModelScope.launch {
            tracking.state.collect { fix ->
                val lat = fix.latitude ?: return@collect
                val lon = fix.longitude ?: return@collect
                consumeFix(runner, lat, lon)
            }
        }
    }

    /** Stops the guidance and the tracking session it started, if any. */
    fun stopGuidance() {
        guidanceJob?.cancel()
        guidanceJob = null
        guidanceRunner = null
        if (guidanceOwnsTracking) tracking.stop()
        guidanceOwnsTracking = false
        _guidance.value = GuidanceUiState()
    }

    private fun consumeFix(runner: RouteGuidance, lat: Double, lon: Double) {
        val update = runner.update(lat, lon)
        val steps = plan.value.plan?.route?.steps.orEmpty()
        val text = update.announcement?.let { announcementText(it, steps) }
        _guidance.update { current ->
            current.copy(
                currentStepIndex = update.progress?.currentStepIndex ?: current.currentStepIndex,
                announcement = text ?: current.announcement,
                announcementId = if (text == null) current.announcementId else current.announcementId + 1,
            )
        }
    }

    /** Localized copy of an announcement; the arrival uses the route's own arrival step when it has one. */
    private fun announcementText(announcement: GuidanceAnnouncement, steps: List<RouteStep>): UiText {
        val step = steps.getOrNull(announcement.stepIndex)
        return when (announcement.event) {
            GuidanceEvent.ARRIVAL -> step
                ?.takeIf { it.maneuver == ManeuverKind.ARRIVE }
                ?.let(RouteInstructions::instruction)
                ?: RouteInstructions.arrival()

            GuidanceEvent.APPROACHING -> step?.let(RouteInstructions::approaching) ?: RouteInstructions.arrival()

            GuidanceEvent.START, GuidanceEvent.STEP_CHANGE ->
                step?.let(RouteInstructions::instruction) ?: RouteInstructions.arrival()
        }
    }

    fun clearRoute() {
        // Clearing the route must stop speaking immediately, not on the next screen disposal.
        stopGuidance()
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

    /** Never leave the location updates of a guidance running after the screen is gone. */
    override fun onCleared() {
        stopGuidance()
        super.onCleared()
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
