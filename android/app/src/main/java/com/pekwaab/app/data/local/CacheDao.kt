package com.pekwaab.app.data.local

import androidx.room.Dao
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.Query
import androidx.room.Transaction
import androidx.room.Update
import kotlinx.coroutines.flow.Flow

@Dao
interface CacheDao {

    @Query("SELECT * FROM cached_vehicle WHERE id = 1")
    suspend fun vehicle(): CachedVehicleEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putVehicle(entity: CachedVehicleEntity)

    @Query("DELETE FROM cached_vehicle")
    suspend fun clearVehicle()

    @Query("SELECT * FROM cached_hazard ORDER BY reported_at_ms DESC")
    suspend fun hazards(): List<CachedHazardEntity>

    @Query("SELECT MAX(cached_at_ms) FROM cached_hazard")
    suspend fun hazardsCachedAt(): Long?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putHazards(entities: List<CachedHazardEntity>)

    @Query("DELETE FROM cached_hazard")
    suspend fun clearHazards()

    /** Replaces the cached hazard list atomically (a refresh must never leave a half list). */
    @Transaction
    suspend fun replaceHazards(entities: List<CachedHazardEntity>) {
        clearHazards()
        putHazards(entities)
    }

    @Query("SELECT * FROM cached_estimate WHERE id = 1")
    suspend fun estimate(): CachedEstimateEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putEstimate(entity: CachedEstimateEntity)

    @Query("SELECT * FROM cached_route_plan WHERE id = 1")
    suspend fun routePlan(): CachedRoutePlanEntity?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putRoutePlan(entity: CachedRoutePlanEntity)

    @Query("DELETE FROM cached_route_plan")
    suspend fun clearRoutePlan()

    @Query("SELECT * FROM cached_traffic ORDER BY severity DESC, reported_at_ms DESC")
    suspend fun traffic(): List<CachedTrafficEntity>

    @Query("SELECT cached_at_ms FROM cached_traffic_meta WHERE id = 1")
    suspend fun trafficCachedAt(): Long?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putTraffic(entities: List<CachedTrafficEntity>)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putTrafficMeta(entity: CachedTrafficMetaEntity)

    @Query("DELETE FROM cached_traffic")
    suspend fun clearTraffic()

    @Query("DELETE FROM cached_traffic_meta")
    suspend fun clearTrafficMeta()

    /**
     * Replaces the cached traffic list and its fetch timestamp atomically (a refresh must never
     * leave a half list or a timestamp that does not match the list).
     */
    @Transaction
    suspend fun replaceTraffic(entities: List<CachedTrafficEntity>, cachedAtMs: Long) {
        clearTraffic()
        putTraffic(entities)
        putTrafficMeta(CachedTrafficMetaEntity(cachedAtMs = cachedAtMs))
    }

    @Insert
    suspend fun enqueue(report: PendingHazardReportEntity): Long

    @Query("SELECT * FROM pending_hazard_report WHERE attempts < :maxAttempts ORDER BY created_at_ms ASC")
    suspend fun pendingReports(maxAttempts: Int): List<PendingHazardReportEntity>

    @Query("SELECT COUNT(*) FROM pending_hazard_report WHERE attempts < :maxAttempts")
    suspend fun pendingCount(maxAttempts: Int): Int

    @Query("SELECT COUNT(*) FROM pending_hazard_report WHERE attempts < :maxAttempts")
    fun pendingCountFlow(maxAttempts: Int): Flow<Int>

    @Query("SELECT COUNT(*) FROM pending_hazard_report")
    suspend fun allPendingCount(): Int

    @Query("SELECT COUNT(*) FROM pending_hazard_report WHERE idempotency_key = :key")
    suspend fun pendingForKey(key: String): Int

    @Update
    suspend fun updatePending(report: PendingHazardReportEntity)

    @Query("DELETE FROM pending_hazard_report WHERE id = :id")
    suspend fun deletePending(id: Long)
}
