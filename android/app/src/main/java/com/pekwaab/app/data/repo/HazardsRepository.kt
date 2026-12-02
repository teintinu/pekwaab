package com.pekwaab.app.data.repo

import android.content.Context
import com.pekwaab.app.data.api.ApiException
import com.pekwaab.app.data.api.PekwaabApi
import com.pekwaab.app.data.local.CacheDao
import com.pekwaab.app.data.local.CachedHazardEntity
import com.pekwaab.app.data.local.PendingHazardReportEntity
import com.pekwaab.app.data.model.Hazard
import com.pekwaab.app.data.model.HazardAlert
import com.pekwaab.app.data.model.HazardKind
import com.pekwaab.app.data.sync.HazardSyncWorker
import com.pekwaab.app.util.BoundingBox
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.util.UUID

/** Result of a hazard report: always stored locally, [uploaded] tells if the backend already has it. */
data class HazardReportOutcome(
    val hazard: Hazard,
    val uploaded: Boolean,
)

/** Hazards as last seen, with the timestamp and whether the data came from the local cache. */
data class HazardsSnapshot(
    val hazards: List<Hazard> = emptyList(),
    val cachedAtMs: Long? = null,
    val fromCache: Boolean = false,
)

/**
 * Community hazards: nearby list, reports and votes, with an offline-first queue.
 *
 * * Reads: cached in Room on every success and served from Room when the backend is unreachable.
 * * Writes: a report is always stored in the `pending_hazard_report` queue first, then a flush is
 *   scheduled. Failures stay queued for [HazardSyncWorker] to retry with backoff.
 */
