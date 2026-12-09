package cc.mydriver.app

import android.content.Context
import android.os.Bundle
import android.util.Log
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.platform.app.InstrumentationRegistry
import java.security.MessageDigest

/**
 * Helpers of E2eTest (INTEGRATION-PLAN section 11, checks E1-E4). The test reports one result line per step as an instrumentation
 * status `md_line` = `<id> PASS|FAIL <evidence>`; `ops\vm-test\emu.ps1` prints these lines and stops at the first FAIL. A value
 * the next step needs (the owner's invite) goes out as the status `md_invite`.
 */
internal object E2e {
    private const val TAG = "MD_E2E"

    val target: Context get() = InstrumentationRegistry.getInstrumentation().targetContext

    /** An argument given to `am instrument -e <name> <value>`. */
    fun arg(name: String): String? = InstrumentationRegistry.getArguments().getString(name)

    private fun oneLine(text: String, max: Int = 300): String = text.replace(Regex("\\s+"), " ").trim().take(max)

    fun status(key: String, value: String) {
        val b = Bundle()
        b.putString(key, value)
        InstrumentationRegistry.getInstrumentation().sendStatus(0, b)
    }

    /** Reports one step; a FAIL also fails the test (so the instrumentation run is not "OK"). */
    fun report(id: String, ok: Boolean, evidence: String) {
        val line = "$id ${if (ok) "PASS" else "FAIL"} ${oneLine(evidence)}"
        Log.i(TAG, line)
        status("md_line", line)
        if (!ok) throw AssertionError(line)
    }

    /** Polls [what] every 500 ms for up to [ms]; true as soon as it holds. */
    fun waitUntil(ms: Long, what: () -> Boolean): Boolean {
        val end = System.currentTimeMillis() + ms
        while (true) {
            if (runCatching(what).getOrDefault(false)) return true
            if (System.currentTimeMillis() >= end) return false
            Thread.sleep(500)
        }
    }

    /** True when a view with this text is on screen within [ms] (screens are opened on background threads, so Espresso alone is too early). */
    fun waitForText(resId: Int, ms: Long): Boolean = waitUntil(ms) {
        onView(withText(resId)).check(matches(isDisplayed()))
        true
    }

    fun click(resId: Int) {
        onView(withText(resId)).perform(click())
    }

    /** True when the answer is a JSON object with `"ok": true`. */
    fun ok(answer: String): Boolean = runCatching { Json.parseObject(answer)["ok"] == true }.getOrDefault(false)

    /** The first map anywhere in [value] whose [key] equals [wanted] (the answers' shapes are the pages', so a search, not a fixed path). */
    fun findMap(value: Any?, key: String, wanted: String): Map<*, *>? = when (value) {
        is Map<*, *> -> if (value[key] == wanted) value else value.values.firstNotNullOfOrNull { findMap(it, key, wanted) }
        is List<*> -> value.firstNotNullOfOrNull { findMap(it, key, wanted) }
        else -> null
    }

    /** A real (small) JPEG written to the app's private `captures/` folder, as the profile's picture; returns its file URI and hash. */
    fun pictureFile(name: String): Pair<String, String> {
        val dir = java.io.File(target.filesDir, "captures").apply { mkdirs() }
        val file = java.io.File(dir, "$name.jpg")
        val bmp = android.graphics.Bitmap.createBitmap(96, 96, android.graphics.Bitmap.Config.ARGB_8888)
        android.graphics.Canvas(bmp).drawColor(0xFF3366AA.toInt())
        file.outputStream().use { check(bmp.compress(android.graphics.Bitmap.CompressFormat.JPEG, 80, it)) { "jpeg" } }
        val hash = MessageDigest.getInstance("SHA-256").digest(file.readBytes()).joinToString("") { "%02x".format(it) }
        return "file://${file.absolutePath}" to "sha256:$hash"
    }
}
