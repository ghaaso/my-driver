package cc.mydriver.app.duty

import android.app.Activity
import android.app.Application
import android.content.Context
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import cc.mydriver.app.AppCore
import cc.mydriver.app.AndroidKeyStoreKeys
import cc.mydriver.app.BuildConfig
import cc.mydriver.app.DriverCore
import cc.mydriver.app.Endpoints
import cc.mydriver.app.Foreground
import cc.mydriver.app.HttpNetTransport
import cc.mydriver.app.Json
import cc.mydriver.app.runtime
import uniffi.md_ffi.NetTransportFfi
import uniffi.md_ffi.SecureKeyStoreFfi
import uniffi.md_ffi.locationFindNotice

/** The page commands the duty layer reads or adds to (K-D2). */
object DutyCommands {
    /** Commands whose record carries where the phone is (md-driver's `attached_fix`). */
    val FIX_COMMANDS = setOf("duty_start", "duty_end", "parking_photo", "fuel_record", "emergency")

    fun nameOf(commandJson: String): String? {
        val m = runCatching { Json.parseObject(commandJson) }.getOrNull() ?: return null
        return listOf("cmd", "type", "name", "command").firstNotNullOfOrNull { m[it] as? String }
    }

    fun succeeded(answerJson: String): Boolean = answerJson.contains("\"ok\":true")

    /** The command with the phone's fix attached, unless the page sent one or there is no fix. */
    fun withFix(commandJson: String, fix: GnssFix?): String {
        if (fix == null) return commandJson
        val m = runCatching { Json.parseObject(commandJson) }.getOrNull() ?: return commandJson
        if (m["fix"] is Map<*, *>) return commandJson
        return Json.write(LinkedHashMap(m).apply { put("fix", fix.toCommandJson()) })
    }
}

/** What the Start-duty tap does to the phone. */
interface DutyControl {
    fun appVisible(): Boolean

    /** Starts the foreground location service; false when the system refused. */
    fun dutyStarted(): Boolean
    fun dutyEnded()
}

/**
 * The duty service follows the core's own answers: it starts when `duty_start` was accepted and stops when `duty_end` was. The
 * service only starts while the app is on screen (MOV-005); the tap is the visible app's own call.
 */
class DutyController(private val control: DutyControl) {
    fun onCommand(name: String?, answerJson: String): Boolean {
        if (!DutyCommands.succeeded(answerJson)) return false
        return when (name) {
            "duty_start" -> control.appVisible() && control.dutyStarted()
            "duty_end" -> {
                control.dutyEnded()
                true
            }
            else -> false
        }
    }
}

/** What a sync means for the duty layer: the evidence waiting for the core is offered again, signals are reported, a find signal acted on. */
class SyncWatcher(
    private val parser: FindNoticeParser,
    private val onFind: (FindSignal) -> Unit,
    private val flush: () -> Unit,
    private val report: () -> Unit,
) {
    fun afterSync(answerJson: String, dutyView: () -> String) {
        if (!DutyCommands.succeeded(answerJson)) return
        runCatching { flush() }
        runCatching { report() }
        val signal = FindSignals.fromAnswer(answerJson, parser) ?: runCatching { FindSignals.fromAnswer(dutyView(), parser) }.getOrNull()
        if (signal != null) onFind(signal)
    }
}

/** The driver's core with the duty layer around it: the fix on the commands that need one, the service on duty start and end, the watch after a sync. */
class DutyCore(
    private val inner: AppCore,
    private val controller: DutyController,
    private val fixes: () -> GnssFix?,
    private val watcher: SyncWatcher,
) : AppCore {
    override fun query(viewId: String, paramsJson: String): String = inner.query(viewId, paramsJson)

    override fun handle(commandJson: String): String {
        val name = DutyCommands.nameOf(commandJson)
        val sent = if (name in DutyCommands.FIX_COMMANDS) DutyCommands.withFix(commandJson, runCatching(fixes).getOrNull()) else commandJson
        val answer = inner.handle(sent)
        runCatching { controller.onCommand(name, answer) }
        return answer
    }

    override fun sync(): String {
        val answer = inner.sync()
        runCatching { watcher.afterSync(answer) { inner.query("duty", "{}") } }
        return answer
    }
}

