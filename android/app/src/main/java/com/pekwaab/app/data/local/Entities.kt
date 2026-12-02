package com.pekwaab.app.data.local

import androidx.room.ColumnInfo
import androidx.room.Entity
import androidx.room.PrimaryKey

/**
 * Last vehicle profile seen from the backend, stored as the raw JSON payload so the API model stays
 * the single source of truth.
 */
@Entity(tableName = "cached_vehicle")
data class CachedVehicleEntity(
    @PrimaryKey val id: Int = SINGLETON_ID,
    val payload: String,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
) {
    companion object {
        const val SINGLETON_ID = 1
    }
}

/** A hazard from the last successful `GET /v1/hazards`, kept for offline display. */
@Entity(tableName = "cached_hazard")
data class CachedHazardEntity(
    @PrimaryKey val id: String,
    val kind: String,
    val lat: Double,
    val lon: Double,
    @ColumnInfo(name = "reported_at_ms") val reportedAtMs: Long,
    @ColumnInfo(name = "expires_at_ms") val expiresAtMs: Long?,
    val confidence: Double,
    val confirmations: Int,
    val denials: Int,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
)

/**
 * Hazard report created while offline (or while a flush failed).
 *
 * [idempotencyKey] is sent as the `Idempotency-Key` header so a retry cannot duplicate the report
 * on the backend. Rows stay until the upload succeeds or the backend rejects them permanently.
 */
@Entity(tableName = "pending_hazard_report")
data class PendingHazardReportEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    @ColumnInfo(name = "idempotency_key") val idempotencyKey: String,
    val kind: String,
    val lat: Double,
    val lon: Double,
    @ColumnInfo(name = "created_at_ms") val createdAtMs: Long,
    val attempts: Int = 0,
    @ColumnInfo(name = "last_attempt_at_ms") val lastAttemptAtMs: Long? = null,
    @ColumnInfo(name = "last_error") val lastError: String? = null,
)

/**
 * Last successful energy estimate. v0.0.1 never recomputes energy locally: when the API is
 * unreachable the cached estimate is shown, labelled as cached.
 */
@Entity(tableName = "cached_estimate")
data class CachedEstimateEntity(
    @PrimaryKey val id: Int = SINGLETON_ID,
    val payload: String,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
) {
    companion object {
        const val SINGLETON_ID = 1
    }
}

/**
 * Last planned route, stored as one JSON document holding the route, its energy estimate and the
 * charging plan. The route planner and the car screen read it when the API is unreachable.
 */
@Entity(tableName = "cached_route_plan")
data class CachedRoutePlanEntity(
    @PrimaryKey val id: Int = SINGLETON_ID,
    val payload: String,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
) {
    companion object {
        const val SINGLETON_ID = 1
    }
}

/** A traffic incident from the last successful `GET /v1/traffic`, kept for offline display. */
@Entity(tableName = "cached_traffic")
data class CachedTrafficEntity(
    @PrimaryKey val id: String,
    val kind: String,
    val lat: Double,
    val lon: Double,
    val severity: Int,
    @ColumnInfo(name = "delay_s") val delayS: Long?,
    @ColumnInfo(name = "reported_at_ms") val reportedAtMs: Long,
    @ColumnInfo(name = "expires_at_ms") val expiresAtMs: Long,
    val source: String,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
)

/**
 * Fetch timestamp of the traffic cache.
 *
 * A separate row keeps the timestamp meaningful even when the last refresh legitimately returned no
 * incidents (an empty table has no `MAX(cached_at_ms)`).
 */
@Entity(tableName = "cached_traffic_meta")
data class CachedTrafficMetaEntity(
    @PrimaryKey val id: Int = SINGLETON_ID,
    @ColumnInfo(name = "cached_at_ms") val cachedAtMs: Long,
) {
    companion object {
        const val SINGLETON_ID = 1
    }
}
