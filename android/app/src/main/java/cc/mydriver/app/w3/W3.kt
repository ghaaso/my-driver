package cc.mydriver.app.w3

import cc.mydriver.app.Json
import cc.mydriver.app.PackReader
import cc.mydriver.app.duty.GnssFix
import java.util.concurrent.atomic.AtomicBoolean
import uniffi.md_ffi.MapPacksInterface

// Unit md-x-int-w3-shell: the three small pieces the wiring needs that have no Android in them (so they run in the unit tests).

/**
 * The driver command `traffic_fix {fix}` (added to the driver core by md-x-int-w3-driver): while on duty each fix goes to the core,
 * which feeds md-traffic's aggregation. [fix] is the record form, the same JSON as `parked_fix`. Until the command exists the core
 * answers `not_built`; the answer is ignored. One send is in flight at a time and a fix that comes while one runs is skipped, so a
 * slow core never builds a queue. A mock fix says nothing about traffic and is not sent.
 */
class TrafficFixSender(private val handle: (String) -> String) {
    private val busy = AtomicBoolean(false)

    fun command(fix: GnssFix): String = Json.write(mapOf("cmd" to "traffic_fix", "fix" to fix.toRecordJson()))

    /** Sends [fix] through [run] (a background executor) unless one is already on its way. Returns whether it was handed over. */
    fun offer(fix: GnssFix, run: (Runnable) -> Unit): Boolean {
        if (fix.mock || !busy.compareAndSet(false, true)) return false
        run(Runnable {
            try {
                runCatching { handle(command(fix)) }
            } finally {
                busy.set(false)
            }
        })
        return true
    }
}

/**
 * The location permission in the two steps Android requires (INT-02, FIND-002): the foreground permissions first, and the
 * all-the-time permission (ACCESS_BACKGROUND_LOCATION) only afterwards, as a request of its own, and only once fine or coarse
 * location is granted. Before Android 10 (API 29) there is no such permission.
 */
class LocationAsk(private val sdk: Int, private val isGranted: (String) -> Boolean) {
    fun granted(permission: String): Boolean = isGranted(permission)

    /** The permissions of the first request: the foreground ones not yet granted. Never the background one. */
    fun foregroundMissing(): List<String> = FOREGROUND.filter { !granted(it) }

    /** Whether the second, separate request is due: location is granted and the all-the-time permission is not. */
    fun backgroundDue(): Boolean = sdk >= 29 && (granted(FINE) || granted(COARSE)) && !granted(BACKGROUND)

    /** What to request next: the missing foreground permissions, else (after they are granted) the background one, else nothing. */
    fun next(): List<String> = foregroundMissing().ifEmpty { if (backgroundDue()) listOf(BACKGROUND) else emptyList() }

    companion object {
        const val FINE = "android.permission.ACCESS_FINE_LOCATION"
        const val COARSE = "android.permission.ACCESS_COARSE_LOCATION"
        const val ACTIVITY = "android.permission.ACTIVITY_RECOGNITION"
        const val BACKGROUND = "android.permission.ACCESS_BACKGROUND_LOCATION"
        val FOREGROUND = listOf(FINE, COARSE, ACTIVITY)
    }
}

/**
 * `MapPacks.fetch()` once after sign-in, on whichever thread calls [afterSync] (the shell's sync thread, never the main thread).
 * A sync that worked for a signed-up device starts it; a fetch that succeeds ends it for this process; one that fails (no packs on
 * the server, no network) is tried again after a later sync, at most [maxFailures] times.
 */
class PackFetchOnce(private val maxFailures: Int = 3) {
    private var done = false
    private var failures = 0

    @Synchronized
    fun afterSync(syncOk: Boolean, signedUp: () -> Boolean, fetch: () -> Unit): Boolean {
        if (done || failures >= maxFailures || !syncOk || !runCatching(signedUp).getOrDefault(false)) return false
        try {
            fetch()
            done = true
        } catch (e: Exception) {
            failures++
        }
        return true
    }
}

/** [PackReader] over the uniffi `MapPacks` of md-ffi (the Rust side reads the stored pack files only; nothing here touches the network). */
class UniffiPackReader(private val packs: MapPacksInterface) : PackReader {
    override fun tile(key: String): ByteArray? = packs.tile(key)
    override fun search(prefix: String, limit: Int): String = packs.search(prefix, limit.coerceIn(1, 50).toUInt())
    override fun reverse(latE7: Int, lonE7: Int): String = packs.reverse(latE7, lonE7)
}
