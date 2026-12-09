package cc.mydriver.app.w3

import cc.mydriver.app.AppCore
import cc.mydriver.app.BridgeHost
import cc.mydriver.app.Json
import cc.mydriver.app.MDNativeBridge
import cc.mydriver.app.PackReader
import cc.mydriver.app.duty.DutyControl
import cc.mydriver.app.duty.DutyController
import cc.mydriver.app.duty.DutyCore
import cc.mydriver.app.duty.GnssFix
import cc.mydriver.app.duty.SyncWatcher
import java.io.File
import java.util.Base64
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.md_ffi.FfiPackReport
import uniffi.md_ffi.MapPacksInterface

/**
 * The three tests of the row md-x-int-w3-shell (ids int_w3_shell_001 to 003): the check is
 * `android\gradlew.bat --no-daemon testDebugUnitTest`. A test's id is the start of its name.
 */
class W3Test {
    private val moduleDir = File(System.getProperty("md.moduleDir") ?: error("md.moduleDir is not set (run through Gradle)"))

    private class RecordingCore : AppCore {
        val commands = ArrayList<String>()
        override fun query(viewId: String, paramsJson: String) = "{}"
        override fun handle(commandJson: String): String {
            commands.add(commandJson)
            return """{"ok":true,"effects":[]}"""
        }

        override fun sync() = """{"ok":true,"uploaded":0,"pulled":0,"notices":0}"""
    }

    private class Control : DutyControl {
        override fun appVisible() = true
        override fun dutyStarted() = true
        override fun dutyEnded() = Unit
    }

    private fun fix(mock: Boolean = false) = GnssFix(1_700_000_000_000L, 311_000_000, 742_000_000, 8, mock, 0, 5_000)

    // ---- 001: the four duty commands reach the core with a fix; traffic_fix follows each fix on duty ------------------------------

    @Test
    fun int_w3_shell_001_duty_commands_reach_the_core_with_a_fix_and_traffic_fix_follows_the_fixes() {
        val core = RecordingCore()
        val duty = DutyCore(core, DutyController(Control()), { fix() }, SyncWatcher({ _, _ -> null }, {}, {}, {}))
        val names = listOf("duty_start", "duty_end", "emergency", "parking_photo")
        for (n in names) duty.handle("""{"cmd":"$n"}""")
        assertEquals(names.size, core.commands.size)
        for ((i, n) in names.withIndex()) {
            val sent = Json.parseObject(core.commands[i])
            assertEquals(n, sent["cmd"])
            val attached = sent["fix"] as Map<*, *>
            // The contract of md-driver's attached_fix: {lat, lng, accuracy, mock}.
            assertEquals(31.1, attached["lat"] as Double, 1e-9)
            assertEquals(74.2, attached["lng"] as Double, 1e-9)
            assertEquals(8L, attached["accuracy"])
            assertEquals(false, attached["mock"])
        }

        // traffic_fix: the record form of the fix (the same JSON as parked_fix), one send in flight at a time, no mock fix.
        val traffic = RecordingCore()
        val sender = TrafficFixSender { traffic.handle(it) }
        val queued = ArrayList<Runnable>()
        assertTrue(sender.offer(fix()) { queued.add(it) })
        assertFalse("a second fix while one is on its way is skipped", sender.offer(fix()) { queued.add(it) })
        assertEquals(1, queued.size)
        queued.removeAt(0).run()
        val sent = Json.parseObject(traffic.commands.single())
        assertEquals("traffic_fix", sent["cmd"])
        val f = sent["fix"] as Map<*, *>
        assertEquals(311_000_000L, f["lat_e7"])
        assertEquals(742_000_000L, f["lon_e7"])
        assertEquals(8L, f["accuracy_m"])
        assertEquals(1_700_000_000_000L, f["at_unix_ms"])
        assertFalse("a mock fix says nothing about traffic", sender.offer(fix(mock = true)) { queued.add(it) })
        assertTrue("the next one goes once the first has finished", sender.offer(fix()) { queued.add(it) })
        // A core that has no such command (not_built) or throws never breaks the sender or blocks the next fix.
        val failing = TrafficFixSender { throw IllegalStateException("boom") }
        val run = ArrayList<Runnable>()
        assertTrue(failing.offer(fix()) { run.add(it) })
        run.removeAt(0).run()
        assertTrue(failing.offer(fix()) { run.add(it) })
    }

    // ---- 002: the bridge reads the packs; the packs are fetched once after sign-in ------------------------------------------------

    private class Packs : PackReader {
        var tileKey: String? = null
        var searched: Pair<String, Int>? = null
        var reversed: Pair<Int, Int>? = null
        override fun tile(key: String): ByteArray? {
            tileKey = key
            return if (key == "1_2_3") byteArrayOf(77, 68, 82, 80, 0, -1) else null
        }

        override fun search(prefix: String, limit: Int): String {
            searched = prefix to limit
            return """[{"kind":"place","name_en":"Gulberg"}]"""
        }

        override fun reverse(latE7: Int, lonE7: Int): String {
            reversed = latE7 to lonE7
            return """{"road":null,"place":null}"""
        }
    }

    private class Host : BridgeHost {
        override fun afterHandle(commandJson: String, answerJson: String) = Unit
        override fun act(actJson: String, done: (String) -> Unit) = Unit
        override fun share(name: String, mime: String, base64: String) = "{}"
        override fun pendingInvite() = ""
        override fun deliver(id: String, resultJson: String) = Unit
    }

