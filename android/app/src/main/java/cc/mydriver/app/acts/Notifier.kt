package cc.mydriver.app.acts

import android.Manifest
import android.annotation.SuppressLint
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import cc.mydriver.app.AppCore
import cc.mydriver.app.LauncherActivity
import cc.mydriver.app.R
import cc.mydriver.app.Role
import java.time.LocalDate
import java.util.Locale

/** Remembers which items already notified (the last [CAP] keys, oldest dropped) in the app's private preferences. */
class PrefsSeenKeys(private val prefs: SharedPreferences) : SeenKeys {
    @Synchronized
    override fun has(key: String): Boolean = load().contains(key)

    @Synchronized
    override fun add(keys: List<String>) {
        val all = (load().filter { it !in keys } + keys).takeLast(CAP)
        prefs.edit().putString(NAME, all.joinToString("\n")).apply()
    }

    private fun load(): List<String> = prefs.getString(NAME, "").orEmpty().split('\n').filter { it.isNotEmpty() }

    private companion object {
        const val NAME = "seen"
        const val CAP = 300
    }
}

/** Shows local notifications after each sync (called by the shell's sync, on its own thread). Nothing leaves the phone. */
object Notifier {
    /** Reads the core's views for [role] and shows what is new. Never throws: a notification fault must not break a sync. */
    fun afterSync(context: Context, role: Role, core: AppCore, syncAnswer: String) {
        try {
            val prefs = context.getSharedPreferences("notices", Context.MODE_PRIVATE)
            ensureChannels(context)
            val views = ViewReader { view -> core.query(view, "{}") }
            val lang = if (Locale.getDefault().language == "ur") "ur" else "en"
            NoticeRun.afterSync(role, syncAnswer, views, PrefsSeenKeys(prefs), sink(context), lang, LocalDate.now().toString())
        } catch (e: Exception) {
            // Nothing to do: the next sync tries again.
        }
    }

    private fun allowed(context: Context): Boolean =
        (Build.VERSION.SDK_INT < 33 || ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED) &&
            NotificationManagerCompat.from(context).areNotificationsEnabled()

    @SuppressLint("MissingPermission")
    private fun sink(context: Context) = NoticeSink { n ->
        if (!allowed(context)) return@NoticeSink false
        val open = PendingIntent.getActivity(
            context, 0, Intent(context, LauncherActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val built = NotificationCompat.Builder(context, n.channel.id)
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setContentTitle(n.title)
            .setContentText(n.body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(n.body))
            .setPriority(if (n.channel == Channel.OWNER_URGENT) NotificationCompat.PRIORITY_HIGH else NotificationCompat.PRIORITY_DEFAULT)
            .setCategory(NotificationCompat.CATEGORY_MESSAGE)
            .setContentIntent(open)
            .setAutoCancel(true)
            .build()
        NotificationManagerCompat.from(context).notify(n.keys.first().hashCode(), built)
        true
    }

    fun ensureChannels(context: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        val manager = context.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(NotificationChannel(Channel.DRIVER.id, context.getString(R.string.channel_driver), NotificationManager.IMPORTANCE_DEFAULT))
        manager.createNotificationChannel(NotificationChannel(Channel.OWNER_URGENT.id, context.getString(R.string.channel_owner_urgent), NotificationManager.IMPORTANCE_HIGH))
        manager.createNotificationChannel(NotificationChannel(Channel.OWNER_DAILY.id, context.getString(R.string.channel_owner_daily), NotificationManager.IMPORTANCE_DEFAULT))
    }
}
