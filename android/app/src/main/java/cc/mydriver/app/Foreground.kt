package cc.mydriver.app

import android.app.Activity
import android.app.Application
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.fragment.app.FragmentActivity
import java.lang.ref.WeakReference
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit

/**
 * The activity that is on screen. The Keystore's confirmation prompt and Credential Manager need one; the core calls the shell
 * from a worker thread, so the shell finds the screen here and hops to the main thread.
 */
object Foreground {
    private var resumed: WeakReference<FragmentActivity>? = null

    val activity: FragmentActivity? get() = resumed?.get()

    fun install(app: Application) {
        app.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityResumed(a: Activity) {
                if (a is FragmentActivity) resumed = WeakReference(a)
            }

            override fun onActivityPaused(a: Activity) {
                if (resumed?.get() === a) resumed = null
            }

            override fun onActivityCreated(a: Activity, s: Bundle?) = Unit
            override fun onActivityStarted(a: Activity) = Unit
            override fun onActivityStopped(a: Activity) = Unit
            override fun onActivitySaveInstanceState(a: Activity, s: Bundle) = Unit
            override fun onActivityDestroyed(a: Activity) = Unit
        })
    }

    /** Runs [block] on the main thread and waits for its answer (never call this from the main thread). */
    fun <T> onMain(timeoutSeconds: Long = 130, block: () -> T): T {
        check(Looper.myLooper() != Looper.getMainLooper()) { "onMain waits; it must not be called on the main thread" }
        var result: Result<T>? = null
        val done = CountDownLatch(1)
        Handler(Looper.getMainLooper()).post {
            result = runCatching(block)
            done.countDown()
        }
        if (!done.await(timeoutSeconds, TimeUnit.SECONDS)) throw IllegalStateException("the screen did not answer in time")
        return result!!.getOrThrow()
    }
}
