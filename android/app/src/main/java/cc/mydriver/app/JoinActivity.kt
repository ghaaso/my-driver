package cc.mydriver.app

import android.content.Intent
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.widget.Button
import android.widget.EditText
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.fragment.app.FragmentActivity

/**
 * "Join a household" for a driver (used while the driver pages are not in the app, and as the entry of an invite link): the owner's
 * code typed as 4 + 4 digits, or the owner's QR scanned. Neither person types a server address. The scan and the typed code both end
 * in `DriverApp.enrol`.
 */
class JoinActivity : FragmentActivity() {
    private lateinit var field: EditText
    private lateinit var join: Button
    private lateinit var status: TextView
    private var scanned: String? = null

    private val scan = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val payload = r.data?.getStringExtra(ScanActivity.EXTRA_CODE)
        if (r.resultCode == RESULT_OK && payload != null) enrol(payload)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val col = Ui.column(this)
        col.addView(Ui.title(this, getString(R.string.join_title)))
        col.addView(Ui.body(this, getString(R.string.join_hint)))
        field = EditText(this).apply {
            inputType = InputType.TYPE_CLASS_NUMBER
            textSize = 34f
            gravity = Gravity.CENTER
            typeface = android.graphics.Typeface.MONOSPACE
            hint = "0000 0000"
            filters = arrayOf(android.text.InputFilter.LengthFilter(InviteCode.CODE_LENGTH + InviteCode.CODE_LENGTH / InviteCode.GROUP_SIZE))
            addTextChangedListener(Grouper())
        }
        col.addView(field)
        col.addView(Ui.body(this, getString(R.string.join_note)))
        join = Ui.primary(this, getString(R.string.join_button)) { InviteCode.typed(field.text.toString())?.let { enrol(it) } }
        join.isEnabled = false
        col.addView(join)
        col.addView(Ui.secondary(this, getString(R.string.join_scan)) { scan.launch(Intent(this, ScanActivity::class.java)) })
        status = Ui.body(this, "")
        col.addView(status)
        setContentView(Ui.screen(this, col))
        PendingInvite.take()?.let { enrol(it) }
    }

    /** Shows the digits as groups of four and enables Join when all of them are there. */
    private inner class Grouper : TextWatcher {
        private var busy = false
        override fun beforeTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) = Unit
        override fun onTextChanged(s: CharSequence?, a: Int, b: Int, c: Int) = Unit
        override fun afterTextChanged(s: Editable) {
            if (busy) return
            busy = true
            val digits = s.toString().filter { it.isDigit() }.take(InviteCode.CODE_LENGTH)
            val shown = InviteCode.display(digits)
            if (shown != s.toString()) {
                s.replace(0, s.length, shown)
            }
            join.isEnabled = digits.length == InviteCode.CODE_LENGTH
            busy = false
        }
    }

    private fun enrol(code: String) {
        join.isEnabled = false
        status.text = getString(R.string.join_working)
        val rt = runtime
        Thread {
            val result = runCatching { rt.driverCore().join(code) }.getOrDefault(JoinResult.WRONG_CODE)
            runOnUiThread {
                when (result) {
                    JoinResult.JOINED -> {
                        SyncScheduler.schedule(this)
                        startActivity(Intent(this, MainActivity::class.java))
                        finish()
                    }
                    JoinResult.OFFLINE -> status.text = getString(R.string.join_offline)
                    JoinResult.WRONG_CODE -> status.text = getString(R.string.join_wrong)
                }
                join.isEnabled = InviteCode.typed(field.text.toString()) != null
            }
        }.start()
    }
}
