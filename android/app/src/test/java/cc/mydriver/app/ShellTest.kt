package cc.mydriver.app

import java.io.File
import java.util.zip.ZipFile
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The four tests of the row md-x-int-android-shell (ids int_android_shell_001 to 004): the check is
 * `android\gradlew.bat assembleDebug testDebugUnitTest`. A test's id is the start of its name.
 */
class ShellTest {
    private val moduleDir = File(System.getProperty("md.moduleDir") ?: error("md.moduleDir is not set (run through Gradle)"))
    private fun text(path: String): String = File(moduleDir, path).readText()

    /** 001: the debug APK builds, with libmd_ffi.so for the three ABIs and the owner pages in its assets. */
    @Test
    fun int_android_shell_001_the_debug_apk_has_libmd_ffi_for_the_three_abis() {
        val apk = File(moduleDir, "build/outputs/apk/debug/app-debug.apk")
        assertTrue("the debug APK was not built at $apk", apk.isFile)
        ZipFile(apk).use { zip ->
            for (abi in listOf("arm64-v8a", "armeabi-v7a", "x86_64")) {
                val entry = zip.getEntry("lib/$abi/libmd_ffi.so")
                assertNotNull("lib/$abi/libmd_ffi.so is missing from the APK", entry)
                assertTrue("lib/$abi/libmd_ffi.so is empty", entry.size > 1_000_000)
                assertEquals("lib/$abi/libmd_ffi.so is compressed (it must be stored for page alignment)", 0, entry.method)
            }
            assertNotNull("the owner pages are not in the assets", zip.getEntry("assets/owner-ui/index.html"))
            assertNotNull("the driver fallback page is not in the assets", zip.getEntry("assets/shell/driver-pending.html"))
            assertNotNull("JNA's native dispatcher is missing for x86_64", zip.getEntry("lib/x86_64/libjnidispatch.so"))
        }
    }

    /** 002: the base URL is https://api.mydriver.cc in release and 10.0.2.2:18080 in debug; release forbids cleartext. */
    @Test
    fun int_android_shell_002_base_url_per_build_and_no_cleartext_in_release() {
        assertEquals("https://api.mydriver.cc", Endpoints.baseUrlFor(debugBuild = false))
        assertEquals("http://10.0.2.2:18080", Endpoints.baseUrlFor(debugBuild = true))
        // This run is the debug variant: its compiled-in address is the debug one.
        assertTrue(BuildConfig.DEBUG)
        assertEquals(Endpoints.DEBUG_BASE_URL, BuildConfig.BASE_URL)
        // The release variant's address is the one in the Gradle file's release block.
        val gradle = text("build.gradle.kts")
        val release = gradle.substring(gradle.indexOf("release {"))
        assertTrue("release does not set BASE_URL to the tunnel", release.contains("buildConfigField(\"String\", \"BASE_URL\", \"\\\"https://api.mydriver.cc\\\"\")"))
        assertFalse("the debug address is in the release block", release.contains("10.0.2.2"))
        assertTrue("the software passkey must be off in release", release.contains("buildConfigField(\"boolean\", \"SOFTWARE_PASSKEY\", \"false\")"))

        // Release forbids cleartext: the manifest says so, the one network config (main, used by release) says so, and no
        // release folder overrides it; the debug folder allows 10.0.2.2 alone.
        val manifest = text("src/main/AndroidManifest.xml")
        assertTrue(manifest.contains("android:usesCleartextTraffic=\"false\""))
        assertTrue(manifest.contains("android:networkSecurityConfig=\"@xml/network_security_config\""))
        val main = text("src/main/res/xml/network_security_config.xml").replace(Regex("<!--.*?-->", RegexOption.DOT_MATCHES_ALL), "")
        assertTrue(main.contains("<base-config cleartextTrafficPermitted=\"false\">"))
        assertFalse(main.contains("cleartextTrafficPermitted=\"true\""))
        assertFalse(main.contains("domain-config"))
        assertFalse(File(moduleDir, "src/release/res").exists())
        val debug = text("src/debug/res/xml/network_security_config.xml").replace(Regex("<!--.*?-->", RegexOption.DOT_MATCHES_ALL), "")
        assertEquals(1, Regex("cleartextTrafficPermitted=\"true\"").findAll(debug).count())
        assertEquals(listOf("10.0.2.2"), Regex("<domain[^>]*>([^<]+)</domain>").findAll(debug).map { it.groupValues[1] }.toList())

        // The transport enforces the same rule in code, and a path can never change the host.
        Endpoints.resolve(Endpoints.RELEASE_BASE_URL, "/v1/min-version", allowCleartext = false)
        assertThrows(IllegalArgumentException::class.java) { Endpoints.resolve(Endpoints.DEBUG_BASE_URL, "/v1/min-version", allowCleartext = false) }
        assertEquals("http://10.0.2.2:18080/v1/x", Endpoints.resolve(Endpoints.DEBUG_BASE_URL, "/v1/x", allowCleartext = true).toString())
        for (bad in listOf("//evil.example/x", "http://evil.example/x", "v1/x", "/v1/x y", "/v1/\r\nHost: x", "\\\\evil")) {
            assertThrows("path $bad", IllegalArgumentException::class.java) { Endpoints.resolve(Endpoints.RELEASE_BASE_URL, bad, allowCleartext = false) }
        }
    }

