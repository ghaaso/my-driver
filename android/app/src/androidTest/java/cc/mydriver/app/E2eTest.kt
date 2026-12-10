package cc.mydriver.app

import android.webkit.WebView
import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isAssignableFrom
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Checks E1-E4 of INTEGRATION-PLAN section 11, on two emulators (debug build: software passkey, server at 10.0.2.2:18080).
 * Not a suite: `ops\vm-test\emu.ps1` runs the methods one at a time, in this order, each as its own `am instrument` run, the
 * owner's on the `md-owner` emulator and the driver's on `md-driver`. State carries over in the app's own data between runs.
 * The code of the owner's invite travels as the status `md_invite` and comes back as the argument `invite`.
 *
 *   e1_role_screen (both)  e2_owner_signs_up (owner)  e3a_owner_makes_code (owner)  e3b_driver_joins_and_sends_profile (driver)
 *   e3c_owner_accepts (owner)  e3d_driver_sees_accepted (driver)  e4a_driver_duty_and_checklist (driver)  e4b_owner_sees_day (owner)
 */
@RunWith(AndroidJUnit4::class)
class E2eTest {
    private val runtime get() = E2e.target.runtime

    private fun webViewShown(ms: Long): Boolean = E2e.waitUntil(ms) {
        onView(isAssignableFrom(WebView::class.java)).check(matches(isDisplayed()))
        true
    }

    /** E1: a fresh install starts and asks for the role first. (The log check for FATAL EXCEPTION and ANR is the script's.) */
    @Test
    fun e1_role_screen() {
        runtime.prefs.edit().clear().commit()
        ActivityScenario.launch(LauncherActivity::class.java).use {
            val shown = E2e.waitForText(R.string.role_owner, 20_000) && E2e.waitForText(R.string.role_driver, 5_000)
            E2e.report("E1", shown && runtime.roles.chosen == null, "role screen shown: ${E2e.target.getString(R.string.role_owner)} / ${E2e.target.getString(R.string.role_driver)}")
        }
    }

    /** E2: the owner chooses the role, makes the (debug software) passkey, sees the recovery codes and reaches the owner pages. */
    @Test
    fun e2_owner_signs_up() {
        ActivityScenario.launch(LauncherActivity::class.java).use {
            E2e.report("E2", E2e.waitForText(R.string.role_owner, 20_000), "role screen")
            E2e.click(R.string.role_owner)
            E2e.report("E2", E2e.waitForText(R.string.signup_button, 30_000), "sign-up screen shown")
            E2e.click(R.string.signup_button)
            val codes = E2e.waitForText(R.string.codes_done, 90_000)
            E2e.report("E2", codes, if (codes) "passkey made, recovery codes shown" else "no recovery codes screen within 90 s (sign-up failed or the server is unreachable)")
            E2e.click(R.string.codes_done)
            E2e.report("E2", webViewShown(30_000), "owner pages shown in the WebView")
        }
        val signedUp = E2e.waitUntil(10_000) { runtime.ownerCore().signedUp() }
        E2e.report("E2", signedUp, "the core answers sign_up ok: this phone is enrolled on the server")
    }

    /** E3, owner side 1: the owner app makes the invite; its text (QR content, `mdinv1.<household>.<code>`) is passed on by the script. */
    @Test
    fun e3a_owner_makes_code() {
        val payload = runtime.ownerCore().invite()
        val parts = payload.split('.')
        val code = InviteCode.codeOf(payload)
        E2e.report("E3", InviteCode.isQrPayload(payload) && parts.size == 3, "invite text has the form mdinv1.<household>.<code>: household ${parts.getOrElse(1) { "?" }}")
        E2e.report("E3", InviteCode.typed(code) != null, "the code is ${InviteCode.CODE_LENGTH} digits (shown ${InviteCode.display(code)})")
        E2e.status("md_invite", payload)
    }

    /** E3, driver side: the driver app takes the owner's code (QR content passed by the script), enrols and sends a profile with a picture. */
    @Test
    fun e3b_driver_joins_and_sends_profile() {
        val invite = E2e.arg("invite")
        E2e.report("E3", !invite.isNullOrBlank(), "invite argument present")
        ActivityScenario.launch(LauncherActivity::class.java).use {
            E2e.report("E3", E2e.waitForText(R.string.role_driver, 20_000), "role screen on the driver phone")
            E2e.click(R.string.role_driver)
            E2e.report("E3", webViewShown(30_000) || E2e.waitForText(R.string.join_button, 5_000), "driver screen shown")
            val core = runtime.driverCore()
            val joined = core.join(invite!!)
            E2e.report("E3", joined == JoinResult.JOINED && core.enrolled(), "driver enrolled with the owner's code, no address typed: $joined")
            val (uri, hash) = E2e.pictureFile("profile")
            val picture = mapOf("uri" to uri, "hash" to hash)
            val command = Json.write(mapOf(
                "cmd" to "send_profile",
                "photos" to listOf("nic_front", "nic_back", "licence", "selfie", "photo").associateWith { picture },
                "fields" to mapOf("nic" to "35202-1234567-1", "licence" to "LHR-123456", "expiry" to "31 Dec 2030", "dob" to "14 Mar 1990"),
            ))
            val answer = core.handle(command)
            E2e.report("E3", E2e.ok(answer), "send_profile with a picture: $answer")
            E2e.report("E3", true, "driver synced: ${core.sync()}")
        }
    }

