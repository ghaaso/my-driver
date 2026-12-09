package cc.mydriver.app.acts

import cc.mydriver.app.Act
import cc.mydriver.app.AppCore
import cc.mydriver.app.Json
import cc.mydriver.app.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The four tests of the row md-x-int-shell-acts (ids int_shell_acts_001 to 004); the check is `testDebugUnitTest assembleDebug`. */
class ActsTest {
    /** Records which handler an act reached, and with what. */
    private class Recorder : ActHandlers {
        val calls = ArrayList<String>()
        override fun scanQr(done: (String) -> Unit) { calls.add("scan_qr"); done("scan") }
        override fun photo(kind: String, guide: String, front: Boolean, done: (String) -> Unit) { calls.add("photo:$kind:$guide:$front"); done("photo") }
        override fun faceFrames(moves: List<String>, done: (String) -> Unit) { calls.add("face_frames:" + moves.joinToString(",")); done("face") }
        override fun askPermission(which: String, done: (String) -> Unit) { calls.add("ask_permission:$which"); done("perm") }
        override fun openMaps(lat: Double, lng: Double, label: String, done: (String) -> Unit) { calls.add("open_maps:$lat,$lng,$label"); done("maps") }
        override fun callOwner(number: String?, done: (String) -> Unit) { calls.add("call_owner:$number"); done("call") }
        override fun whatsappOwner(number: String?, done: (String) -> Unit) { calls.add("whatsapp_owner:$number"); done("wa") }
        override fun shareFile(path: String, done: (String) -> Unit) { calls.add("share_file:$path"); done("share") }
        override fun openVendorBattery(done: (String) -> Unit) { calls.add("open_vendor_battery"); done("battery") }
    }

    private fun run(role: Role?, act: String, handlers: ActHandlers = Recorder()): String {
        var result = ""
        ActRouter(handlers, { role }).route(act, { result = it })
        return result
    }

    /** 001: each K-D3 act name reaches its own handler with its arguments; an unknown act answers an error. */
    @Test
    fun int_shell_acts_001_each_act_name_routes_to_its_handler_and_an_unknown_act_answers_an_error() {
        val rec = Recorder()
        val cases = listOf(
            """{"act":"scan_qr"}""" to ("scan" to "scan_qr"),
            """{"act":"photo","kind":"nic_front","guide":"Fit the card"}""" to ("photo" to "photo:nic_front:Fit the card:false"),
            """{"act":"photo","kind":"selfie","guide":"Look here"}""" to ("photo" to "photo:selfie:Look here:true"),
            """{"act":"face_frames","moves":["left","blink","nonsense","up"]}""" to ("face" to "face_frames:left,blink,up"),
            """{"act":"face_frames"}""" to ("face" to "face_frames:left,right,up"),
            """{"act":"ask_permission","which":"location"}""" to ("perm" to "ask_permission:location"),
            """{"act":"open_maps","lat":31.5,"lng":74.3,"label":"School"}""" to ("maps" to "open_maps:31.5,74.3,School"),
            """{"act":"call_owner"}""" to ("call" to "call_owner:null"),
            """{"act":"call_owner","number":"+923001234567"}""" to ("call" to "call_owner:+923001234567"),
            """{"act":"whatsapp_owner","number":"923001234567"}""" to ("wa" to "whatsapp_owner:923001234567"),
            """{"act":"share_file","path":"exports/pay.pdf"}""" to ("share" to "share_file:exports/pay.pdf"),
            """{"act":"open_vendor_battery"}""" to ("battery" to "open_vendor_battery"),
        )
        for ((json, expected) in cases) {
            assertEquals(json, expected.first, run(Role.DRIVER, json, rec))
            assertEquals(json, expected.second, rec.calls.last())
        }
        assertEquals(cases.size, rec.calls.size)

        // Unknown names and bad arguments are errors, and reach no handler.
        val before = rec.calls.size
        for (bad in listOf("""{"act":"format_phone"}""", """{"act":"ask_permission","which":"camera"}""", """{"act":"open_maps","lat":95,"lng":1}""", "nonsense", "{}")) {
            val answer = Json.parseObject(run(Role.DRIVER, bad, rec))
            assertEquals(bad, false, answer["ok"])
            assertEquals(bad, "unknown_act", answer["error"])
        }
        assertEquals(before, rec.calls.size)

        // The owner's phone has only the scan and the share; a screen act waits for the one before it.
        assertEquals("not_for_this_role", Json.parseObject(run(Role.OWNER, """{"act":"photo","kind":"x"}"""))["error"])
        assertEquals("scan", run(Role.OWNER, """{"act":"scan_qr"}"""))
        val held = object : ActHandlers by Recorder() {
            var release: ((String) -> Unit)? = null
            override fun scanQr(done: (String) -> Unit) { release = done }
        }
        val router = ActRouter(held, { Role.DRIVER })
        val results = ArrayList<String>()
        router.route("""{"act":"scan_qr"}""", { results.add(it) })
        router.route("""{"act":"photo","kind":"x"}""", { results.add(it) })
        assertEquals("busy", Json.parseObject(results.single())["error"])
        held.release!!("scanned")
        router.route("""{"act":"photo","kind":"x"}""", { results.add(it) })
        assertEquals(listOf("busy", "scanned", "photo"), results.map { if (it.startsWith("{")) Json.parseObject(it)["error"] else it })
    }

