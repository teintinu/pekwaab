package com.pekwaab.app.data.sync

import android.content.Context
import androidx.work.BackoffPolicy
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.pekwaab.app.PekwaabApplication
import java.util.concurrent.TimeUnit

/**
 * Uploads hazard reports queued while offline.
 *
 * WorkManager waits for connectivity (network constraint), retries with exponential backoff and
 * keeps failing rows in the Room queue.
 */
class HazardSyncWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val app = applicationContext as? PekwaabApplication ?: return Result.success()
        val remaining = try {
            app.container.hazardsRepository.flushPendingReports()
        } catch (e: Exception) {
            return Result.retry()
        }
        return if (remaining == 0) Result.success() else Result.retry()
    }

    companion object {
        private const val UNIQUE_NAME = "pekwaab-hazard-sync"

        /** Schedules a flush; safe to call repeatedly (unique work, kept while pending). */
        fun enqueue(context: Context) {
            val request = OneTimeWorkRequestBuilder<HazardSyncWorker>()
                .setConstraints(
                    Constraints.Builder()
                        .setRequiredNetworkType(NetworkType.CONNECTED)
                        .build(),
                )
                .setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 30, TimeUnit.SECONDS)
                .build()
            WorkManager.getInstance(context.applicationContext)
                .enqueueUniqueWork(UNIQUE_NAME, ExistingWorkPolicy.KEEP, request)
        }
    }
}
