package cc.mydriver.app.duty

import android.Manifest
import android.annotation.SuppressLint
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Build
import android.os.Looper
import android.os.SystemClock
import androidx.core.content.ContextCompat
import com.google.android.gms.location.ActivityRecognition
import com.google.android.gms.location.ActivityTransition
import com.google.android.gms.location.ActivityTransitionRequest
import com.google.android.gms.location.ActivityTransitionResult
import com.google.android.gms.location.DetectedActivity
import com.google.android.gms.location.Geofence
import com.google.android.gms.location.GeofencingEvent
import com.google.android.gms.location.GeofencingRequest
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority as GmsPriority
import com.google.android.gms.tasks.CancellationTokenSource
import com.google.android.gms.tasks.Tasks
import java.util.concurrent.TimeUnit
import uniffi.md_ffi.FfiActivity

/**
 * The Android callbacks behind the ports: the fused location provider (raw high-accuracy fixes, UR-1 allows the phone's own
 * location services), the accelerometer, activity-recognition transitions and geofences. None of it is unit-tested (it needs a
 * phone); the decisions it carries out are the engine's.
 */
class DutyPlatform(private val context: Context, private val onFix: (GnssFix) -> Unit) : FenceRegistrar {
    private val fused = LocationServices.getFusedLocationProviderClient(context)
    private val sensors = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private var requested: LocationRequestSpec? = null

    /** A short sentence for the notification and the logs when something this layer needs is missing. */
    @Volatile
    var problem: String? = null
        private set

    private val callback = object : LocationCallback() {
        override fun onLocationResult(result: LocationResult) {
            for (l in result.locations) onFix(fixOf(l))
        }
    }

    private val motionListener = object : SensorEventListener {
        override fun onSensorChanged(e: SensorEvent) {
            val g = SensorManager.GRAVITY_EARTH
            DutyRuntime.get(context).motionPort.samples.offer(MotionSample(System.currentTimeMillis(), (e.values[0] / g * 1000).toInt(), (e.values[1] / g * 1000).toInt(), (e.values[2] / g * 1000).toInt()))
        }

        override fun onAccuracyChanged(s: Sensor?, a: Int) = Unit
    }

    private fun granted(permission: String) = ContextCompat.checkSelfPermission(context, permission) == PackageManager.PERMISSION_GRANTED

    /** Asks the provider for [spec] (null stops asking). The same request again is not repeated. */
    @SuppressLint("MissingPermission")
    fun configure(spec: LocationRequestSpec?) {
        if (spec == requested) return
        requested = spec
        fused.removeLocationUpdates(callback)
        if (spec == null) return
        if (!granted(Manifest.permission.ACCESS_FINE_LOCATION)) {
            problem = "Location permission is off"
            return
        }
        problem = null
        val priority = if (spec.priority == Priority.HIGH) GmsPriority.PRIORITY_HIGH_ACCURACY else GmsPriority.PRIORITY_BALANCED_POWER_ACCURACY
        val request = LocationRequest.Builder(priority, spec.intervalMs).setMinUpdateIntervalMillis(spec.intervalMs).setMaxUpdateDelayMillis(0).setWaitForAccurateLocation(false).build()
        fused.requestLocationUpdates(request, callback, Looper.getMainLooper())
    }

    /** One fresh high-accuracy fix for the duty-start tap (waits up to [timeoutMs]; call it off the main thread), or null. */
    @SuppressLint("MissingPermission")
    fun currentFix(timeoutMs: Long): GnssFix? {
        if (!granted(Manifest.permission.ACCESS_FINE_LOCATION)) return null
        return try {
            val token = CancellationTokenSource()
            Tasks.await(fused.getCurrentLocation(GmsPriority.PRIORITY_HIGH_ACCURACY, token.token), timeoutMs, TimeUnit.MILLISECONDS)?.let(::fixOf)
        } catch (e: Exception) {
            null
        }
    }

