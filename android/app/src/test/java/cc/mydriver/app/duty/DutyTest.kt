package cc.mydriver.app.duty

import cc.mydriver.app.AppCore
import cc.mydriver.app.Json
import cc.mydriver.app.KeyValue
import java.io.File
import java.util.Base64
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.md_ffi.NetTransportFfi
import uniffi.md_ffi.NetTransportFfiException
import uniffi.md_ffi.SecureKeyStoreFfi
import uniffi.md_ffi.SecureKeyStoreFfiException

/**
 * The four tests of the row md-x-int-shell-duty (ids int_shell_duty_001 to 004): the check is
 * `android\gradlew.bat testDebugUnitTest assembleDebug`. A test's id is the start of its name. The decisions run on a plain JVM;
 * what needs a phone (the service, the provider, the Keystore) is only checked to be declared.
 */
class DutyTest {
    private val moduleDir = File(System.getProperty("md.moduleDir") ?: error("md.moduleDir is not set (run through Gradle)"))

    private fun fix(elapsedMs: Long, accuracyM: Int = 10, latE7: Int = 311_000_000, lonE7: Int = 742_000_000, mock: Boolean = false) =
        GnssFix(1_700_000_000_000L + elapsedMs, latE7, lonE7, accuracyM, mock, 2, elapsedMs)

    // ---- 001: the service starts on the Start-duty tap with its persistent notification, and stops on duty end -------------------

    private class FakeControl(var visible: Boolean = true, var refuse: Boolean = false) : DutyControl {
        var started = 0
        var ended = 0
        override fun appVisible() = visible
        override fun dutyStarted(): Boolean {
            started++
            return !refuse
        }

        override fun dutyEnded() {
            ended++
        }
    }

    private class RecordingCore(val answer: String = """{"ok":true,"effects":[]}""") : AppCore {
        val commands = ArrayList<String>()
        override fun query(viewId: String, paramsJson: String) = """{"notices":[]}"""
        override fun handle(commandJson: String): String {
            commands.add(commandJson)
            return answer
        }

        override fun sync() = """{"ok":true,"uploaded":0,"pulled":0,"notices":0}"""
    }

