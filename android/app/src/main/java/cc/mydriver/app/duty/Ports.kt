package cc.mydriver.app.duty

import uniffi.md_ffi.ActivitySourceFfi
import uniffi.md_ffi.ClockFfi
import uniffi.md_ffi.FfiActivity
import uniffi.md_ffi.FfiActivityReading
import uniffi.md_ffi.FfiFence
import uniffi.md_ffi.FfiGeofenceEvent
import uniffi.md_ffi.FfiLocationFix
import uniffi.md_ffi.FfiMotionSample
import uniffi.md_ffi.FfiPosition
import uniffi.md_ffi.GeofenceSourceFfi
import uniffi.md_ffi.LocationSourceFfi
import uniffi.md_ffi.MotionSensorSourceFfi

/**
 * The phone's side of md-core's sensing ports (md-ffi's foreign traits `LocationSourceFfi`, `MotionSensorSourceFfi`, `ClockFfi`,
 * `GeofenceSourceFfi`, `ActivitySourceFfi`). Each one only holds what the platform last reported and hands it to the core's `poll`;
 * the platform callbacks that fill them are in [DutyPlatform]. md-ffi range-checks everything that comes back through these
 * (positions, sizes), so a bad value from the phone is refused there.
 */
class ClockPort : ClockFfi {
    override fun nowUnixMs(): Long = System.currentTimeMillis()
}

/** Raw fixes (UR-9): the newest unread fix, or nothing. */
class LocationPort(val fixes: BoundedQueue<GnssFix> = BoundedQueue(64)) : LocationSourceFfi {
    override fun poll(): FfiLocationFix? = fixes.takeLatest()?.let { FfiLocationFix(it.atMs, FfiPosition(it.latE7, it.lonE7), it.accuracyM.toUInt()) }
}

class MotionSample(val atMs: Long, val xMg: Int, val yMg: Int, val zMg: Int)

class MotionPort(val samples: BoundedQueue<MotionSample> = BoundedQueue(512)) : MotionSensorSourceFfi {
    override fun poll(): FfiMotionSample? = samples.poll()?.let { FfiMotionSample(it.atMs, it.xMg, it.yMg, it.zMg) }
}

class ActivityEvent(val atMs: Long, val activity: FfiActivity)

class ActivityPort(val events: BoundedQueue<ActivityEvent> = BoundedQueue(32)) : ActivitySourceFfi {
    override fun poll(): FfiActivityReading? = events.poll()?.let { FfiActivityReading(it.atMs, it.activity) }
}

class FenceEvent(val atMs: Long, val fenceId: Int, val entered: Boolean)

/** Registers a circle with the platform's geofencing (MOV-016, MOV-019); [add] is called for each fence the core registers. */
fun interface FenceRegistrar {
    fun add(id: Int, latE7: Int, lonE7: Int, radiusM: Int)
}

class GeofencePort(private val registrar: FenceRegistrar, val events: BoundedQueue<FenceEvent> = BoundedQueue(32)) : GeofenceSourceFfi {
    override fun register(fence: FfiFence) {
        registrar.add(fence.id.toInt(), fence.centre.latE7, fence.centre.lonE7, fence.radiusM.toInt())
    }

    override fun poll(): FfiGeofenceEvent? = events.poll()?.let { FfiGeofenceEvent(it.atMs, it.fenceId.toUInt(), it.entered) }
}
