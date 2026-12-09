package cc.mydriver.app.duty

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import androidx.core.app.NotificationCompat
import java.util.concurrent.Executors

/** What the persistent notification says (MOV-004, PRV-008: it is there whenever a capture runs, and it cannot be dismissed). */
data class DutyNotice(val title: String, val text: String, val ongoing: Boolean = true) {
    companion object {
        fun of(onDuty: Boolean, findOpen: Boolean): DutyNotice = when {
            onDuty && findOpen -> DutyNotice("You are on duty", "Your location is being recorded. Your owner is also finding you now.")
            onDuty -> DutyNotice("You are on duty", "Your location is being recorded while you are on duty.")
            findOpen -> DutyNotice("Your owner is finding you", "Your location is shared with your owner for up to 15 minutes.")
            else -> DutyNotice("My Driver", "Not recording.")
        }
    }
}

object DutyNotifications {
    const val CHANNEL = "duty"
    const val ID = 7001

    fun build(context: Context, notice: DutyNotice): Notification {
        val manager = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= 26 && manager.getNotificationChannel(CHANNEL) == null) {
            manager.createNotificationChannel(NotificationChannel(CHANNEL, "On duty", NotificationManager.IMPORTANCE_LOW).apply { description = "Shown while your location is being recorded" })
        }
        val open = PendingIntent.getActivity(context, 0, Intent(context, cc.mydriver.app.LauncherActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        return NotificationCompat.Builder(context, CHANNEL)
            .setSmallIcon(android.R.drawable.ic_menu_mylocation)
            .setContentTitle(notice.title)
            .setContentText(notice.text)
            .setOngoing(notice.ongoing)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .setContentIntent(open)
            .build()
    }
}

/**
 * The process-wide duty state: the engine, the five ports, the platform callbacks and the sink for the evidence. Everything that
 * touches the engine runs on the main thread ([post]); the sink is slow (it calls into the core), so its writes run on [io].
 */
class DutyRuntime private constructor(private val app: Context) {
    val engine = DutyEngine()
    val clockPort = ClockPort()
    val locationPort = LocationPort()
    val motionPort = MotionPort()
    val activityPort = ActivityPort()
    val platform = DutyPlatform(app) { fix -> post { onFix(fix) } }
    val geofencePort = GeofencePort(platform)
    private val main = Handler(Looper.getMainLooper())
    private val io = Executors.newSingleThreadExecutor { r -> Thread(r, "md-duty-io").apply { isDaemon = true } }
    private var service: DutyService? = null

    @Volatile
    var sink: RecordSink? = null

    /** The newest fix of the provider (kept only while a capture runs). */
    @Volatile
    var latest: GnssFix? = null
        private set

    /** What the driver was last told went wrong (no permission, the service could not start), or null. */
    @Volatile
    var problem: String? = null
        private set

    private val tick = object : Runnable {
        override fun run() {
            apply(engine.tick(elapsedNowMs()))
            if (service != null) main.postDelayed(this, 1_000)
        }
    }

    fun post(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) block() else main.post(block)
    }

    fun notice(): DutyNotice = DutyNotice.of(engine.onDuty, engine.find.open)

    // ---- from the shell ---------------------------------------------------------------------------------------------------

    /** Duty started by the tap: the service starts while the app is on screen (MOV-005). */
    fun dutyStarted(): Boolean {
        if (!startService(DutyService.ACTION_DUTY_START)) return false
        post { apply(engine.startDuty()); platform.activityUpdates(true) }
        return true
    }

    fun dutyEnded() = post {
        apply(engine.endDuty())
        platform.activityUpdates(false)
    }

    /** The server's find signal, from a sync (any thread). */
    fun findSignal(signal: FindSignal) = post {
        val before = engine.find.open
        val effects = engine.onFindSignal(signal, elapsedNowMs())
        if (signal is FindSignal.Open && !before && service == null && !startService(DutyService.ACTION_FIND)) {
            problem = "The find session could not start the location service"
        }
        apply(effects)
    }

