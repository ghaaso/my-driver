package cc.mydriver.app.acts

import cc.mydriver.app.Json
import cc.mydriver.app.Role

/** The three notification channels: the driver's notices, the owner's urgent tier and the owner's daily digest. */
enum class Channel(val id: String) {
    DRIVER("md_driver"),
    OWNER_URGENT("md_owner_urgent"),
    OWNER_DAILY("md_owner_daily"),
}

/** One notification to show now. [keys] are remembered once it was shown, so the same item never notifies twice. */
data class LocalNotice(val channel: Channel, val title: String, val body: String, val keys: List<String>)

/** The core's views as K1 JSON text (`query(view)` with no parameters). */
fun interface ViewReader {
    fun query(view: String): String
}

interface SeenKeys {
    fun has(key: String): Boolean
    fun add(keys: List<String>)
}

fun interface NoticeSink {
    /** Shows the notification; false when the phone does not let the app show it (the keys are then not remembered). */
    fun post(notice: LocalNotice): Boolean
}

/**
 * Local notifications, generated on the phone from synced data (RWD-09: fixed templates, no other driver's name; WATCH-001,
 * WATCH-002: urgent pushes at once, grouped by kind as WATCH-003 says, and one daily digest). After each sync the planner reads the
 * views the pages use: the owner's `inbox`; the driver's `duty` notices, `pay` answer card, `me` goal and `rewards`. A view the core
 * does not answer yet (`not_built`) gives nothing. The language follows the phone (`ur` or English).
 */
class NoticePlanner(private val lang: String) {
    fun plan(role: Role, views: ViewReader, seen: SeenKeys, today: String): List<LocalNotice> =
        if (role == Role.OWNER) owner(views, seen, today) else driver(views, seen)

    // ---- the owner ------------------------------------------------------------------------------------------------------

    private fun owner(views: ViewReader, seen: SeenKeys, today: String): List<LocalNotice> {
        val inbox = obj(views, "inbox") ?: return emptyList()
        val out = ArrayList<LocalNotice>()
        // Urgent: every new open item, the ones of one kind in this round as one notification with their count.
        val fresh = open(inbox["urgent"]).filter { !seen.has("u:" + it.id) }
        for ((_, group) in fresh.groupBy { it.kind }) {
            val first = group.first()
            val title = text(first.title) ?: pick(Words.URGENT)
            val body = if (group.size > 1) "${group.size} × " + pick(Words.URGENT_MORE) else pick(Words.URGENT_BODY)
            out.add(LocalNotice(Channel.OWNER_URGENT, title, body, group.map { "u:" + it.id }))
        }
        // Daily: one digest a day while something waits (WF-34).
        val daily = open(inbox["daily"])
        val digest = "digest:$today"
        if (daily.isNotEmpty() && !seen.has(digest)) {
            val title = pick(Words.DAILY_TITLE)
            val body = if (daily.size == 1) text(daily.first().title) ?: pick(Words.DAILY_BODY) else "${daily.size} × " + pick(Words.DAILY_BODY)
            out.add(LocalNotice(Channel.OWNER_DAILY, title, body, listOf(digest) + daily.map { "d:" + it.id }))
        }
        return out
    }

    // ---- the driver -----------------------------------------------------------------------------------------------------

    private fun driver(views: ViewReader, seen: SeenKeys): List<LocalNotice> {
        val out = ArrayList<LocalNotice>()
        fun add(key: String, title: String, body: String) {
            if (!seen.has(key)) out.add(LocalNotice(Channel.DRIVER, title, body, listOf(key)))
        }
        // Traffic alert, "your owner is finding you" (DR-22, DR-23).
        for (n in list(obj(views, "duty")?.get("notices"))) {
            val kind = n["kind"] as? String ?: continue
            val key = "n:$kind:${n["at"]}"
            when (kind) {
                "alert" -> add(key, text(n["title"]) ?: pick(Words.ALERT), text(n["body"]) ?: "")
                "finding" -> add(key, pick(Words.FINDING), pick(Words.FINDING_BODY))
            }
        }
        // The answer due on Pay: a deduction notice, a payment, a statement (DR-25..27).
        val answer = obj(views, "pay")?.get("answer") as? Map<*, *>
        val id = answer?.get("id") as? String
        if (answer != null && id != null) {
            when (answer["kind"]) {
                "notice" -> add("p:notice:$id", pick(Words.PAY_NOTICE), text(answer["title"]) ?: pick(Words.OPEN_APP))
                "payment" -> add("p:payment:$id", pick(Words.PAYMENT), pick(Words.ANSWER_PLEASE))
                "statement" -> add("p:statement:$id", pick(Words.STATEMENT), pick(Words.ANSWER_PLEASE))
            }
        }
        // A goal offered, a thank-you, a reward ready or paid (RWD-09).
        val goal = obj(views, "me")?.get("goal") as? Map<*, *>
        val goalId = goal?.get("id") as? String
        if (goal != null && goalId != null && goal["state"] == "offered") add("g:$goalId", pick(Words.GOAL), text(goal["title"]) ?: pick(Words.OPEN_APP))
        for (r in list(obj(views, "rewards")?.get("items"))) {
            val rid = r["id"] as? String ?: continue
            val state = r["state"] as? String ?: continue
            if (r["kind"] == "thanks") add("r:$rid:thanks", pick(Words.THANKS), pick(Words.OPEN_APP))
            else if (state == "payable" || state == "paid") add("r:$rid:$state", pick(if (state == "paid") Words.REWARD_PAID else Words.REWARD_READY), text(r["title"]) ?: pick(Words.OPEN_APP))
        }
        return out
    }