    /** 003: the MDNative bridge passes query and handle strings through unchanged, in both directions, to a fake core. */
    @Test
    fun int_android_shell_003_mdnative_passes_strings_unchanged_to_the_core() {
        val core = FakeCore()
        val host = FakeHost()
        val bridge = MDNativeBridge(core, host)
        val tricky = listOf(
            "", " ", "{}", """{"a":"b"}""", "line\nbreak\ttab\r", "quote \" and backslash \\ and slash /", "Urdu: اردو ‮",
            "emoji 🚗", "\u0000nul", "x".repeat(200_000), """{"cmd":"confirm_deduction","amount":"1,200"}""",
        )
        for (s in tricky) {
            core.queryAnswer = "A$s"
            assertEquals("A$s", bridge.query("view-$s", s))
            assertEquals("view-$s" to s, core.lastQuery)
            core.handleAnswer = """{"ok":false,"error":"$s"}"""
            assertEquals("""{"ok":false,"error":"$s"}""", bridge.handle(s))
            assertEquals(s, core.lastHandle)
            assertEquals("the host sees the command and the answer as they are", s to """{"ok":false,"error":"$s"}""", host.lastAfterHandle)
        }
        core.syncAnswer = """{"ok":true,"uploaded":2,"pulled":3,"notices":0}"""
        assertEquals(core.syncAnswer, bridge.sync())
        // A core that throws never throws into the page.
        core.fail = true
        assertEquals(MDNativeBridge.FAULT_VIEW, bridge.query("x", "{}"))
        assertEquals(MDNativeBridge.FAULT_COMMAND, bridge.handle("{}"))
        assertEquals(MDNativeBridge.FAULT_SYNC, bridge.sync())
        // The act door answers with an id at once; the result comes later through the host.
        val id = bridge.act("""{"act":"scan_qr"}""")
        assertTrue(id.startsWith("act-"))
        assertEquals("""{"act":"scan_qr"}""" to id, host.acts.single())
        assertEquals(1, host.delivered.size)
        assertEquals(id to """{"ok":true,"echo":true}""", host.delivered.single())
    }

    /** 004: once a role is chosen, the other role's entry is unreachable; the choice survives a restart. */
    @Test
    fun int_android_shell_004_a_chosen_role_makes_the_other_roles_entry_unreachable() {
        val disk = HashMap<String, String>()
        val kv = object : KeyValue {
            override fun get(key: String) = disk[key]
            override fun put(key: String, value: String) { disk[key] = value }
        }
        val first = RoleStore(kv)
        assertNull(first.chosen)
        assertFalse(first.canEnter(Role.OWNER))
        assertFalse(first.canEnter(Role.DRIVER))
        assertThrows(RoleLockedException::class.java) { first.require(Role.OWNER) }

        assertTrue(first.choose(Role.DRIVER))
        assertTrue(first.canEnter(Role.DRIVER))
        assertFalse("the owner's entry must be unreachable once the driver role is chosen", first.canEnter(Role.OWNER))
        assertFalse("choosing the other role is refused", first.choose(Role.OWNER))
        assertEquals(Role.DRIVER, first.chosen)
        assertThrows(RoleLockedException::class.java) { first.require(Role.OWNER) }
        assertEquals(Role.DRIVER, first.require(Role.DRIVER))
        assertTrue("choosing the same role again is fine", first.choose(Role.DRIVER))

        // A new process reads the same disk and gets the same answer.
        val second = RoleStore(kv)
        assertEquals(Role.DRIVER, second.chosen)
        assertFalse(second.canEnter(Role.OWNER))

        // Garbage on the disk is no role.
        disk["role"] = "admin"
        assertNull(RoleStore(kv).chosen)

        // The owner side is the mirror image.
        val owner = RoleStore(HashMap<String, String>().let { m -> object : KeyValue { override fun get(key: String) = m[key]; override fun put(key: String, value: String) { m[key] = value } } })
        assertTrue(owner.choose(Role.OWNER))
        assertFalse(owner.canEnter(Role.DRIVER))
        assertFalse(owner.choose(Role.DRIVER))
    }

    private class FakeCore : AppCore {
        var queryAnswer = ""
        var handleAnswer = ""
        var syncAnswer = ""
        var lastQuery: Pair<String, String>? = null
        var lastHandle: String? = null
        var fail = false
        override fun query(viewId: String, paramsJson: String): String {
            if (fail) error("boom")
            lastQuery = viewId to paramsJson
            return queryAnswer
        }
        override fun handle(commandJson: String): String {
            if (fail) error("boom")
            lastHandle = commandJson
            return handleAnswer
        }
        override fun sync(): String {
            if (fail) error("boom")
            return syncAnswer
        }
    }

    private class FakeHost : BridgeHost {
        var lastAfterHandle: Pair<String, String>? = null
        val acts = ArrayList<Pair<String, String>>()
        val delivered = ArrayList<Pair<String, String>>()
        override fun afterHandle(commandJson: String, answerJson: String) { lastAfterHandle = commandJson to answerJson }
        override fun act(actJson: String, done: (String) -> Unit) {
            acts.add(actJson to "")
            // The result arrives after the id was returned: remember the call, answer when the id is known.
            pending = done
            // Answer straight away; the bridge adds the id.
            done("""{"ok":true,"echo":true}""")
        }
        private var pending: ((String) -> Unit)? = null
        override fun share(name: String, mime: String, base64: String) = "{}"
        override fun pendingInvite() = ""
        override fun deliver(id: String, resultJson: String) {
            delivered.add(id to resultJson)
            acts[acts.lastIndex] = acts.last().first to id
        }
    }
}