    /** The accelerometer, read only while it is wanted (on duty and moving, DRIVE-005). */
    fun motion(on: Boolean) {
        sensors.unregisterListener(motionListener)
        if (!on) return
        sensors.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)?.let { sensors.registerListener(motionListener, it, SensorManager.SENSOR_DELAY_GAME) }
    }

    @SuppressLint("MissingPermission")
    fun activityUpdates(on: Boolean) {
        val pending = pending(DutyEventsReceiver.ACTION_ACTIVITY, 1)
        val client = ActivityRecognition.getClient(context)
        if (!on) {
            client.removeActivityTransitionUpdates(pending)
            return
        }
        if (!granted(Manifest.permission.ACTIVITY_RECOGNITION)) return
        val types = listOf(DetectedActivity.STILL, DetectedActivity.IN_VEHICLE, DetectedActivity.WALKING, DetectedActivity.ON_FOOT, DetectedActivity.ON_BICYCLE)
        val transitions = types.flatMap { t ->
            listOf(ActivityTransition.ACTIVITY_TRANSITION_ENTER, ActivityTransition.ACTIVITY_TRANSITION_EXIT).map { x ->
                ActivityTransition.Builder().setActivityType(t).setActivityTransition(x).build()
            }
        }
        client.requestActivityTransitionUpdates(ActivityTransitionRequest(transitions), pending)
    }

    @SuppressLint("MissingPermission")
    override fun add(id: Int, latE7: Int, lonE7: Int, radiusM: Int) {
        if (!granted(Manifest.permission.ACCESS_FINE_LOCATION)) return
        val fence = Geofence.Builder().setRequestId(id.toString()).setCircularRegion(latE7 / 1e7, lonE7 / 1e7, radiusM.toFloat())
            .setExpirationDuration(Geofence.NEVER_EXPIRE).setTransitionTypes(Geofence.GEOFENCE_TRANSITION_ENTER or Geofence.GEOFENCE_TRANSITION_EXIT).build()
        LocationServices.getGeofencingClient(context).addGeofences(GeofencingRequest.Builder().setInitialTrigger(0).addGeofence(fence).build(), pending(DutyEventsReceiver.ACTION_GEOFENCE, 2))
    }

    private fun pending(action: String, code: Int): PendingIntent {
        val intent = Intent(context, DutyEventsReceiver::class.java).setAction(action)
        val flags = PendingIntent.FLAG_UPDATE_CURRENT or if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
        return PendingIntent.getBroadcast(context, code, intent, flags)
    }

    companion object {
        fun fixOf(l: android.location.Location): GnssFix {
            val mock = if (Build.VERSION.SDK_INT >= 31) l.isMock else @Suppress("DEPRECATION") l.isFromMockProvider
            return GnssFix.of(l.latitude, l.longitude, if (l.hasAccuracy()) l.accuracy else 65_535f, l.time, l.elapsedRealtimeNanos / 1_000_000, mock)
        }
    }
}

/** Activity-recognition and geofence results, delivered by the platform to a broadcast (not exported). */
class DutyEventsReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val rt = DutyRuntime.get(context)
        when (intent.action) {
            ACTION_ACTIVITY -> if (ActivityTransitionResult.hasResult(intent)) {
                for (e in ActivityTransitionResult.extractResult(intent)?.transitionEvents.orEmpty()) {
                    val entered = e.transitionType == ActivityTransition.ACTIVITY_TRANSITION_ENTER
                    val isStill = e.activityType == DetectedActivity.STILL
                    if (!isStill && !entered) continue // leaving a movement says nothing yet
                    val kind = when (e.activityType) {
                        DetectedActivity.STILL -> FfiActivity.STILL
                        DetectedActivity.IN_VEHICLE -> FfiActivity.IN_VEHICLE
                        DetectedActivity.WALKING, DetectedActivity.ON_FOOT -> FfiActivity.WALKING
                        else -> FfiActivity.UNKNOWN
                    }
                    if (entered) rt.activityPort.events.offer(ActivityEvent(System.currentTimeMillis(), kind))
                    rt.post { rt.onActivity(isStill && entered, e.elapsedRealTimeNanos / 1_000_000) }
                }
            }
            ACTION_GEOFENCE -> GeofencingEvent.fromIntent(intent)?.takeUnless { it.hasError() }?.let { event ->
                val entered = event.geofenceTransition == Geofence.GEOFENCE_TRANSITION_ENTER
                for (g in event.triggeringGeofences.orEmpty()) {
                    g.requestId.toIntOrNull()?.let { rt.geofencePort.events.offer(FenceEvent(System.currentTimeMillis(), it, entered)) }
                }
            }
        }
    }

    companion object {
        const val ACTION_ACTIVITY = "cc.mydriver.app.duty.ACTIVITY"
        const val ACTION_GEOFENCE = "cc.mydriver.app.duty.GEOFENCE"
    }
}

/** The monotonic clock every duty time rule uses. */
fun elapsedNowMs(): Long = SystemClock.elapsedRealtime()

