package com.pekwaab.app.ui.drive

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.pekwaab.app.AppContainer
import com.pekwaab.app.data.obd2.Obd2Repository
import com.pekwaab.app.data.obd2.Obd2State
import com.pekwaab.app.data.repo.HazardsRepository
import com.pekwaab.app.data.repo.HazardsSnapshot
import com.pekwaab.app.data.repo.TrackingRepository
import com.pekwaab.app.data.repo.TrackingState
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Drives the tracking session, refreshes the live energy estimate and preloads hazards for the
 * current area (and the recorded trip bounding box, when there is one).
 */
class DriveViewModel(
    private val tracking: TrackingRepository,
    private val hazards: HazardsRepository,
    obd2: Obd2Repository,
) : ViewModel() {

    val state: StateFlow<TrackingState> = tracking.state
    val hazardsSnapshot: StateFlow<HazardsSnapshot> = hazards.snapshot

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
    }

    fun start() {
        tracking.start()
    }

    fun stop() {
        tracking.stop()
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

    companion object {
        private const val ESTIMATE_REFRESH_MS = 5_000L
        private const val HAZARD_PRELOAD_EVERY_POINTS = 20

        fun factory(container: AppContainer): ViewModelProvider.Factory = viewModelFactory {
            initializer {
                DriveViewModel(
                    container.trackingRepository,
                    container.hazardsRepository,
                    container.obd2Repository,
                )
            }
        }
    }
}