class HazardsRepository(
    context: Context,
    private val api: PekwaabApi,
    private val dao: CacheDao,
) {
    private val appContext = context.applicationContext
    private val preferences = appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    private val _snapshot = MutableStateFlow(HazardsSnapshot())
    val snapshot: StateFlow<HazardsSnapshot> = _snapshot.asStateFlow()

    private val _alertsMuted = MutableStateFlow(preferences.getBoolean(KEY_ALERTS_MUTED, false))

    /** Whether spoken proximity alerts are muted; persisted across app launches. */
    val alertsMuted: StateFlow<Boolean> = _alertsMuted.asStateFlow()

    fun pendingCountFlow(): Flow<Int> = dao.pendingCountFlow(MAX_UPLOAD_ATTEMPTS)

    /** Reports still eligible for automatic upload (the domain stops after 5 attempts). */
    suspend fun pendingCount(): Int = dao.pendingCount(MAX_UPLOAD_ATTEMPTS)

    /** Reports that exhausted the retry budget and will not be retried automatically. */
    suspend fun deadLetterCount(): Int = dao.allPendingCount() - dao.pendingCount(MAX_UPLOAD_ATTEMPTS)

    /** Fills the in-memory snapshot from Room without touching the network. */
    suspend fun loadCached(): HazardsSnapshot {
        val cachedAt = dao.hazardsCachedAt()
        val snapshot = HazardsSnapshot(
            hazards = dao.hazards().map { it.toModel() },
            cachedAtMs = cachedAt,
            fromCache = cachedAt != null,
        )
        if (_snapshot.value.hazards.isEmpty()) {
            _snapshot.value = snapshot
        }
        return snapshot
    }

    suspend fun refresh(lat: Double, lon: Double, radiusMeters: Double = DEFAULT_RADIUS_M): HazardsSnapshot =
        refreshForBox(BoundingBox.around(lat, lon, radiusMeters))

    /** Preload for an arbitrary area, e.g. the tracked trip bounding box. */
    suspend fun refreshForBox(box: BoundingBox): HazardsSnapshot = try {
        val hazards = api.getHazards(box).sortedByDescending { it.reportedAtMs }
        val now = System.currentTimeMillis()
        dao.replaceHazards(hazards.map { it.toEntity(now) })
        HazardsSnapshot(hazards = hazards, cachedAtMs = now, fromCache = false)
            .also { _snapshot.value = it }
    } catch (e: CancellationException) {
        throw e
    } catch (e: Exception) {
        val cachedAt = dao.hazardsCachedAt()
        val cached = dao.hazards().map { it.toModel() }
        if (cachedAt == null) throw e
        HazardsSnapshot(hazards = cached, cachedAtMs = cachedAt, fromCache = true)
            .also { _snapshot.value = it }
    }

    /**
     * Queues a hazard report and tries to upload it immediately.
     *
     * The returned [Hazard] is a local placeholder (`id` starts with `pending-`); the backend copy
     * appears after the next successful refresh.
     */
    suspend fun report(kind: HazardKind, lat: Double, lon: Double): HazardReportOutcome {
        val now = System.currentTimeMillis()
        val idempotencyKey = UUID.randomUUID().toString()
        dao.enqueue(
            PendingHazardReportEntity(
                idempotencyKey = idempotencyKey,
                kind = kind.name,
                lat = lat,
                lon = lon,
                createdAtMs = now,
            ),
        )
        flushPendingReports()
        HazardSyncWorker.enqueue(appContext)
        val uploaded = dao.pendingForKey(idempotencyKey) == 0
        val hazard = Hazard(
            id = "pending-$idempotencyKey",
            kind = kind,
            lat = lat,
            lon = lon,
            reportedAtMs = now,
            confidence = 0.0,
        )
        return HazardReportOutcome(hazard = hazard, uploaded = uploaded)
    }

    /**
     * Uploads queued reports. Successful and permanently rejected rows are deleted, transient
     * failures stay queued with their attempt counter.
     *
     * @return the number of reports still pending.
     */
    suspend fun flushPendingReports(): Int {
        val pending = dao.pendingReports(MAX_UPLOAD_ATTEMPTS)
        for (report in pending) {
            val kind = runCatching { HazardKind.valueOf(report.kind) }.getOrNull()
            if (kind == null) {
                dao.deletePending(report.id)
                continue
            }
            try {
                api.reportHazard(
                    kind = kind,
                    lat = report.lat,
                    lon = report.lon,
                    reportedAtMs = report.createdAtMs,
                    idempotencyKey = report.idempotencyKey,
                )
                dao.deletePending(report.id)
            } catch (e: CancellationException) {
                throw e
            } catch (e: ApiException) {
                if (e.status in 400..499 && e.status != 408 && e.status != 429) {
                    // The backend will never accept this report; drop it instead of retrying forever.
                    dao.deletePending(report.id)
                } else {
                    dao.updatePending(report.failed(e.message))
                }
            } catch (e: Exception) {
                // Likely offline: keep the row and stop hammering the network.
                dao.updatePending(report.failed(e.message))
                break
            }
        }
        return dao.pendingCount(MAX_UPLOAD_ATTEMPTS)
    }

    suspend fun vote(hazard: Hazard, confirm: Boolean) {
        api.voteHazard(hazard.id, confirm)
    }

    /**
     * Hazards ahead of the driver (`GET /v1/alerts`), nearest first.
     *
     * Filtering, ordering and the five-entry cap belong to the domain; this only forwards the
     * position and motion. Proximity alerts are deliberately not cached: a stale "ahead" list is
     * worse than no banner, so a failure is raised to the caller, which stays silent.
     */
    suspend fun alerts(
        lat: Double,
        lon: Double,
        headingDeg: Double?,
        speedMps: Double?,
    ): List<HazardAlert> = api.getHazardAlerts(
        lat = lat,
        lon = lon,
        headingDeg = headingDeg,
        speedMps = speedMps,
        lookaheadM = ALERT_LOOKAHEAD_M,
    )

    /** Persists the mute choice for spoken proximity alerts. */
    fun setAlertsMuted(muted: Boolean) {
        preferences.edit().putBoolean(KEY_ALERTS_MUTED, muted).apply()
        _alertsMuted.value = muted
    }

    private fun PendingHazardReportEntity.failed(message: String?): PendingHazardReportEntity = copy(
        attempts = attempts + 1,
        lastAttemptAtMs = System.currentTimeMillis(),
        lastError = message,
    )

    private fun Hazard.toEntity(cachedAtMs: Long): CachedHazardEntity = CachedHazardEntity(
        id = id,
        kind = kind.name,
        lat = lat,
        lon = lon,
        reportedAtMs = reportedAtMs,
        expiresAtMs = expiresAtMs,
        confidence = confidence,
        confirmations = confirmations,
        denials = denials,
        cachedAtMs = cachedAtMs,
    )

    private fun CachedHazardEntity.toModel(): Hazard = Hazard(
        id = id,
        kind = runCatching { HazardKind.valueOf(kind) }.getOrDefault(HazardKind.HAZARD),
        lat = lat,
        lon = lon,
        reportedAtMs = reportedAtMs,
        expiresAtMs = expiresAtMs,
        confidence = confidence,
        confirmations = confirmations,
        denials = denials,
    )

    companion object {
        const val DEFAULT_RADIUS_M = 2_000.0

        /** The domain stops retrying an offline report after this many failed uploads. */
        const val MAX_UPLOAD_ATTEMPTS = 5

        /** Look-ahead the domain applies to `GET /v1/alerts`; its own default is the same. */
        private const val ALERT_LOOKAHEAD_M = 800.0

        private const val PREFS_NAME = "pekwaab_hazard_alerts"
        private const val KEY_ALERTS_MUTED = "alerts_muted"
    }
}