    @Test
    fun int_shell_duty_001_the_service_starts_on_the_start_duty_tap_and_stops_on_duty_end() {
        val control = FakeControl()
        val core = RecordingCore()
        val watcher = SyncWatcher({ _, _ -> null }, {}, {}, {})
        val duty = DutyCore(core, DutyController(control), { fix(1_000) }, watcher)

        // The tap: the page's command reaches the core with the phone's fix attached, and the service starts.
        val answer = duty.handle("""{"cmd":"duty_start"}""")
        assertEquals("the core's answer is the page's answer, unchanged", """{"ok":true,"effects":[]}""", answer)
        assertEquals(1, control.started)
        val sent = Json.parseObject(core.commands.single())
        val attached = sent["fix"] as Map<*, *>
        assertEquals(31.1, attached["lat"] as Double, 1e-9)
        assertEquals(74.2, attached["lng"] as Double, 1e-9)
        assertEquals(10L, attached["accuracy"])
        assertEquals(false, attached["mock"])

        // A fix the page sent stays; a command with no use for a fix gets none.
        duty.handle("""{"cmd":"emergency","fix":{"lat":1.5,"lng":2.5}}""")
        assertEquals(1.5, ((Json.parseObject(core.commands[1])["fix"]) as Map<*, *>)["lat"] as Double, 1e-9)
        duty.handle("""{"cmd":"trip_answer","answer":"yes"}""")
        assertFalse(Json.parseObject(core.commands[2]).containsKey("fix"))

        // Duty end stops it.
        duty.handle("""{"cmd":"duty_end"}""")
        assertEquals(1, control.ended)

        // A refused tap does not start it; nor does a tap while the app is not on screen (MOV-005).
        val refused = FakeControl()
        DutyCore(RecordingCore("""{"ok":false,"error":"refused","effects":[]}"""), DutyController(refused), { null }, watcher).handle("""{"cmd":"duty_start"}""")
        assertEquals(0, refused.started)
        val hidden = FakeControl(visible = false)
        DutyCore(RecordingCore(), DutyController(hidden), { null }, watcher).handle("""{"cmd":"duty_start"}""")
        assertEquals(0, hidden.started)

        // The notification is persistent and says what is recorded (MOV-004, PRV-008).
        val notice = DutyNotice.of(onDuty = true, findOpen = false)
        assertTrue(notice.ongoing)
        assertTrue(notice.text.contains("location is being recorded"))
        assertTrue(DutyNotice.of(false, true).title.contains("finding you"))

        // The service is declared as a location-type foreground service, with the permissions that needs.
        val manifest = File(moduleDir, "src/main/AndroidManifest.xml").readText()
        assertTrue(Regex("""<service[^>]*android:name="\.duty\.DutyService"[^>]*android:foregroundServiceType="location"""").containsMatchIn(manifest.replace("\n", " ")))
        assertTrue(manifest.contains("android.permission.FOREGROUND_SERVICE_LOCATION"))
        assertTrue(manifest.contains("android.permission.ACCESS_BACKGROUND_LOCATION"))
        assertTrue(File(moduleDir, "build.gradle.kts").readText().contains("com.google.android.gms:play-services-location"))
    }

    // ---- 002: a find session runs 5 s per fix for 15 minutes, only while off duty, and tells the driver ---------------------------

    @Test
    fun int_shell_duty_002_a_find_session_samples_every_5_s_for_15_minutes_off_duty_and_tells_the_driver() {
        assertNull("off duty with no find session nothing is asked for (MOV-002)", Cadence.of(false, Motion.MOVING, false))
        assertEquals(LocationRequestSpec(Priority.HIGH, 1_000), Cadence.of(true, Motion.MOVING, false))
        assertEquals(LocationRequestSpec(Priority.BALANCED, 300_000), Cadence.of(true, Motion.STOPPED, false))
        assertEquals(LocationRequestSpec(Priority.HIGH, 5_000), Cadence.of(false, Motion.MOVING, true))
        assertEquals(LocationRequestSpec(Priority.HIGH, 5_000), Cadence.of(true, Motion.STOPPED, true))

        val engine = DutyEngine()
        // Off duty, nothing open: a fix that arrives is dropped.
        assertTrue(engine.onFix(fix(0)).isEmpty())
        assertEquals(0, engine.trailSize())

        val session = "0123456789abcdef0123456789abcdef"
        val opened = engine.onFindSignal(FindSignal.Open(session), 100_000)
        assertTrue("the driver is told", DutyEffect.ShowFind in opened)
        assertTrue(DutyEffect.Request(LocationRequestSpec(Priority.HIGH, 5_000)) in opened)
        assertTrue("a second open keeps the first session", engine.onFindSignal(FindSignal.Open("ffffffffffffffffffffffffffffffff"), 110_000).none { it == DutyEffect.ShowFind })

        // One fix every 5 s for fourteen minutes and a bit: all kept.
        var t = 100_000L
        while (t < 100_000 + 14 * 60_000) {
            t += 5_000
            engine.onFix(fix(t))
            assertTrue(engine.tick(t).none { it is DutyEffect.WriteFind })
        }
        // At fifteen minutes it ends by itself: the driver's notice goes, one record goes out, nothing is asked for.
        val ended = engine.tick(100_000 + FindSession.MAX_MS)
        assertTrue(DutyEffect.HideFind in ended)
        val record = ended.filterIsInstance<DutyEffect.WriteFind>().single()
        assertEquals(session, record.session)
        assertEquals(168, record.fixes.size)
        assertTrue(DutyEffect.Request(null) in ended)
        assertTrue(DutyEffect.Stop in ended)
        assertTrue("no fix is kept after the session", engine.onFix(fix(t + 5_000)).isEmpty())

        // The employer closes it earlier: the same record, at the close.
        val early = DutyEngine()
        early.onFindSignal(FindSignal.Open(session), 0)
        early.onFix(fix(5_000))
        early.onFix(fix(10_000))
        val closed = early.onFindSignal(FindSignal.Closed, 12_000)
        assertEquals(2, closed.filterIsInstance<DutyEffect.WriteFind>().single().fixes.size)

        // On duty the duty trail holds the fixes: the session raises the cadence and tells the driver, but writes no second record.
        val onDuty = DutyEngine()
        onDuty.startDuty()
        onDuty.onFindSignal(FindSignal.Open(session), 0)
        onDuty.onFix(fix(5_000))
        assertTrue(onDuty.onFindSignal(FindSignal.Closed, 9_000).none { it is DutyEffect.WriteFind })

        // The signal comes from the server's notices (md-ffi's location_find_notice grammar) or the duty view's own entry.
        val parser = FindNoticeParser { tier, body ->
            if (tier != "find") null else if (body == "closed") FindSignal.Closed else body.removePrefix("open ").takeIf { body.startsWith("open ") && it.length == 32 }?.let { FindSignal.Open(it) }
        }
        assertEquals(FindSignal.Open(session), FindSignals.fromAnswer("""{"notices":[{"tier":"find","body":"open $session"}]}""", parser))
        assertEquals(FindSignal.Open(null), FindSignals.fromAnswer("""{"notices":[{"kind":"finding","minutes":15}]}""", parser))
        assertEquals(FindSignal.Closed, FindSignals.fromAnswer("""{"notices":[{"kind":"alert"}]}""", parser))
        assertNull("a sync that only counts notices says nothing", FindSignals.fromAnswer("""{"ok":true,"notices":0}""", parser))

        // The parked fix: the best accuracy of the stop's first three minutes (FIND-006); a mock fix never.
        val trail = listOf(fix(1_000, 25), fix(60_000, 6), fix(120_000, 40), fix(170_000, 3, mock = true), fix(200_000, 2))
        assertEquals(60_000L, ParkedFix.best(trail, 0)!!.elapsedMs)

        // A stop: five minutes still on duty writes the parked fix once.
        val stopper = DutyEngine()
        stopper.startDuty()
        stopper.onActivity(true, 0)
        for (s in 0..250 step 5) stopper.onFix(fix(s * 1_000L, accuracyM = if (s == 100) 4 else 20))
        val stopped = stopper.tick(300_000)
        assertEquals(100_000L, stopped.filterIsInstance<DutyEffect.WriteParked>().single().fix.elapsedMs)
        assertTrue(DutyEffect.Request(LocationRequestSpec(Priority.BALANCED, 300_000)) in stopped)
        assertTrue(stopper.tick(301_000).none { it is DutyEffect.WriteParked })
    }

    // ---- 003: the attestation is attached at enrolment; a rooted, hooked or emulated device is flagged (softly) --------------------

    private class FakeKeys : SecureKeyStoreFfi {
        override fun publicKey(): ByteArray = ByteArray(65) { if (it == 0) 4 else 7 }
        override fun sign(message: ByteArray, requireUserAuth: Boolean): ByteArray = ByteArray(64)
    }

    private class FakeMaker : DeviceKeyMaker {
        var made = false
        var challenge: ByteArray? = null
        override fun exists() = made
        override fun createAttested(challenge: ByteArray): List<ByteArray> {
            made = true
            this.challenge = challenge
            return listOf(byteArrayOf(1, 2, 3), byteArrayOf(4, 5, 6))
        }
    }

    private class FakeNet(val fail: Boolean = false) : NetTransportFfi {
        val seen = ArrayList<Map<String, Any?>>()
        override fun send(request: ByteArray): ByteArray {
            if (fail) throw NetTransportFfiException.Unavailable()
            seen.add(Json.parseObject(String(request)))
            return """{"status":200,"headers":{},"body":""}""".toByteArray()
        }
    }

    private fun enrolRequest(path: String): ByteArray {
        val body = Base64.getEncoder().encodeToString("""{"device_id":"ab","device_public_key":"cd","invite_code":"mdinv1.x.12345678","attestation":null}""".toByteArray())
        return Json.write(mapOf("method" to "POST", "path" to path, "headers" to emptyMap<String, String>(), "body" to body)).toByteArray()
    }

    private class Env(
        val files: Set<String> = emptySet(), val build: Map<String, String> = emptyMap(), val classes: Set<String> = emptySet(),
        val maps: String = "", val stack: String = "",
    ) : ProbeEnv {
        override fun fileExists(path: String) = path in files
        override fun build(field: String) = build[field].orEmpty()
        override fun classLoads(name: String) = name in classes
        override fun mapsText() = maps
        override fun stackText() = stack
    }

    @Test
    fun int_shell_duty_003_the_attestation_is_attached_at_enrolment_and_root_hook_emulator_are_soft_signals() {
        // The key is made against a fresh server nonce, once.
        val nonce = ByteArray(32) { it.toByte() }
        val maker = FakeMaker()
        val holder = AttestationHolder()
        var fetches = 0
        val keys = AttestedKeys(FakeKeys(), maker, { fetches++; nonce }, holder)
        assertEquals(65, keys.publicKey().size)
        keys.publicKey()
        assertEquals(1, fetches)
        assertTrue(nonce.contentEquals(maker.challenge))
        assertEquals(2, holder.peek()!!.chain.size)

        // It goes out with the enrolment request, and only with that.
        val net = FakeNet()
        val transport = AttestingTransport(net, holder)
        transport.send(enrolRequest("/v1/auth/nonce"))
        assertNotNull("another path leaves it in place", holder.peek())
        assertNull(decodeFields(net.seen[0])["attestation"])
        transport.send(enrolRequest("/v1/enrol/driver"))
        val attestation = Json.parseObject(decodeFields(net.seen[1])["attestation"] as String)
        assertEquals(Base64.getEncoder().encodeToString(nonce), attestation["nonce"])
        assertEquals(listOf(Base64.getEncoder().encodeToString(byteArrayOf(1, 2, 3)), Base64.getEncoder().encodeToString(byteArrayOf(4, 5, 6))), attestation["chain"])
        assertEquals("the other fields are untouched", "mdinv1.x.12345678", decodeFields(net.seen[1])["invite_code"])
        assertNull("it is spent once the server has answered", holder.peek())

        // An unreachable server keeps it for the next try; no nonce, no key (the core says offline and tries later).
        val keep = AttestationHolder().apply { set(AttestationDoc(nonce, listOf(byteArrayOf(9)))) }
        assertThrows(NetTransportFfiException::class.java) { AttestingTransport(FakeNet(fail = true), keep).send(enrolRequest("/v1/enrol/owner")) }
        assertNotNull(keep.peek())
        val offline = FakeMaker()
        assertThrows(SecureKeyStoreFfiException::class.java) { AttestedKeys(FakeKeys(), offline, { error("offline") }, AttestationHolder()).publicKey() }
        assertFalse("no key was made", offline.made)

        // Root, hook and emulator signals: found by their marks, always soft, reported once.
        assertTrue(IntegrityProbe.run(Env()).isEmpty())
        assertEquals(listOf(IntegritySignal(IntegritySignal.ROOT, IntegritySignal.JAVA)), IntegrityProbe.run(Env(files = setOf("/system/xbin/su"))))
        assertEquals(listOf(IntegritySignal(IntegritySignal.ROOT, IntegritySignal.JAVA)), IntegrityProbe.run(Env(build = mapOf("TAGS" to "release-keys,test-keys"))))
        val hooked = IntegrityProbe.run(Env(classes = setOf("de.robv.android.xposed.XposedBridge"), maps = "7f00 r-xp /data/local/tmp/frida-agent.so"))
        assertEquals(setOf(IntegritySignal(IntegritySignal.HOOK, IntegritySignal.JAVA), IntegritySignal(IntegritySignal.HOOK, IntegritySignal.NATIVE)), hooked.toSet())
        val emulated = IntegrityProbe.run(Env(build = mapOf("FINGERPRINT" to "generic_x86/sdk_gphone/generic", "HARDWARE" to "ranchu")))
        assertEquals(listOf(IntegritySignal(IntegritySignal.EMULATOR, IntegritySignal.JAVA)), emulated)
        assertTrue((hooked + emulated).all { it.soft })

        val sent = ArrayList<String>()
        var accept = false
        val sink = object : RecordSink {
            override fun findRecord(session: String, fixes: List<GnssFix>) = true
            override fun parkedFix(fix: GnssFix) = true
            override fun integritySignal(kind: Int, layer: Int, atMs: Long): Boolean {
                sent.add("$kind.$layer")
                return accept
            }
        }
        val memory = object : KeyValue {
            val m = HashMap<String, String>()
            override fun get(key: String) = m[key]
            override fun put(key: String, value: String) {
                m[key] = value
            }
        }
        val reporter = IntegrityReporter(Env(files = setOf("/sbin/su")), sink, memory) { 5L }
        reporter.reportOnce()
        assertEquals("a refused signal is not marked as reported", listOf("0.0"), sent)
        accept = true
        reporter.reportOnce()
        reporter.reportOnce()
        assertEquals("sent again until taken, then never again", listOf("0.0", "0.0"), sent)

        // The write that the core did not take is kept and offered again after the next sync.
        var open = false
        val retry = RetryingSink(CommandRecordSink { if (open) """{"ok":true}""" else """{"ok":false,"error":"not_built"}""" })
        assertFalse(retry.parkedFix(fix(1_000)))
        assertEquals(1, retry.pendingCount())
        open = true
        retry.flush()
        assertEquals(0, retry.pendingCount())
    }

    // md-x-int-w4-signup: the nonce request is a POST, so the server (ADR-004 D9) answers 400 without an Idempotency-Key header.
    @Test
    fun int_shell_duty_005_the_nonce_request_carries_an_idempotency_key() {
        val nonce = ByteArray(32) { (it + 1).toByte() }
        val seen = ArrayList<Map<String, Any?>>()
        val net = object : NetTransportFfi {
            override fun send(request: ByteArray): ByteArray {
                val envelope = Json.parseObject(String(request, Charsets.UTF_8))
                seen.add(envelope)
                @Suppress("UNCHECKED_CAST")
                val key = (envelope["headers"] as Map<String, Any?>)["Idempotency-Key"] as? String
                if (key == null) return """{"status":400,"headers":{},"body":""}""".toByteArray()
                val body = Base64.getEncoder().encodeToString("""{"nonce":"${Base64.getEncoder().encodeToString(nonce)}"}""".toByteArray())
                return """{"status":200,"headers":{},"body":"$body"}""".toByteArray()
            }
        }
        val got = ServerNonce(net).fetch()
        assertTrue(nonce.contentEquals(got))
        assertEquals("POST", seen[0]["method"])
        assertEquals("/v1/auth/nonce", seen[0]["path"])
        @Suppress("UNCHECKED_CAST")
        val key = (seen[0]["headers"] as Map<String, Any?>)["Idempotency-Key"] as String
        assertTrue("1..=128 printable ASCII: $key", key.length in 1..128 && key.all { it.code in 0x21..0x7e })
        ServerNonce(net).fetch()
        assertTrue("a fresh key per request", (seen[1]["headers"] as Map<*, *>)["Idempotency-Key"] != key)
    }

    @Suppress("UNCHECKED_CAST")
    private fun decodeFields(envelope: Map<String, Any?>): Map<String, Any?> =
        Json.parseObject(String(Base64.getDecoder().decode(envelope["body"] as String)))

    // ---- 004: while the app is in front a pull runs every 60 s and stops when it leaves the front -----------------------------------

    private class FakeTicker : Ticker {
        var now = 0L
        private val queue = ArrayList<Pair<Long, Runnable>>()
        override fun postDelayed(delayMs: Long, task: Runnable): () -> Unit {
            val entry = (now + delayMs) to task
            queue.add(entry)
            return { queue.remove(entry) }
        }

        fun advance(ms: Long) {
            val target = now + ms
            while (true) {
                val next = queue.filter { it.first <= target }.minByOrNull { it.first } ?: break
                queue.remove(next)
                now = next.first
                next.second.run()
            }
            now = target
        }
    }

    @Test
    fun int_shell_duty_004_while_the_app_is_in_front_a_pull_runs_every_60_seconds_and_stops_when_it_leaves() {
        val ticker = FakeTicker()
        var pulls = 0
        val pull = FrontPull(ticker, { pulls++ })
        ticker.advance(10 * 60_000)
        assertEquals("nothing runs while the app is not in front", 0, pulls)

        pull.onFront(true)
        pull.onFront(true) // a second screen coming to the front is not a second timer
        ticker.advance(59_999)
        assertEquals(0, pulls)
        ticker.advance(1)
        assertEquals(1, pulls)
        ticker.advance(120_000)
        assertEquals(3, pulls)

        pull.onFront(false)
        assertFalse(pull.running)
        ticker.advance(10 * 60_000)
        assertEquals("it stops when the app leaves the front", 3, pulls)

        pull.onFront(true)
        ticker.advance(60_000)
        assertEquals(4, pulls)
        assertEquals(60_000L, FrontPull.PERIOD_MS)
    }
}
