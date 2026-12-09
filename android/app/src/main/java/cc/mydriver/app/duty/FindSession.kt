package cc.mydriver.app.duty

/** What the server told this phone about the employer's find session (an outbox notice of tier `find`). */
sealed interface FindSignal {
    /** [session] is the 32 hex digits of the session id, or null when the notice did not carry one. */
    data class Open(val session: String?) : FindSignal
    object Closed : FindSignal
}

/** Reads an outbox notice (tier and body) as a find signal; null for any other notice. In the app this is md-ffi's `locationFindNotice`. */
fun interface FindNoticeParser {
    fun parse(tier: String, body: String): FindSignal?
}

object FindSignals {
    /**
     * The find signal in an answer of the core (`sync`, or the `duty` view): its `notices` list holds outbox notices
     * (`{"tier":"find","body":"open <hex>"}`) or the duty view's own `{"kind":"finding"}` entry. Null when the answer has no
     * `notices` list at all (it says nothing about a find); a list with no find entry means the session is closed.
     */
    fun fromAnswer(answerJson: String, parser: FindNoticeParser): FindSignal? {
        val root = runCatching { cc.mydriver.app.Json.parse(answerJson) }.getOrNull() as? Map<*, *> ?: return null
        val list = (root["notices"] ?: (root["view"] as? Map<*, *>)?.get("notices")) as? List<*> ?: return null
        for (n in list) {
            val item = n as? Map<*, *> ?: continue
            val signal = when {
                item["tier"] is String && item["body"] is String -> parser.parse(item["tier"] as String, item["body"] as String)
                item["kind"] == "finding" -> FindSignal.Open(item["session"] as? String)
                else -> null
            }
            if (signal is FindSignal.Open) return signal
        }
        return FindSignal.Closed
    }
}

/**
 * The employer's find session on this phone (FIND-002, FIND-003): the driver's phone is told for the whole session, samples every
 * five seconds, and keeps its fixes as one find record when the employer closes it or fifteen minutes have passed. The session's
 * own fixes are kept only while the driver is off duty; on duty the duty trail already holds them. Nothing here starts a session:
 * only a signal from the server does (the driver's own app cannot).
 */
class FindSession(private val maxMs: Long = MAX_MS) {
    var open: Boolean = false
        private set
    var session: String? = null
        private set
    private var sinceMs: Long = 0
    private val fixes = ArrayList<GnssFix>()

    /** Returns the effects of the signal: the driver is told on open; on close the record goes out. */
    fun onSignal(signal: FindSignal, elapsedMs: Long): List<DutyEffect> = when (signal) {
        is FindSignal.Open -> if (open) emptyList() else {
            open = true
            session = signal.session
            sinceMs = elapsedMs
            fixes.clear()
            listOf(DutyEffect.ShowFind)
        }
        FindSignal.Closed -> close()
    }

    fun onFix(fix: GnssFix, onDuty: Boolean) {
        if (open && !onDuty && fixes.size < MAX_FIXES) fixes.add(fix)
    }

    /** The session ends by itself after fifteen minutes. */
    fun tick(elapsedMs: Long): List<DutyEffect> = if (open && elapsedMs - sinceMs >= maxMs) close() else emptyList()

    private fun close(): List<DutyEffect> {
        if (!open) return emptyList()
        open = false
        val effects = ArrayList<DutyEffect>()
        effects.add(DutyEffect.HideFind)
        val id = session
        if (id != null && fixes.isNotEmpty()) effects.add(DutyEffect.WriteFind(id, fixes.toList()))
        session = null
        fixes.clear()
        return effects
    }

    companion object {
        const val MAX_MS = 15 * 60_000L

        /** md-core's `MAX_FIND_FIXES`. */
        const val MAX_FIXES = 400
    }
}
