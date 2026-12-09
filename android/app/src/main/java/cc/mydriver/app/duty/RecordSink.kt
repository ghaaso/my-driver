package cc.mydriver.app.duty

import cc.mydriver.app.Json

/** Where the evidence the duty layer collects goes: into the driver's signed chain, through the core. */
interface RecordSink {
    /** The fixes of one closed find session as one record (FIND-003); [session] is 32 hex digits. */
    fun findRecord(session: String, fixes: List<GnssFix>): Boolean

    /** The parked fix of a stop (FIND-006). */
    fun parkedFix(fix: GnssFix): Boolean

    /** A soft root, hook or emulator signal (INT-15): [kind] 0 root, 1 hook, 2 emulator; [layer] 0 Java, 1 native. */
    fun integritySignal(kind: Int, layer: Int, atMs: Long): Boolean
}

/**
 * The sink over the driver core's `handle` (K-D2 commands). The command names are the contract with the driver core:
 * `find_record`, `parked_fix` and `integrity_signal`. Until md-ffi's DriverApp answers them (md-x-int-drv-ffi's wiring, see the
 * handback) the core says `not_built`, the sink says false and [RetryingSink] keeps the record for the next sync.
 */
class CommandRecordSink(private val handle: (String) -> String) : RecordSink {
    override fun findRecord(session: String, fixes: List<GnssFix>): Boolean =
        send(mapOf("cmd" to "find_record", "session" to session, "fixes" to fixes.map { it.toRecordJson() }))

    override fun parkedFix(fix: GnssFix): Boolean = send(mapOf("cmd" to "parked_fix", "fix" to fix.toRecordJson()))

    override fun integritySignal(kind: Int, layer: Int, atMs: Long): Boolean =
        send(mapOf("cmd" to "integrity_signal", "kind" to kind.toLong(), "layer" to layer.toLong(), "at_unix_ms" to atMs))

    private fun send(command: Map<String, Any?>): Boolean = try {
        handle(Json.write(command)).contains("\"ok\":true")
    } catch (e: Exception) {
        false
    }
}

/**
 * Keeps a write the core did not take and offers it again at [flush] (after each sync), oldest first. At most [capacity] writes are
 * held; the oldest is dropped beyond that and counted in [dropped], so nothing is lost without a trace.
 */
class RetryingSink(private val inner: RecordSink, private val capacity: Int = 50) : RecordSink {
    private val pending = ArrayDeque<(RecordSink) -> Boolean>()

    @Volatile
    var dropped: Int = 0
        private set

    override fun findRecord(session: String, fixes: List<GnssFix>): Boolean = attempt { it.findRecord(session, fixes) }
    override fun parkedFix(fix: GnssFix): Boolean = attempt { it.parkedFix(fix) }
    override fun integritySignal(kind: Int, layer: Int, atMs: Long): Boolean = attempt { it.integritySignal(kind, layer, atMs) }

    @Synchronized
    fun pendingCount(): Int = pending.size

    @Synchronized
    fun flush() {
        val again = ArrayDeque<(RecordSink) -> Boolean>()
        for (write in pending) if (!write(inner)) again.addLast(write)
        pending.clear()
        pending.addAll(again)
    }

    @Synchronized
    private fun attempt(write: (RecordSink) -> Boolean): Boolean {
        if (write(inner)) return true
        if (pending.size >= capacity) {
            pending.removeFirst()
            dropped++
        }
        pending.addLast(write)
        return false
    }
}