    private class FakeCore : AppCore {
        val handled = ArrayList<String>()
        override fun query(viewId: String, paramsJson: String) = "{}"
        override fun handle(commandJson: String): String { handled.add(commandJson); return """{"ok":true,"effects":[]}""" }
        override fun sync() = "{}"
    }

    /** 002: the App Link https://mydriver.cc/join/<code> yields the code the join page is opened with, and the core gets the payload. */
    @Test
    fun int_shell_acts_002_the_join_link_yields_the_code_for_the_join_page() {
        val link = JoinLink("mdinv1.5f3a9c215f3a9c215f3a9c215f3a9c21.47192058")
        assertEquals("47192058", link.digits())
        assertEquals("?code=47192058", link.query())
        assertEquals("", JoinLink(null).query())
        assertEquals("", JoinLink("mdinv1.abc.ABCD2345").query()) // not digits: nothing to fill

        // The page's join command carries only the digits; the core is given the whole payload, once, then the link is forgotten.
        val core = FakeCore()
        val wrapped = JoinLinkCore(core, link)
        assertTrue(wrapped.handle("""{"cmd":"join","code":"47192058"}""").contains("\"ok\":true"))
        val sent = Json.parseObject(core.handled.single())
        assertEquals("join", sent["cmd"])
        assertEquals("mdinv1.5f3a9c215f3a9c215f3a9c215f3a9c21.47192058", sent["invite"])
        assertNull(link.payload)

        // A code typed by hand that is not the link's, and every other command, pass unchanged (no invite is added).
        val other = JoinLink("mdinv1.5f3a9c215f3a9c215f3a9c215f3a9c21.47192058")
        val core2 = FakeCore()
        val w2 = JoinLinkCore(core2, other)
        w2.handle("""{"cmd":"join","code":"11112222"}""")
        w2.handle("""{"cmd":"duty_start"}""")
        assertEquals(listOf("""{"cmd":"join","code":"11112222"}""", """{"cmd":"duty_start"}"""), core2.handled)
    }

    /** 003: tel:, https://wa.me/, geo: and maps links turn into the matching intent; nothing else does. */
    @Test
    fun int_shell_acts_003_link_handling_sends_tel_wa_geo_and_maps_links_to_the_matching_intent() {
        assertEquals(LinkTarget(Links.ACTION_DIAL, "tel:+923001234567"), Links.classify("tel:+92 300 1234567"))
        assertEquals(LinkTarget(Links.ACTION_DIAL, "tel:03001234567"), Links.classify("tel:0300-1234567"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "https://wa.me/923001234567"), Links.classify("https://wa.me/923001234567"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "https://wa.me/923001234567?text=Hello"), Links.classify("https://wa.me/923001234567?text=Hello"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "geo:31.5,74.3?q=31.5,74.3(School)"), Links.classify("geo:31.5,74.3?q=31.5,74.3(School)"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "https://www.google.com/maps/dir/?api=1&destination=31.5,74.3"), Links.classify("https://www.google.com/maps/dir/?api=1&destination=31.5,74.3"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "https://maps.app.goo.gl/abc123"), Links.classify("https://maps.app.goo.gl/abc123"))
        assertEquals(LinkTarget(Links.ACTION_VIEW, "https://maps.google.com/?q=31.5,74.3"), Links.classify("https://maps.google.com/?q=31.5,74.3"))

        for (refused in listOf(
            "tel:*21*123#", "tel:12", "tel:+92300;rm", "geo:95,10", "geo:abc", "http://wa.me/923001234567", "https://wa.me/abc",
            "https://wa.me.evil.example/923001234567", "https://evil.example/maps", "https://www.google.com/search?q=maps",
            "https://user@maps.google.com/", "javascript:alert(1)", "file:///etc/passwd", "intent://x#Intent;end", "https://appassets.androidplatform.net/assets/x.html",
        )) assertNull(refused, Links.classify(refused))
    }

    private class Seen : SeenKeys {
        val keys = LinkedHashSet<String>()
        override fun has(key: String) = key in keys
        override fun add(keys: List<String>) { this.keys.addAll(keys) }
    }

