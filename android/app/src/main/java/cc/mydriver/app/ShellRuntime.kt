package cc.mydriver.app

import android.app.Application
import android.content.Context
import android.content.SharedPreferences
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import uniffi.md_ffi.DriverApp
import uniffi.md_ffi.OwnerApp

/** [KeyValue] over SharedPreferences (`commit`, so a stored role is never lost to a kill). */
class PrefsKeyValue(private val prefs: SharedPreferences) : KeyValue {
    override fun get(key: String): String? = prefs.getString(key, null)
    override fun put(key: String, value: String) {
        check(prefs.edit().putString(key, value).commit()) { "could not store $key" }
    }
}

/**
 * The shell's one set of long-lived things: the role, the Keystore key store, the transport and the core of the chosen role. Only
 * the chosen role's core is ever made, and only through [core], which asks the [RoleStore] first (so the other role's screens and
 * data folder are unreachable in an install).
 */
class ShellRuntime(private val context: Context) {
    val prefs: SharedPreferences = context.getSharedPreferences("shell", Context.MODE_PRIVATE)
    val roles = RoleStore(PrefsKeyValue(prefs))
    val keyValue: KeyValue = PrefsKeyValue(prefs)

    // md-x-int-shell-duty: the device key is made against a server nonce and its attestation goes out with the enrolment request.
    private val attestation = cc.mydriver.app.duty.AttestationHolder()
    private val keys by lazy { cc.mydriver.app.duty.DutyHooks.attestedKeys(context, AndroidKeyStoreKeys(context), attestation) }
    private val net by lazy { cc.mydriver.app.duty.DutyHooks.attestingTransport(HttpNetTransport(Endpoints.baseUrl, BuildConfig.DEBUG, BuildConfig.VERSION_NAME), attestation) }
    private var owner: OwnerCore? = null
    private var driver: DriverCore? = null
    private val syncing = AtomicBoolean(false)
    private val worker = Executors.newSingleThreadExecutor { r -> Thread(r, "md-sync").apply { isDaemon = true } }

    private fun dir(name: String): String = File(context.filesDir, name).apply { mkdirs() }.absolutePath

    @Synchronized
    fun ownerCore(): OwnerCore {
        roles.require(Role.OWNER)
        return owner ?: OwnerCore(OwnerApp(net, keys, dir("owner"))).also { owner = it }
    }

    @Synchronized
    fun driverCore(): DriverCore {
        roles.require(Role.DRIVER)
        return driver ?: DriverCore(DriverApp(net, keys, dir("driver"))).also { driver = it }
    }

    /** The core of the chosen role (throws [RoleLockedException] when no role is chosen). */
    // md-x-int-shell-duty: the driver core is wrapped by the duty layer (service, fix on commands, find signals); both roles pull every 60 s in front.
    fun core(role: Role): AppCore {
        cc.mydriver.app.duty.DutyHooks.ensureFrontPull(context)
        return if (role == Role.OWNER) ownerCore() else cc.mydriver.app.duty.DutyHooks.wrapDriver(context, driverCore())
    }

    // md-x-int-w3-shell: the offline map packs of the chosen role (one MapPacks per role folder; the pages read it through the bridge).
    private val packObjects = HashMap<Role, uniffi.md_ffi.MapPacks>()
    private val packFetch = cc.mydriver.app.w3.PackFetchOnce()

    @Synchronized
    private fun packs(role: Role): uniffi.md_ffi.MapPacks =
        packObjects.getOrPut(role) { uniffi.md_ffi.MapPacks(net, keys, dir(if (role == Role.OWNER) "owner" else "driver")) }

    init {
        PackReaders.source = { runCatching { roles.chosen?.let { cc.mydriver.app.w3.UniffiPackReader(packs(it)) } }.getOrNull() }
    }

    fun isSignedUp(role: Role): Boolean = if (role == Role.OWNER) ownerCore().signedUp() else driverCore().enrolled()

    /** One sync round now, on the calling thread. Returns the K3 answer, or `{"ok":false,"error":"no_role"}` before a role exists. */
    fun syncNow(): String {
        val role = roles.chosen ?: return """{"ok":false,"error":"no_role"}"""
        val core = core(role)
        val answer = core.sync()
        cc.mydriver.app.acts.Notifier.afterSync(context, role, core, answer) // md-x-int-shell-acts: local notifications after each sync
        // md-x-int-w3-shell: the map packs are fetched once after sign-in, on this (the sync) thread, after the sync so the two never share the device folder at once.
        packFetch.afterSync(answer.contains("\"ok\":true"), { isSignedUp(role) }) { packs(role).fetch() }
        return answer
    }

    /** Asks for a sync on the shell's own thread; calls that arrive while one runs fold into it. [done] gets the answer. */
    fun requestSync(done: (String) -> Unit = {}) {
        if (roles.chosen == null || !syncing.compareAndSet(false, true)) return
        worker.execute {
            try {
                done(runCatching { syncNow() }.getOrElse { """{"ok":false,"error":"fault"}""" })
            } finally {
                syncing.set(false)
            }
        }
    }
}

class ShellApp : Application() {
    lateinit var runtime: ShellRuntime
        private set

    override fun onCreate() {
        super.onCreate()
        Foreground.install(this)
        runtime = ShellRuntime(this)
        if (runtime.roles.chosen != null) SyncScheduler.schedule(this)
    }
}

val Context.runtime: ShellRuntime get() = (applicationContext as ShellApp).runtime