    @Test
    fun int_w3_shell_002_the_bridge_reads_the_packs_and_the_packs_are_fetched_once_after_sign_in() {
        val packs = Packs()
        val bridge = MDNativeBridge(RecordingCore(), Host()) { packs }
        assertEquals(Base64.getEncoder().encodeToString(byteArrayOf(77, 68, 82, 80, 0, -1)), bridge.packTile("1_2_3"))
        assertEquals("1_2_3", packs.tileKey)
        assertEquals("a tile the phone does not hold is an empty answer", "", bridge.packTile("1_9_9"))
        assertEquals("""[{"kind":"place","name_en":"Gulberg"}]""", bridge.packSearch("Gul", 8))
        assertEquals("Gul" to 8, packs.searched)
        assertEquals("""{"road":null,"place":null}""", bridge.packReverse(311_000_000, 742_000_000))
        assertEquals(311_000_000 to 742_000_000, packs.reversed)
        // No reader (no role yet, or the library did not load) or a reader that throws: an empty answer, never an exception into the page.
        val none = MDNativeBridge(RecordingCore(), Host()) { null }
        assertEquals("", none.packTile("1_2_3") + none.packSearch("x", 1) + none.packReverse(1, 2))
        val broken = MDNativeBridge(RecordingCore(), Host()) { throw IllegalStateException("no library") }
        assertEquals("", broken.packTile("1_2_3") + broken.packSearch("x", 1) + broken.packReverse(1, 2))

        // The real reader over md-ffi's MapPacks: bytes, search limit as an unsigned count, reverse by e7 degrees.
        val seen = ArrayList<String>()
        val reader = UniffiPackReader(object : MapPacksInterface {
            override fun fetch() = FfiPackReport("v", 0u, 0u, 0u, true)
            override fun reverse(latE7: Int, lonE7: Int): String = "R$latE7,$lonE7".also { seen.add(it) }
            override fun search(prefix: String, limit: UInt): String = "S$prefix$limit".also { seen.add(it) }
            override fun tile(key: String): ByteArray? = if (key == "k") byteArrayOf(1, 2) else null
            override fun version(): String? = null
        })
        assertArrayEquals(byteArrayOf(1, 2), reader.tile("k"))
        assertNull(reader.tile("other"))
        assertEquals("Sab8", reader.search("ab", 8))
        assertEquals("Sab50", reader.search("ab", 500))
        assertEquals("R5,6", reader.reverse(5, 6))

        // MapPacks.fetch runs once, after a sync that worked for a signed-up device; a failure is tried again later, three times at most.
        var fetches = 0
        val once = PackFetchOnce()
        assertFalse("a sync that failed starts nothing", once.afterSync(false, { true }) { fetches++ })
        assertFalse("not signed up starts nothing", once.afterSync(true, { false }) { fetches++ })
        assertEquals(0, fetches)
        assertTrue(once.afterSync(true, { true }) { fetches++ })
        assertEquals(1, fetches)
        assertFalse("the second sync does not fetch again", once.afterSync(true, { true }) { fetches++ })
        assertEquals(1, fetches)
        var tries = 0
        val flaky = PackFetchOnce()
        repeat(5) { flaky.afterSync(true, { true }) { tries++; error("no packs on the server") } }
        assertEquals("a failing fetch is tried three times, then left", 3, tries)
    }

    // ---- 003: ACCESS_BACKGROUND_LOCATION is asked after the foreground permissions, as a request of its own ----------------------------

    @Test
    fun int_w3_shell_003_background_location_is_asked_only_after_the_foreground_permissions_and_is_declared() {
        val granted = HashSet<String>()
        val ask = LocationAsk(34) { it in granted }
        // First request: all the foreground permissions, never the background one.
        val first = ask.next()
        assertEquals(LocationAsk.FOREGROUND, first)
        assertFalse(LocationAsk.BACKGROUND in first)
        assertFalse(ask.backgroundDue())
        // Only some granted: the rest of the foreground ones are still first.
        granted.add(LocationAsk.FINE)
        assertEquals(listOf(LocationAsk.COARSE, LocationAsk.ACTIVITY), ask.next())
        // Foreground granted: now, and only now, the background permission, alone.
        granted.addAll(listOf(LocationAsk.COARSE, LocationAsk.ACTIVITY))
        assertEquals(listOf(LocationAsk.BACKGROUND), ask.next())
        // The user said no to activity recognition but yes to location: the background step is still due (and the foreground one is not re-asked by it).
        granted.remove(LocationAsk.ACTIVITY)
        assertTrue(ask.backgroundDue())
        // Everything granted: nothing to ask.
        granted.addAll(listOf(LocationAsk.ACTIVITY, LocationAsk.BACKGROUND))
        assertTrue(ask.next().isEmpty())
        // No location at all: no background request. Before Android 10 there is none.
        assertFalse(LocationAsk(34) { it == LocationAsk.ACTIVITY }.backgroundDue())
        assertFalse(LocationAsk(28) { it != LocationAsk.BACKGROUND }.backgroundDue())

        // The manifest declares it and the act asks through LocationAsk (a tripwire on the source, not a proof of the system dialog).
        val manifest = File(moduleDir, "src/main/AndroidManifest.xml").readText()
        assertTrue(manifest.contains("""<uses-permission android:name="android.permission.ACCESS_BACKGROUND_LOCATION" />"""))
        val acts = File(moduleDir, "src/main/java/cc/mydriver/app/acts/DeviceActs.kt").readText()
        assertTrue(acts.contains("LocationAsk(") && acts.contains("arrayOf(Manifest.permission.ACCESS_BACKGROUND_LOCATION)"))
    }
}