    // ---- inside ---------------------------------------------------------------------------------------------------------------

    /** md-x-int-w3-shell: sends each fix on duty to the driver core as `traffic_fix` (set by [DutyHooks.wrapDriver]). */
    @Volatile
    var traffic: cc.mydriver.app.w3.TrafficFixSender? = null

    private fun onFix(fix: GnssFix) {
        latest = fix
        if (engine.onDuty) traffic?.offer(fix) { io.execute(it) }
        locationPort.fixes.offer(fix)
        apply(engine.onFix(fix))
    }

    fun onActivity(still: Boolean, elapsedMs: Long) = apply(engine.onActivity(still, elapsedMs))

    private fun startService(action: String): Boolean = try {
        val intent = Intent(app, DutyService::class.java).setAction(action)
        if (Build.VERSION.SDK_INT >= 26) app.startForegroundService(intent) else app.startService(intent)
        true
    } catch (e: Exception) {
        // The system refuses a location service started from the background without the all-the-time location permission.
        problem = "The location service could not start: ${e.javaClass.simpleName}"
        false
    }

    internal fun attach(s: DutyService) {
        service = s
        main.removeCallbacks(tick)
        main.postDelayed(tick, 1_000)
    }

    internal fun detach() {
        service = null
        main.removeCallbacks(tick)
    }

    private fun apply(effects: List<DutyEffect>) {
        for (e in effects) when (e) {
            is DutyEffect.Request -> platform.configure(e.spec)
            is DutyEffect.Sensors -> platform.motion(e.on)
            DutyEffect.ShowFind, DutyEffect.HideFind -> service?.refresh()
            is DutyEffect.WriteFind -> io.execute { sink?.findRecord(e.session, e.fixes) }
            is DutyEffect.WriteParked -> io.execute { sink?.parkedFix(e.fix) }
            DutyEffect.Stop -> service?.shutdown()
        }
    }

    companion object {
        @Volatile
        private var instance: DutyRuntime? = null

        fun get(context: Context): DutyRuntime = instance ?: synchronized(this) {
            instance ?: DutyRuntime(context.applicationContext).also { instance = it }
        }
    }
}

/**
 * The foreground service of type location (MOV-005, MOV-004, PRV-008, FIND-003). Started by the Start-duty tap while the app is on
 * screen, or by a find signal; it holds the persistent notification and ends when duty is over and no find session is open.
 */
class DutyService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val rt = DutyRuntime.get(this)
        rt.attach(this)
        // The notification goes up first: the system gives a started foreground service a few seconds to show one.
        val type = if (Build.VERSION.SDK_INT >= 29) ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION else 0
        val first = when (intent?.action) {
            ACTION_DUTY_START -> DutyNotice.of(true, rt.engine.find.open)
            ACTION_FIND -> DutyNotice.of(rt.engine.onDuty, true)
            else -> rt.notice()
        }
        if (Build.VERSION.SDK_INT >= 29) startForeground(DutyNotifications.ID, DutyNotifications.build(this, first), type) else startForeground(DutyNotifications.ID, DutyNotifications.build(this, first))
        if (intent == null) rt.post { if (!rt.engine.onDuty && !rt.engine.find.open) shutdown() } // restarted by the system with nothing to do
        return START_NOT_STICKY
    }

    fun refresh() {
        val rt = DutyRuntime.get(this)
        (getSystemService(NOTIFICATION_SERVICE) as NotificationManager).notify(DutyNotifications.ID, DutyNotifications.build(this, rt.notice()))
    }

    fun shutdown() {
        DutyRuntime.get(this).detach()
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        DutyRuntime.get(this).detach()
        super.onDestroy()
    }

    companion object {
        const val ACTION_DUTY_START = "cc.mydriver.app.duty.START"
        const val ACTION_FIND = "cc.mydriver.app.duty.FIND"
    }
}
