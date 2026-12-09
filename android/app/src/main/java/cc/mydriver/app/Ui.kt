package cc.mydriver.app

import android.content.Context
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** The few plain views of the shell's own screens (role choice, sign-up, join); the pages themselves are HTML. */
object Ui {
    const val ACCENT = 0xFF0F6B5C.toInt()
    private const val INK = 0xFF1B2A2F.toInt()
    private const val MUTED = 0xFF44565C.toInt()

    fun dp(c: Context, v: Int): Int = (v * c.resources.displayMetrics.density).toInt()

    fun screen(c: Context, content: LinearLayout): ScrollView = ScrollView(c).apply {
        isFillViewport = true
        setBackgroundColor(Color.WHITE)
        addView(content)
    }

    fun column(c: Context): LinearLayout = LinearLayout(c).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL
        setPadding(dp(c, 24), dp(c, 48), dp(c, 24), dp(c, 24))
    }

    fun title(c: Context, text: CharSequence): TextView = TextView(c).apply {
        this.text = text
        textSize = 26f
        setTextColor(INK)
        gravity = Gravity.CENTER
        setPadding(0, dp(c, 8), 0, dp(c, 12))
    }

    fun body(c: Context, text: CharSequence, centered: Boolean = true): TextView = TextView(c).apply {
        this.text = text
        textSize = 16f
        setTextColor(MUTED)
        if (centered) gravity = Gravity.CENTER
        setPadding(0, dp(c, 4), 0, dp(c, 12))
    }

    fun primary(c: Context, text: CharSequence, onClick: (View) -> Unit): Button = button(c, text, ACCENT, Color.WHITE, onClick)

    fun secondary(c: Context, text: CharSequence, onClick: (View) -> Unit): Button = button(c, text, 0xFFE6EEEC.toInt(), ACCENT, onClick)

    private fun button(c: Context, text: CharSequence, fill: Int, ink: Int, onClick: (View) -> Unit): Button = Button(c).apply {
        this.text = text
        isAllCaps = false
        textSize = 18f
        setTextColor(ink)
        background = GradientDrawable().apply { setColor(fill); cornerRadius = dp(c, 14).toFloat() }
        minimumHeight = dp(c, 56)
        layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
            topMargin = dp(c, 12)
        }
        setOnClickListener(onClick)
    }

    /** A large two-line choice (the role buttons). */
    fun choice(c: Context, head: CharSequence, sub: CharSequence, onClick: (View) -> Unit): LinearLayout = LinearLayout(c).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(c, 20), dp(c, 20), dp(c, 20), dp(c, 20))
        background = GradientDrawable().apply { setColor(0xFFF2F7F6.toInt()); cornerRadius = dp(c, 16).toFloat(); setStroke(dp(c, 2), ACCENT) }
        layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
            topMargin = dp(c, 16)
        }
        addView(TextView(c).apply { text = head; textSize = 22f; setTextColor(ACCENT) })
        addView(TextView(c).apply { text = sub; textSize = 15f; setTextColor(MUTED); setPadding(0, dp(c, 4), 0, 0) })
        isClickable = true
        isFocusable = true
        setOnClickListener(onClick)
    }
}
