package cc.mydriver.app

import android.content.Intent
import android.os.Bundle
import android.widget.Button
import android.widget.TextView
import androidx.fragment.app.FragmentActivity
import uniffi.md_ffi.FfiException

/**
 * The owner's sign-up (PROF-008): one button, "Create passkey". Credential Manager makes the passkey for `mydriver.cc` and signs the
 * server's nonce; the core enrols this phone and returns eight recovery codes, which are shown once here (and kept in the app's
 * private storage until the owner says they are saved, so a killed app does not lose them).
 */
class SignUpActivity : FragmentActivity() {
    private lateinit var status: TextView
    private lateinit var go: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pending = runtime.keyValue.get(PENDING_CODES)
        if (pending != null) { showCodes(pending.split(' ')); return }
        val col = Ui.column(this)
        col.addView(Ui.title(this, getString(R.string.signup_title)))
        col.addView(Ui.body(this, getString(R.string.signup_body)))
        go = Ui.primary(this, getString(R.string.signup_button)) { start() }
        col.addView(go)
        status = Ui.body(this, "")
        col.addView(status)
        setContentView(Ui.screen(this, col))
    }

    private fun start() {
        go.isEnabled = false
        go.text = getString(R.string.signup_working)
        status.text = ""
        val rt = runtime
        Thread {
            val outcome: Result<List<String>> = runCatching {
                val core = rt.ownerCore()
                val answer = Json.parseObject(core.signUp(PasskeyFactory.create()))
                (answer["recovery_codes"] as? List<*>).orEmpty().map { it.toString() }
            }
            runOnUiThread {
                outcome.onSuccess { codes ->
                    rt.keyValue.put(PENDING_CODES, codes.joinToString(" "))
                    SyncScheduler.schedule(this)
                    showCodes(codes)
                }.onFailure { e ->
                    go.isEnabled = true
                    go.text = getString(R.string.signup_button)
                    status.text = getString(messageFor(e))
                }
            }
        }.start()
    }

    private fun messageFor(e: Throwable): Int {
        val text = (e.message ?: "").lowercase()
        return when {
            e is uniffi.md_ffi.PasskeyFfiException.Refused || text.contains("cancel") -> R.string.signup_cancelled
            text.contains("unavailable") || text.contains("offline") || text.contains("transport") || text.contains("network") -> R.string.signup_offline
            e is FfiException -> R.string.signup_failed
            else -> R.string.signup_failed
        }
    }

    private fun showCodes(codes: List<String>) {
        val col = Ui.column(this)
        col.addView(Ui.title(this, getString(R.string.codes_title)))
        col.addView(Ui.body(this, getString(R.string.codes_body)))
        col.addView(TextView(this).apply {
            text = codes.chunked(2).joinToString("\n") { it.joinToString("      ") }
            textSize = 20f
            typeface = android.graphics.Typeface.MONOSPACE
            setTextIsSelectable(true)
            gravity = android.view.Gravity.CENTER
            setPadding(0, Ui.dp(this@SignUpActivity, 8), 0, Ui.dp(this@SignUpActivity, 16))
        })
        col.addView(Ui.secondary(this, getString(R.string.codes_share)) {
            val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, codes.joinToString("\n"))
            startActivity(Intent.createChooser(send, getString(R.string.codes_share)))
        })
        col.addView(Ui.primary(this, getString(R.string.codes_done)) {
            runtime.prefs.edit().remove(PENDING_CODES).commit()
            startActivity(Intent(this, MainActivity::class.java))
            finish()
        })
        setContentView(Ui.screen(this, col))
    }

    private companion object {
        const val PENDING_CODES = "pending_recovery_codes"
    }
}
