package com.pekwaab.app.ui.drive

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.data.ConnectivityMonitor
import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.data.obd2.Obd2Repository
import com.pekwaab.app.data.obd2.Obd2State
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.HazardsSnapshot
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.data.repo.TrackingState
import com.pekwaab.app.guidance.HazardAlertTracker
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Drives the tracking session, refreshes the live energy estimate and preloads hazards for the
 * current area (and the recorded trip bounding box, when there is one).
 *
 * While tracking, it also polls `GET /v1/alerts` every [ALERT_POLL_MS] with the heading and speed
 * derived from the GPS fixes, keeps the nearest alert for the dismissible banner and asks
 * [HazardAlertTracker] which new hazard to announce. Offline, stopped or failing requests are
 * skipped silently: the banner keeps the last good answer and nothing is spoken.
 */
class DriveViewModel(
    private val tracking: TrackingRepository,
    private val hazards: HazardsRepository,
    private val connectivity: ConnectivityMonitor,
    private val alertAnnouncer: HazardAlertAnnouncer,
    obd2: Obd2Repository,
) : ViewModel() {

    private val alertTracker = HazardAlertTracker()

    val state: StateFlow<TrackingState> = tracking.state
    val hazardsSnapshot: StateFlow<HazardsSnapshot> = hazards.snapshot

    /** Persistent mute choice for spoken proximity alerts. */
    val alertsMuted: StateFlow<Boolean> = hazards.alertsMuted

    private val _alert = MutableStateFlow<HazardAlert?>(null)

    /** Nearest hazard for the banner, or `null` when none is ahead or the driver dismissed it. */
    val alert: StateFlow<HazardAlert?> = _alert.asStateFlow()

    private var dismissedAlertId: String? = null

    /** Wall-clock start of the current session; a poll waits for a fix captured after it. */
    private var sessionStartedAtMs = 0L

    /** Live OBD-II values; the Drive screen prefers the adapter speed over GPS while connected. */
    val obd2State: StateFlow<Obd2State> = obd2.state

    init {
        viewModelScope.launch {
            // Offline cold start: show the last cached estimate and hazard list until the API answers.
            tracking.cachedEstimate()
            hazards.loadCached()
        }
        viewModelScope.launch {
            while (isActive) {
                delay(ESTIMATE_REFRESH_MS)
                if (tracking.state.value.tracking) {
                    tracking.refreshEstimate()
                }
            }
        }
        viewModelScope.launch {
            tracking.state
                .map { it.tracking to it.pointCount / HAZARD_PRELOAD_EVERY_POINTS }
                .distinctUntilChanged()
                .collect { (isTracking, _) ->
                    if (isTracking) preloadHazards()
                }
        }
        viewModelScope.launch {
            while (isActive) {
                if (tracking.state.value.tracking) pollAlerts()
                delay(ALERT_POLL_MS)
            }
        }
        viewModelScope.launch {
            // Stopping the session must also forget what was announced and drop the banner.
            tracking.state
                .map { it.tracking }
                .distinctUntilChanged()
                .collect { isTracking -> if (!isTracking) clearAlerts() }
        }
    }

    fun start() {
        if (tracking.start()) sessionStartedAtMs = System.currentTimeMillis()
    }

    fun stop() {
        tracking.stop()
    }

    /** Hides the current banner until a different hazard becomes the nearest one. */
    fun dismissAlert() {
        dismissedAlertId = _alert.value?.hazardId ?: return
        _alert.value = null
    }

    /** Persists the mute choice; muting also silences an announcement already in flight. */
    fun setAlertsMuted(muted: Boolean) {
        hazards.setAlertsMuted(muted)
        if (muted) alertAnnouncer.stop()
    }

    /** Preloads hazards for the trip bbox when available, otherwise around the current position. */
    fun preloadHazards() {
        viewModelScope.launch {
            val box = tracking.tripBoundingBox()
            if (box != null) {
                runCatching { hazards.refreshForBox(box) }
                return@launch
            }
            val position = tracking.currentLatLon() ?: return@launch
            runCatching { hazards.refresh(position.first, position.second) }
        }
    }

    private suspend fun pollAlerts() {
        val snapshot = tracking.state.value
        if (!snapshot.tracking || !connectivity.online.value) return
        // Do not ask about the position left over from the previous session; wait for a new fix.
        val fixAtMs = snapshot.lastFixAtMs ?: return
        if (fixAtMs < sessionStartedAtMs) return
        val lat = snapshot.latitude ?: return
        val lon = snapshot.longitude ?: return
        val alerts = try {
            hazards.alerts(
                lat = lat,
                lon = lon,
                headingDeg = snapshot.headingDeg,
                speedMps = snapshot.speedMps,
            )
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            // Offline or a backend failure: stay silent and keep the last good banner.
            return
        }
        // The request may outlive the tracking session; do not resurrect a stopped banner.
        if (!tracking.state.value.tracking) return
        val usable = alerts.filter { it.hazardId.isNotBlank() }
        if (usable.isEmpty()) dismissedAlertId = null
        _alert.value = usable.firstOrNull()?.takeIf { it.hazardId != dismissedAlertId }
        val next = alertTracker.next(usable, hazards.alertsMuted.value)
        if (next != null) alertAnnouncer.announce(next)
    }

    private fun clearAlerts() {
        alertTracker.reset()
        dismissedAlertId = null
        _alert.value = null
        alertAnnouncer.stop()
    }

    companion object {
        private const val ESTIMATE_REFRESH_MS = 5_000L
        private const val HAZARD_PRELOAD_EVERY_POINTS = 20
        private const val ALERT_POLL_MS = 5_000L

        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                DriveViewModel(
                    container.trackingRepository,
                    container.hazardsRepository,
                    container.connectivity,
                    container.hazardAlertAnnouncer,
                    container.obd2Repository,
                )
            }
        }
    }
}
