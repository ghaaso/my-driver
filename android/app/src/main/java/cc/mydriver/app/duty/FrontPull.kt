package cc.mydriver.app.duty

/** Runs a task after a delay on the clock the caller owns (the main looper in the app, a hand-turned clock in the tests). */
interface Ticker {
    /** Schedules [task] once after [delayMs]; the returned function cancels it. */
    fun postDelayed(delayMs: Long, task: Runnable): () -> Unit
}

/**
 * A pull from the server every 60 seconds while the app is in front, and none while it is not (WATCH-006: the employer's 2-minute
 * target is met while the app is open; closed, the 15-minute WorkManager sync carries it). Coming to the front does not pull at
 * once (the screen already syncs when it opens); the first pull is a full period later.
 */
class FrontPull(private val ticker: Ticker, private val pull: () -> Unit, private val periodMs: Long = PERIOD_MS) {
    private var cancel: (() -> Unit)? = null

    val running: Boolean get() = cancel != null

    @Synchronized
    fun onFront(front: Boolean) {
        if (front) {
            if (cancel == null) schedule()
        } else {
            cancel?.invoke()
            cancel = null
        }
    }

    private fun schedule() {
        cancel = ticker.postDelayed(periodMs) {
            synchronized(this) { if (cancel == null) return@postDelayed }
            try {
                pull()
            } finally {
                synchronized(this) { if (cancel != null) schedule() }
            }
        }
    }

    companion object {
        const val PERIOD_MS = 60_000L
    }
}