    private class Sink(var allowed: Boolean = true) : NoticeSink {
        val posted = ArrayList<LocalNotice>()
        override fun post(notice: LocalNotice): Boolean { if (allowed) posted.add(notice); return allowed }
    }

    private fun views(vararg answers: Pair<String, String>) = ViewReader { view -> answers.toMap()[view] ?: """{"error":"not_built"}""" }

    /** 004: a driver notice and an owner urgent notice each produce a local notification after a sync; the same item never twice. */
    @Test
    fun int_shell_acts_004_a_driver_notice_and_an_owner_urgent_notice_each_notify_after_a_sync() {
        val ok = """{"ok":true,"uploaded":0,"pulled":1,"notices":0}"""

        // The driver: a traffic alert on duty and a deduction notice waiting on Pay.
        val driverViews = views(
            "duty" to """{"notices":[{"kind":"alert","at":3,"title":{"en":"Closure near School","ur":"x"},"body":{"en":"Your 17:00 pickup may be late","ur":"y"}}]}""",
            "pay" to """{"answer":{"kind":"notice","id":"nt-1","amount":800,"title":{"en":"Late start","ur":"z"}}}""",
        )
        val seen = Seen()
        val sink = Sink()
        assertEquals(2, NoticeRun.afterSync(Role.DRIVER, ok, driverViews, seen, sink, "en", "2026-12-09"))
        assertEquals(listOf(Channel.DRIVER, Channel.DRIVER), sink.posted.map { it.channel })
        assertEquals(listOf("Closure near School", "New pay notice"), sink.posted.map { it.title })
        assertEquals("Your 17:00 pickup may be late", sink.posted[0].body)
        assertEquals(0, NoticeRun.afterSync(Role.DRIVER, ok, driverViews, seen, sink, "en", "2026-12-09")) // already told

        // The owner: an urgent emergency and two urgent flags of one kind (one notification with the count), plus a daily item.
        val inbox = """{"urgent":[
            {"id":"em-1","kind":"emergency","title":{"en":"Emergency: Breakdown","ur":"a"},"status":"open","tier":"urgent"},
            {"id":"f-1","kind":"speeding","title":{"en":"Speeding","ur":"b"},"status":"open","tier":"urgent"},
            {"id":"f-2","kind":"speeding","title":{"en":"Speeding","ur":"b"},"status":"open","tier":"urgent"},
            {"id":"f-0","kind":"speeding","title":{"en":"Speeding","ur":"b"},"status":"closed","tier":"urgent"}],
          "daily":[{"id":"dc-1","kind":"profile","title":{"en":"Check the driver's profile","ur":"c"},"status":"open","tier":"daily"}],
          "record":[]}"""
        val ownerSeen = Seen()
        val ownerSink = Sink()
        val ownerViews = views("inbox" to inbox)
        assertEquals(3, NoticeRun.afterSync(Role.OWNER, ok, ownerViews, ownerSeen, ownerSink, "en", "2026-12-09"))
        val urgent = ownerSink.posted.filter { it.channel == Channel.OWNER_URGENT }
        assertEquals(2, urgent.size)
        assertEquals("Emergency: Breakdown", urgent[0].title)
        assertEquals("2 × urgent items", urgent[1].body)
        assertEquals(1, ownerSink.posted.count { it.channel == Channel.OWNER_DAILY })
        assertEquals("Check the driver's profile", ownerSink.posted.last().body)
        // Nothing new: no repeat, and the daily digest comes once a day only.
        assertEquals(0, NoticeRun.afterSync(Role.OWNER, ok, ownerViews, ownerSeen, ownerSink, "en", "2026-12-09"))
        assertEquals(1, NoticeRun.afterSync(Role.OWNER, ok, ownerViews, ownerSeen, ownerSink, "en", "2026-12-10"))

        // A phone that does not let the app notify remembers nothing, so the notice comes when it may; a failed sync notifies nothing.
        val blocked = Sink(allowed = false)
        val s3 = Seen()
        assertEquals(0, NoticeRun.afterSync(Role.DRIVER, ok, driverViews, s3, blocked, "en", "2026-12-09"))
        assertTrue(s3.keys.isEmpty())
        assertEquals(0, NoticeRun.afterSync(Role.DRIVER, """{"ok":false,"error":"offline"}""", driverViews, Seen(), Sink(), "en", "2026-12-09"))
        // A core that does not answer a view yet (not_built) gives nothing and does not fail.
        assertEquals(0, NoticeRun.afterSync(Role.DRIVER, ok, views(), Seen(), Sink(), "en", "2026-12-09"))
        // Urdu follows the phone.
        val ur = Sink()
        NoticeRun.afterSync(Role.DRIVER, ok, driverViews, Seen(), ur, "ur", "2026-12-09")
        assertEquals("x", ur.posted[0].title)
        assertFalse(ur.posted[1].title == "New pay notice")
    }
}