/** The shell's three points of contact with this package (one line each in ShellRuntime). */
object DutyHooks {
    private var wrapped: Pair<DriverCore, AppCore>? = null
    private var front: FrontPull? = null

    /** The device key store with attestation (INT-01); [holder] is shared with [attestingTransport]. */
    fun attestedKeys(context: Context, plain: SecureKeyStoreFfi, holder: AttestationHolder): SecureKeyStoreFfi {
        val nonceTransport = HttpNetTransport(Endpoints.baseUrl, BuildConfig.DEBUG, BuildConfig.VERSION_NAME)
        return AttestedKeys(plain, AndroidDeviceKeyMaker(context), ServerNonce(nonceTransport), holder)
    }

    fun attestingTransport(inner: NetTransportFfi, holder: AttestationHolder): NetTransportFfi = AttestingTransport(inner, holder)

    /** Also starts the 60-second pull while the app is in front (once per process). */
    @Synchronized
    fun wrapDriver(context: Context, core: DriverCore): AppCore {
        ensureFrontPull(context)
        wrapped?.takeIf { it.first === core }?.let { return it.second }
        val rt = DutyRuntime.get(context)
        val sink = RetryingSink(CommandRecordSink { core.handle(it) })
        rt.sink = sink
        rt.traffic = cc.mydriver.app.w3.TrafficFixSender { core.handle(it) } // md-x-int-w3-shell
        val reporter = IntegrityReporter(AndroidProbeEnv(), sink, context.runtime.keyValue)
        val control = object : DutyControl {
            override fun appVisible(): Boolean = Foreground.activity != null
            override fun dutyStarted(): Boolean = rt.dutyStarted()
            override fun dutyEnded() = rt.dutyEnded()
        }
        val parser = FindNoticeParser { tier, body ->
            locationFindNotice(tier, body)?.let { if (it.open) FindSignal.Open(it.session.takeIf { s -> s.size == 16 }?.joinToString("") { b -> "%02x".format(b) }) else FindSignal.Closed }
        }
        val watcher = SyncWatcher(parser, rt::findSignal, sink::flush) { reporter.reportOnce() }
        val fixes = {
            val last = rt.latest
            if (last != null && elapsedNowMs() - last.elapsedMs < 10_000) last else rt.platform.currentFix(6_000)
        }
        return DutyCore(core, DutyController(control), fixes, watcher).also { wrapped = core to it }
    }

    /** Both roles: a pull every 60 seconds while any screen of the app is resumed. */
    @Synchronized
    fun ensureFrontPull(context: Context) {
        if (front != null) return
        val app = context.applicationContext as Application
        val main = Handler(Looper.getMainLooper())
        val pull = FrontPull(
            object : Ticker {
                override fun postDelayed(delayMs: Long, task: Runnable): () -> Unit {
                    main.postDelayed(task, delayMs)
                    return { main.removeCallbacks(task) }
                }
            },
            { app.runtime.requestSync() },
        )
        front = pull
        app.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            private var resumed = 0

            override fun onActivityResumed(a: Activity) {
                resumed++
                pull.onFront(true)
            }

            override fun onActivityPaused(a: Activity) {
                resumed = (resumed - 1).coerceAtLeast(0)
                if (resumed == 0) pull.onFront(false)
            }

            override fun onActivityCreated(a: Activity, s: Bundle?) = Unit
            override fun onActivityStarted(a: Activity) = Unit
            override fun onActivityStopped(a: Activity) = Unit
            override fun onActivitySaveInstanceState(a: Activity, s: Bundle) = Unit
            override fun onActivityDestroyed(a: Activity) = Unit
        })
        // The screen that asked for the core is already on its way to resume; one that is resumed now starts the pull too.
        if (Foreground.activity != null) pull.onFront(true)
    }
}