    // ---- reading --------------------------------------------------------------------------------------------------------

    private class Item(val id: String, val kind: String, val title: Any?)

    private fun open(list: Any?): List<Item> = list(list).mapNotNull { m ->
        val id = m["id"] as? String ?: return@mapNotNull null
        if (m["status"] != "open") null else Item(id, m["kind"] as? String ?: "", m["title"])
    }

    private fun list(v: Any?): List<Map<String, Any?>> = (v as? List<*>)?.mapNotNull { it as? Map<String, Any?> }.orEmpty()

    private fun obj(views: ViewReader, view: String): Map<String, Any?>? =
        runCatching { Json.parseObject(views.query(view)) }.getOrNull()?.takeIf { it["error"] == null }

    /** A page text: a plain string, or `{en, ur}`; the phone's language first. */
    private fun text(v: Any?): String? = when (v) {
        is String -> v.takeIf { it.isNotBlank() }
        is Map<*, *> -> ((v[lang] ?: v["en"]) as? String)?.takeIf { it.isNotBlank() }
        else -> null
    }?.take(120)

    private fun pick(w: Pair<String, String>): String = if (lang == "ur") w.second else w.first

    /** The fixed notification texts (English and an Urdu draft for a native speaker to review). */
    private object Words {
        val URGENT = "Needs you now" to "فوری توجہ درکار ہے"
        val URGENT_BODY = "Open My Driver" to "مائی ڈرائیور کھولیں"
        val URGENT_MORE = "urgent items" to "فوری باتیں"
        val DAILY_TITLE = "Needs your attention today" to "آج آپ کی توجہ چاہیے"
        val DAILY_BODY = "things to look at" to "باتیں دیکھنے کی ہیں"
        val ALERT = "Traffic alert" to "ٹریفک کی اطلاع"
        val FINDING = "Your owner is finding you" to "آپ کے مالک آپ کو ڈھونڈ رہے ہیں"
        val FINDING_BODY = "Open My Driver" to "مائی ڈرائیور کھولیں"
        val PAY_NOTICE = "New pay notice" to "تنخواہ کا نیا نوٹس"
        val PAYMENT = "A payment is waiting for your answer" to "ایک ادائیگی آپ کے جواب کی منتظر ہے"
        val STATEMENT = "Your pay statement is ready" to "آپ کا تنخواہ کا گوشوارہ تیار ہے"
        val ANSWER_PLEASE = "Open My Driver to answer" to "جواب کے لیے مائی ڈرائیور کھولیں"
        val GOAL = "Your owner offered you a goal" to "آپ کے مالک نے آپ کو ایک ہدف دیا ہے"
        val THANKS = "Your owner thanked you" to "آپ کے مالک نے آپ کا شکریہ ادا کیا"
        val REWARD_READY = "A reward is ready" to "انعام تیار ہے"
        val REWARD_PAID = "A reward was paid" to "انعام ادا کر دیا گیا"
        val OPEN_APP = "Open My Driver" to "مائی ڈرائیور کھولیں"
    }
}

/** After a sync: plans the notifications and shows each one; the ones that were shown are remembered. Returns how many were shown. */
object NoticeRun {
    fun afterSync(role: Role, syncAnswer: String, views: ViewReader, seen: SeenKeys, sink: NoticeSink, lang: String, today: String): Int {
        if (!syncAnswer.contains("\"ok\":true")) return 0
        var shown = 0
        for (notice in NoticePlanner(lang).plan(role, views, seen, today)) {
            if (sink.post(notice)) {
                seen.add(notice.keys)
                shown++
            }
        }
        return shown
    }
}
