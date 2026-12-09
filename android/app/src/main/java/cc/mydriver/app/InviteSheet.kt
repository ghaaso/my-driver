package cc.mydriver.app

import android.app.Dialog
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.os.CountDownTimer
import android.view.Gravity
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.TextView
import java.util.Locale

/**
 * The owner's "Invite your driver" screen with the real code: the 8-digit code as 4 + 4 and the QR of the full payload
 * (`mdinv1.<household>.<code>`), with a 10-minute countdown and a share button. It opens over the owner page when the core has made
 * an invite (the page's own sketch of a code is covered by it).
 */
class InviteSheet(private val context: Context, private val payload: String) {
    private var timer: CountDownTimer? = null

    fun show() {
        val code = InviteCode.codeOf(payload)
        val col = Ui.column(context)
        col.addView(Ui.title(context, context.getString(R.string.invite_title)))
        col.addView(Ui.body(context, context.getString(R.string.invite_code_label)))
        col.addView(TextView(context).apply {
            text = InviteCode.display(code)
            textSize = 40f
            typeface = android.graphics.Typeface.MONOSPACE
            setTextColor(Ui.ACCENT)
            gravity = Gravity.CENTER
        })
        val countdown = TextView(context).apply { textSize = 18f; gravity = Gravity.CENTER; setPadding(0, Ui.dp(context, 8), 0, Ui.dp(context, 8)) }
        col.addView(countdown)
        col.addView(ImageView(context).apply {
            setImageBitmap(bitmapOf(QrCode.encode(payload)))
            layoutParams = ViewGroup.LayoutParams(Ui.dp(context, 240), Ui.dp(context, 240))
            scaleType = ImageView.ScaleType.FIT_CENTER
        })
        col.addView(Ui.body(context, context.getString(R.string.invite_valid)))
        val dialog = Dialog(context, android.R.style.Theme_Material_Light_NoActionBar)
        col.addView(Ui.secondary(context, context.getString(R.string.invite_share)) {
            val link = "https://${Endpoints.JOIN_HOST}${Endpoints.JOIN_PATH_PREFIX}$payload"
            val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, context.getString(R.string.invite_share_text, link, InviteCode.display(code)))
            context.startActivity(Intent.createChooser(send, context.getString(R.string.invite_share)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        })
        col.addView(Ui.primary(context, context.getString(R.string.invite_close)) { dialog.dismiss() })
        dialog.setContentView(Ui.screen(context, col))
        dialog.setOnDismissListener { timer?.cancel() }
        timer = object : CountDownTimer(VALID_MS, 1000) {
            override fun onTick(left: Long) {
                countdown.text = String.format(Locale.US, "%d:%02d", left / 60000, (left / 1000) % 60)
            }

            override fun onFinish() {
                countdown.text = "0:00"
            }
        }.start()
        dialog.show()
    }

    companion object {
        const val VALID_MS = 10 * 60 * 1000L

        /** The QR as a bitmap: 8 pixels a module, a quiet zone of 4 modules. */
        fun bitmapOf(m: QrCode.Matrix): Bitmap {
            val scale = 8
            val quiet = 4
            val side = (m.size + 2 * quiet) * scale
            val pixels = IntArray(side * side) { Color.WHITE }
            for (y in 0 until m.size) for (x in 0 until m.size) {
                if (!m[x, y]) continue
                for (dy in 0 until scale) for (dx in 0 until scale) pixels[((y + quiet) * scale + dy) * side + (x + quiet) * scale + dx] = Color.BLACK
            }
            return Bitmap.createBitmap(pixels, side, side, Bitmap.Config.ARGB_8888)
        }
    }
}
