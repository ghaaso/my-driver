package cc.mydriver.app.duty

/** What the engine asks the phone to do; the service carries these out. */
sealed interface DutyEffect {
    /** Ask the location provider for this (null: stop asking). */
    data class Request(val spec: LocationRequestSpec?) : DutyEffect

    /** Read the motion sensor (only on duty and moving, DRIVE-005) or stop reading it. */
    data class Sensors(val on: Boolean) : DutyEffect

    /** Tell the driver, for as long as it is shown, that the owner is finding them (FIND-003). */
    object ShowFind : DutyEffect
    object HideFind : DutyEffect
    data class WriteFind(val session: String, val fixes: List<GnssFix>) : DutyEffect
    data class WriteParked(val fix: GnssFix) : DutyEffect

    /** Nothing is running any more: the foreground service ends. */
    object Stop : DutyEffect
}

/**
 * The decisions of the duty service, with no Android in them (so they run in the unit tests): when the position is asked for and
 * how often, when a stop begins, which fix is the parked one and what a find session keeps. Time is the phone's monotonic clock in
 * milliseconds. Not thread-safe: the service calls it from one thread.
 *
 * Position is collected on duty and during a find session and at no other time (MOV-002): a fix handed in with duty off and no
 * session open is dropped, not stored.
 */
class DutyEngine {
    var onDuty: Boolean = false
        private set
    val motion = MotionTracker()
    val find = FindSession()
    private val trail = ArrayDeque<GnssFix>()
    private var planned: LocationRequestSpec? = null
    private var plannedKnown = false
    private var sensorsOn = false

    /** The fixes held for the parked-fix choice (a ten-minute window at one a second). */
    fun trailSize(): Int = trail.size

    fun startDuty(): List<DutyEffect> {
        onDuty = true
        motion.reset()
        trail.clear()
        return plan(emptyList())
    }

    fun endDuty(): List<DutyEffect> {
        onDuty = false
        motion.reset()
        trail.clear()
        return plan(emptyList())
    }

    fun onFix(fix: GnssFix): List<DutyEffect> {
        if (!onDuty && !find.open) return emptyList()
        if (onDuty) {
            if (trail.size >= TRAIL_CAP) trail.removeFirst()
            trail.addLast(fix)
        }
        find.onFix(fix, onDuty)
        if (onDuty) motion.onFix(fix)
        return plan(emptyList())
    }

    /** The activity sensor said still or not still. */
    fun onActivity(still: Boolean, elapsedMs: Long): List<DutyEffect> {
        if (!onDuty) return emptyList()
        motion.onActivity(still, elapsedMs)
        return plan(stopEffects(elapsedMs))
    }

    fun onFindSignal(signal: FindSignal, elapsedMs: Long): List<DutyEffect> = plan(find.onSignal(signal, elapsedMs))

    /** Called about once a second by the service. */
    fun tick(elapsedMs: Long): List<DutyEffect> {
        val own = find.tick(elapsedMs) + if (onDuty) stopEffects(elapsedMs) else emptyList()
        return plan(own)
    }

    private fun stopEffects(elapsedMs: Long): List<DutyEffect> {
        if (!motion.tick(elapsedMs)) return emptyList()
        val parked = ParkedFix.best(trail.toList(), motion.stopStartMs) ?: return emptyList()
        return listOf(DutyEffect.WriteParked(parked))
    }

    private fun plan(own: List<DutyEffect>): List<DutyEffect> {
        val out = ArrayList(own)
        val spec = Cadence.of(onDuty, motion.state, find.open)
        if (!plannedKnown || spec != planned) {
            planned = spec
            plannedKnown = true
            out.add(DutyEffect.Request(spec))
        }
        val sensors = onDuty && motion.state == Motion.MOVING
        if (sensors != sensorsOn) {
            sensorsOn = sensors
            out.add(DutyEffect.Sensors(sensors))
        }
        if (!onDuty && !find.open) out.add(DutyEffect.Stop)
        return out
    }

    companion object {
        const val TRAIL_CAP = 600
    }
}
