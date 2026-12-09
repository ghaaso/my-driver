package cc.mydriver.app

import android.content.Intent
import android.os.Bundle
import android.widget.Toast
import androidx.fragment.app.FragmentActivity

/**
 * The first screen. With no role chosen it asks "I employ a driver" / "I am a driver" (PROF-007: once chosen, the other role is
 * unreachable); with a role it goes straight on to that role's screen. An invite link opened before any role exists makes the
 * phone a driver's (the link is only ever a driver's).
 */
class LauncherActivity : FragmentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        route(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        route(intent)
    }

    private fun route(intent: Intent?) {
        val rt = runtime
        val link = intent?.data?.let { InviteCode.fromLink(it.host, it.path) }
        if (link != null) {
            if (rt.roles.chosen == null) rt.roles.choose(Role.DRIVER)
            if (rt.roles.chosen == Role.DRIVER) PendingInvite.code = link else Toast.makeText(this, R.string.role_other_app, Toast.LENGTH_LONG).show()
        }
        when (val role = rt.roles.chosen) {
            null -> showChoice()
            else -> go(role)
        }
    }

    private fun showChoice() {
        val col = Ui.column(this)
        col.addView(Ui.title(this, getString(R.string.role_title)))
        col.addView(Ui.choice(this, getString(R.string.role_owner), getString(R.string.role_owner_sub)) { choose(Role.OWNER) })
        col.addView(Ui.choice(this, getString(R.string.role_driver), getString(R.string.role_driver_sub)) { choose(Role.DRIVER) })
        col.addView(Ui.body(this, getString(R.string.role_note)))
        setContentView(Ui.screen(this, col))
    }

    private fun choose(role: Role) {
        if (!runtime.roles.choose(role)) return
        SyncScheduler.schedule(this)
        go(role)
    }

    private fun go(role: Role) {
        val rt = runtime
        val next = Thread {
            // Opening the core makes its data folder, so it happens off the main thread.
            val target: Class<*> = try {
                when (role) {
                    Role.OWNER -> if (rt.isSignedUp(Role.OWNER)) MainActivity::class.java else SignUpActivity::class.java
                    Role.DRIVER -> when {
                        rt.isSignedUp(Role.DRIVER) -> MainActivity::class.java
                        MainActivity.hasDriverPages(this) -> MainActivity::class.java
                        else -> JoinActivity::class.java
                    }
                }
            } catch (e: Exception) {
                if (role == Role.OWNER) SignUpActivity::class.java else JoinActivity::class.java
            }
            runOnUiThread {
                startActivity(Intent(this, target))
                finish()
            }
        }
        next.start()
    }
}

/** The invite a link left for the driver's join screen (kept in memory only; a code is good for 10 minutes). */
object PendingInvite {
    @Volatile
    var code: String? = null

    fun take(): String? = code.also { code = null }
}
