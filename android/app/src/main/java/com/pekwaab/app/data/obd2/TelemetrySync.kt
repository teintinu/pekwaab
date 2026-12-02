package com.pekwaab.app.data.obd2

import android.util.Log
import com.pekwaab.app.data.api.ApiException
import com.pekwaab.app.data.api.Obd2TelemetryApi
import com.pekwaab.app.data.model.Obd2TelemetryRequest
import com.pekwaab.app.data.model.VehicleProfile
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

/** Upload state shown on the OBD-II screen. */
sealed interface TelemetrySyncStatus {
    /** No sample has been uploaded in this session yet. */
    data object Idle : TelemetrySyncStatus

    /** The backend answered 404, so there is no vehicle profile to update. */
    data object NotConfigured : TelemetrySyncStatus

    /** The last sample was accepted by the backend at [atMs]. */
    data class Synced(val atMs: Long) : TelemetrySyncStatus
}

/**
 * Uploads OBD-II samples to the trips service, best effort.
 *
 * Samples are read from [obd2State] and uploaded through [Obd2TelemetryApi] on [dispatch], so the
 * one-second polling loop never waits for HTTP. There is no queue: a failed upload is logged and
 * the next sample tries again.
 *
 * The backend only stores the state of charge, so a sample without one is never sent. The standard
 * PIDs cannot read an EV state of charge, hence [socProvider] supplies the last saved profile's
 * `battery_soc_percent`; a manufacturer-specific PID, when one is available, wins through
 * [Obd2Telemetry.socPercent].
 *
 * A 404 means the vehicle profile was never saved. Uploads stop until [onProfileSaved] is called
 * or the app restarts, and the screen shows "not configured".
 */
class TelemetrySync(
    private val api: Obd2TelemetryApi,
    private val obd2State: StateFlow<Obd2State>,
    private val online: StateFlow<Boolean>,
    private val socProvider: suspend () -> Double?,
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO),
    private val dispatch: CoroutineDispatcher = Dispatchers.IO,
    private val clock: () -> Long = System::currentTimeMillis,
    private val throttle: Obd2TelemetryThrottle = Obd2TelemetryThrottle(),
    private val log: (String, Throwable?) -> Unit = { message, error -> Log.w(TAG, message, error) },
) {
    private val _status = MutableStateFlow<TelemetrySyncStatus>(TelemetrySyncStatus.Idle)
    val status: StateFlow<TelemetrySyncStatus> = _status.asStateFlow()

    private var started = false

    /** Set after a 404; a saved profile or a restart is needed to try again. */
    @Volatile
    private var notConfigured = false

    @Volatile
    private var knownSocPercent: Double? = null

    /** The profile lookup is attempted once per connection to keep the polling loop untouched. */
    @Volatile
    private var socLookupAttempted = false

    /** At most one request is in flight; overlapping samples could land out of order. */
    @Volatile
    private var uploading = false

    /** Bumped on save so a 404 from an upload started before the save cannot latch again. */
    @Volatile
    private var profileGeneration = 0

    /** Starts observing the repository. Safe to call more than once. */
    fun start() {
        if (started) return
        started = true

        scope.launch {
            obd2State.map { it.connected }.distinctUntilChanged().collect { connected ->
                if (!connected) {
                    throttle.reset()
                    knownSocPercent = null
                    socLookupAttempted = false
                }
            }
        }
        scope.launch {
            // StateFlow already de-duplicates; a lookup that failed offline is retried on the
            // next sample after reconnecting.
            online.collect { isOnline ->
                if (!isOnline) socLookupAttempted = false
            }
        }
        scope.launch {
            obd2State.collect { snapshot ->
                if (snapshot.connected) maybeUpload(snapshot.telemetry)
            }
        }
    }

    /**
     * A profile was saved to the backend: clear the 404 latch and use its state of charge for the
     * next sample, which is allowed to upload immediately.
     */
    fun onProfileSaved(profile: VehicleProfile) {
        notConfigured = false
        profileGeneration++
        knownSocPercent = profile.batterySocPercent
        socLookupAttempted = true
        throttle.reset()
        if (_status.value == TelemetrySyncStatus.NotConfigured) {
            _status.value = TelemetrySyncStatus.Idle
        }
    }

    private suspend fun maybeUpload(sample: Obd2Telemetry) {
        if (notConfigured || !online.value || uploading) return

        val socPercent = sample.socPercent ?: knownSocPercent ?: lookupSocPercent()
        if (socPercent == null) return
        if (sample.socPercent != null) knownSocPercent = sample.socPercent

        val now = clock()
        if (!throttle.shouldSend(now, socPercent)) return

        val request = Obd2TelemetryRequest(
            socPercent = socPercent,
            speedKmh = sample.speedKmh,
            rpm = sample.rpm,
            voltage = sample.voltage,
        )
        uploading = true
        val generation = profileGeneration
        scope.launch(dispatch) {
            try {
                upload(request, generation)
            } finally {
                uploading = false
            }
        }
    }

    private suspend fun lookupSocPercent(): Double? {
        if (socLookupAttempted) return knownSocPercent
        socLookupAttempted = true
        return try {
            socProvider()?.also { knownSocPercent = it }
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            log("OBD-II profile state of charge lookup failed", e)
            null
        }
    }

    private suspend fun upload(request: Obd2TelemetryRequest, generation: Int) {
        try {
            api.postObd2Telemetry(request)
            _status.value = TelemetrySyncStatus.Synced(clock())
        } catch (e: CancellationException) {
            throw e
        } catch (e: ApiException) {
            if (e.status == 404) {
                // A save may have landed while this request was in flight; that 404 is stale.
                if (generation == profileGeneration) {
                    notConfigured = true
                    _status.value = TelemetrySyncStatus.NotConfigured
                }
            } else {
                log("OBD-II telemetry upload failed", e)
            }
        } catch (e: Exception) {
            log("OBD-II telemetry upload failed", e)
        }
    }

    private companion object {
        const val TAG = "TelemetrySync"
    }
}
