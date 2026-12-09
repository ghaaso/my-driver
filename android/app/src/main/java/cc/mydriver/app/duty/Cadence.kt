package cc.mydriver.app.duty

enum class Priority { HIGH, BALANCED }

/** What the location provider is asked for; `null` anywhere below means "ask for nothing". */
data class LocationRequestSpec(val priority: Priority, val intervalMs: Long)

enum class Motion { MOVING, STOPPED }

/**
 * How often the phone asks for a position (md-location's sampler, restated for the phone's provider):
 * - moving on duty: HIGH every second (MOV-006, OA-11); the stored trail keeps about one fix in five seconds (the core's part);
 * - stopped or waiting on duty: BALANCED every five minutes (MOV-007);
 * - an open find session: HIGH every five seconds, on or off duty (FIND-002), never slower than the duty cadence;
 * - off duty with no find session: nothing at all (MOV-002).
 */
object Cadence {
    const val MOVING_MS = 1_000L
    const val STOPPED_MS = 5 * 60_000L
    const val FIND_MS = 5_000L

    fun of(onDuty: Boolean, motion: Motion, findOpen: Boolean): LocationRequestSpec? {
        val duty = if (!onDuty) null else if (motion == Motion.MOVING) LocationRequestSpec(Priority.HIGH, MOVING_MS) else LocationRequestSpec(Priority.BALANCED, STOPPED_MS)
        if (!findOpen) return duty
        val find = LocationRequestSpec(Priority.HIGH, FIND_MS)
        return if (duty != null && duty.priority == Priority.HIGH && duty.intervalMs <= FIND_MS) duty else find
    }
}

/**
 * Moving or stopped (MOV-008): the phone is stopped after five minutes of the activity sensor saying still, and moving again as soon
 * as it says anything else or a fix is 200 m or more from where the stop began. All times are the monotonic clock.
 */
class MotionTracker(private val stopAfterMs: Long = 5 * 60_000L, private val exitM: Double = 200.0) {
    var state: Motion = Motion.MOVING
        private set

    /** When the stop began (the first still reading), valid while [state] is STOPPED. */
    var stopStartMs: Long = 0
        private set
    private var stillSinceMs: Long? = null
    private var stopPoint: GnssFix? = null
    private var latest: GnssFix? = null

    fun onActivity(still: Boolean, elapsedMs: Long): Boolean {
        if (!still) {
            stillSinceMs = null
            return moveAgain()
        }
        if (stillSinceMs == null) stillSinceMs = elapsedMs
        return false
    }

    /** True when this fix ended a stop. */
    fun onFix(fix: GnssFix): Boolean {
        latest = fix
        val point = stopPoint
        return state == Motion.STOPPED && point != null && fix.distanceM(point) >= exitM && moveAgain()
    }

    /** True when the stop has just begun. */
    fun tick(elapsedMs: Long): Boolean {
        val since = stillSinceMs ?: return false
        if (state != Motion.MOVING || elapsedMs - since < stopAfterMs) return false
        state = Motion.STOPPED
        stopStartMs = since
        stopPoint = latest
        return true
    }

    fun reset() {
        state = Motion.MOVING
        stillSinceMs = null
        stopPoint = null
        latest = null
    }

    private fun moveAgain(): Boolean {
        if (state == Motion.MOVING) return false
        state = Motion.MOVING
        stopPoint = null
        return true
    }
}

/** The parked fix (FIND-006): the best-accuracy fix of a stop's first three minutes, never a mock one; the earliest wins a tie. */
object ParkedFix {
    const val WINDOW_MS = 3 * 60_000L

    fun best(trail: List<GnssFix>, stopStartMs: Long): GnssFix? =
        trail.filter { !it.mock && it.elapsedMs >= stopStartMs && it.elapsedMs - stopStartMs <= WINDOW_MS }
            .minWithOrNull(compareBy<GnssFix> { it.accuracyM }.thenBy { it.elapsedMs })
}