    /** E3, owner side 2: the profile reaches the owner, who accepts it. */
    @Test
    fun e3c_owner_accepts() {
        val core = runtime.ownerCore()
        var decision = ""
        val arrived = E2e.waitUntil(90_000) {
            core.sync()
            decision = core.query("decision", "{}")
            decision.contains("profile", ignoreCase = true) && !decision.contains("notBuilt")
        }
        E2e.report("E3", arrived, "the driver's profile reached the owner: $decision")
        val entry = runCatching { E2e.findMap(Json.parse(decision), "type", "profile") }.getOrNull()
        val id = entry?.get("id") as? String
        val command = Json.write(if (id != null) mapOf("cmd" to "accept_profile", "id" to id) else mapOf("cmd" to "accept_profile"))
        val answer = core.handle(command)
        E2e.report("E3", E2e.ok(answer), "owner accepts the profile: $answer")
        core.sync()
    }

    /** E3, driver side 2: the driver's app shows the paired (accepted) state. */
    @Test
    fun e3d_driver_sees_accepted() {
        val core = runtime.driverCore()
        var status = ""
        val accepted = E2e.waitUntil(90_000) {
            core.sync()
            status = core.query("status", "{}")
            status.contains("accepted", ignoreCase = true)
        }
        E2e.report("E3", accepted, "driver app shows the paired state: $status")
    }

    /** E4, driver side: duty start and a checklist, finished and synced. */
    @Test
    fun e4a_driver_duty_and_checklist() {
        val core = runtime.driverCore()
        // A fresh process has no replica until its first sync: wait for the owner's acceptance as e3d does.
        var status = ""
        val accepted = E2e.waitUntil(90_000) {
            core.sync()
            status = core.query("status", "{}")
            status.contains("accepted", ignoreCase = true)
        }
        E2e.report("E4", accepted, "driver app shows the paired state after a fresh start: $status")
        // The consent and the contract come before duty (the page's own order); a refusal here shows in the next answer.
        core.handle(Json.write(mapOf("cmd" to "consent_decide", "purposes" to listOf("location", "photos", "pay"))))
        core.handle(Json.write(mapOf("cmd" to "contract_sign")))
        val duty = core.handle(Json.write(mapOf("cmd" to "duty_start")))
        E2e.report("E4", E2e.ok(duty), "duty_start: $duty")
        val view = core.query("checklist", "{}")
        val parsed = runCatching { Json.parseObject(view) }.getOrNull()
        val runId: String? = parsed?.get("id") as? String
        val steps = (parsed?.get("steps") as? List<*>).orEmpty().filterIsInstance<Map<*, *>>()
        E2e.report("E4", runId != null && steps.isNotEmpty(), "a checklist is open: $view")
        for (step in steps) {
            val answer: Any? = when (step["type"]) {
                "check" -> true
                "choice" -> ((step["options"] as? List<*>)?.firstOrNull() as? Map<*, *>)?.get("id")
                "number" -> 12
                else -> null
            }
            if (answer == null) continue
            core.handle(Json.write(mapOf("cmd" to "checklist_answer", "id" to runId, "stepId" to step["id"], "answer" to answer)))
        }
        val finished = core.handle(Json.write(mapOf("cmd" to "checklist_finish", "id" to runId)))
        E2e.report("E4", E2e.ok(finished), "checklist_finish: $finished")
        E2e.report("E4", true, "driver synced: ${core.sync()}")
    }

    /** E4, owner side: the driver's duty start and checklist appear on the owner's Day within a few sync rounds. */
    @Test
    fun e4b_owner_sees_day() {
        val core = runtime.ownerCore()
        var day = ""
        val seen = E2e.waitUntil(90_000) {
            core.sync()
            day = core.query("day", "{}")
            day.contains("Duty started") && day.contains("Checklist")
        }
        E2e.report("E4", seen, "owner Day shows duty and checklist: $day")
    }
}
