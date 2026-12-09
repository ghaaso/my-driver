package cc.mydriver.app

import android.content.Context
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.Worker
import androidx.work.WorkerParameters
import androidx.work.WorkManager
import java.util.concurrent.TimeUnit

/**
 * Sync happens three ways: when the app opens (MainActivity.onResume), after each write (the bridge's `afterHandle`, folded so a
 * burst of writes is one round) and every 15 minutes in the background through WorkManager (its smallest period). No push.
 */
object SyncScheduler {
    const val WORK_NAME = "md-sync"
    const val PERIOD_MINUTES = 15L

    fun schedule(context: Context) {
        val request = PeriodicWorkRequestBuilder<SyncWorker>(PERIOD_MINUTES, TimeUnit.MINUTES)
            .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
            .build()
        WorkManager.getInstance(context).enqueueUniquePeriodicWork(WORK_NAME, ExistingPeriodicWorkPolicy.KEEP, request)
    }
}

class SyncWorker(context: Context, params: WorkerParameters) : Worker(context, params) {
    override fun doWork(): Result {
        val answer = runCatching { applicationContext.runtime.syncNow() }.getOrElse { return Result.retry() }
        // "offline" and "fault" are tried again later by the next period; a refused or unenrolled phone has nothing to retry.
        return if (answer.contains("\"offline\"")) Result.retry() else Result.success()
    }
}

/** Whether an answer of `handle` means the write took, so the app should sync soon. */
object WriteWatcher {
    fun succeeded(answerJson: String): Boolean = answerJson.contains("\"ok\":true")
}
