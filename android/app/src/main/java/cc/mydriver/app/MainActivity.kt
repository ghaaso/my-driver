package cc.mydriver.app

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.fragment.app.FragmentActivity
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import cc.mydriver.app.acts.DeviceActs
import cc.mydriver.app.acts.JoinLink
import cc.mydriver.app.acts.JoinLinkCore
import cc.mydriver.app.acts.LinkOpener

/**
 * Hosts the role's pages in a WebView, from the app's own assets through WebViewAssetLoader (no file:// and no network page). The
 * owner install shows prototype/owner-ui; the driver install shows prototype/driver-ui when it is in the build, else a plain page.
 * `window.MDNative` is the bridge (K9) to the core of the role; `MDNative.act` is the device door (K-D3).
 */
class MainActivity : FragmentActivity(), BridgeHost {
    private lateinit var web: WebView
    private lateinit var role: Role
    private var lastBack = 0L
    // md-x-int-shell-acts: the K-D3 acts (package acts), made now because their launchers register before the screen starts.
    private val joinLink = JoinLink()
    private val acts = DeviceActs(this, { if (::role.isInitialized) role else null }, { if (::role.isInitialized) runtime.core(role) else null })

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val chosen = runtime.roles.chosen
        if (chosen == null) {
            startActivity(Intent(this, LauncherActivity::class.java))
            finish()
            return
        }
        role = chosen
        joinLink.payload = PendingInvite.take()
        val core = runtime.core(role).let { if (role == Role.DRIVER) JoinLinkCore(it, joinLink) else it }

        val loader = WebViewAssetLoader.Builder()
            .setDomain(Endpoints.ASSET_HOST)
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()
        web = WebView(this)
        WebView.setWebContentsDebuggingEnabled(BuildConfig.DEBUG)
        web.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = false
            allowFileAccess = false
            allowContentAccess = false
            javaScriptCanOpenWindowsAutomatically = false
            setSupportMultipleWindows(false)
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
            cacheMode = WebSettings.LOAD_NO_CACHE
            textZoom = 100
        }
        web.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? = loader.shouldInterceptRequest(request.url)

            // The pages never leave the app's own origin; anything else is refused (no remote page can reach MDNative). A call,
            // WhatsApp, geo: or maps link goes to the app that handles it (md-x-int-shell-acts).
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (request.url.host == Endpoints.ASSET_HOST) return false
                LinkOpener.open(this@MainActivity, request.url.toString())
                return true
            }

            override fun onPageFinished(view: WebView, url: String) {
                if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) view.evaluateJavascript(ExportHook.SCRIPT, null)
            }
        }
        web.addJavascriptInterface(MDNativeBridge(core, this), MDNativeBridge.NAME)
        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            WebViewCompat.addDocumentStartJavaScript(web, ExportHook.SCRIPT, setOf("https://${Endpoints.ASSET_HOST}"))
        }
        setContentView(FrameLayout(this).apply { addView(web, FrameLayout.LayoutParams(-1, -1)) })
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val now = System.currentTimeMillis()
                if (now - lastBack < 2500) {
                    finish()
                } else {
                    lastBack = now
                    web.evaluateJavascript("(function(){try{if(window.MD&&MD.back){MD.back();return true;}}catch(e){}return false;})()") { handled ->
                        if (handled != "true") Toast.makeText(this@MainActivity, R.string.notice_leave, Toast.LENGTH_SHORT).show()
                    }
                }
            }
        })
        if (savedInstanceState == null) web.loadUrl(startUrl())
        else web.restoreState(savedInstanceState)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        if (::web.isInitialized) web.saveState(outState)
    }

    override fun onResume() {
        super.onResume()
        if (::role.isInitialized) runtime.requestSync() // sync on open
    }

    override fun onDestroy() {
        if (::web.isInitialized) {
            web.removeJavascriptInterface(MDNativeBridge.NAME)
            web.destroy()
        }
        super.onDestroy()
    }

    private fun startUrl(): String {
        val path = when {
            role == Role.OWNER -> "owner-ui/index.html"
            hasDriverPages(this) -> "driver-ui/index.html"
            else -> "shell/driver-pending.html"
        }
        // An invite link opens the driver's join page with its code filled (?code=<digits>).
        val query = if (role == Role.DRIVER && path == "driver-ui/index.html") joinLink.query() else ""
        return "https://${Endpoints.ASSET_HOST}/assets/$path$query"
    }

    // ---- BridgeHost -------------------------------------------------------------------------------------------------------

    override fun afterHandle(commandJson: String, answerJson: String) {
        if (!WriteWatcher.succeeded(answerJson)) return
        runtime.requestSync() // after a write
        val name = runCatching { Json.parseObject(commandJson) }.getOrNull()?.let { m -> listOf("cmd", "type", "name", "command").firstNotNullOfOrNull { m[it] as? String } }
        if (name == "invite_driver" && role == Role.OWNER) {
            val payload = runCatching { Json.parseObject(answerJson)["id"] as? String }.getOrNull()
            if (payload != null && InviteCode.isQrPayload(payload)) runOnUiThread { InviteSheet(this, payload).show() }
        }
    }

    override fun pendingInvite(): String = joinLink.payload ?: ""

    override fun share(name: String, mime: String, base64: String): String {
        var out = Act.failure("fault")
        val done = java.util.concurrent.CountDownLatch(1)
        runOnUiThread {
            out = Share.exportBlob(this, name, mime, base64)
            done.countDown()
        }
        done.await(10, java.util.concurrent.TimeUnit.SECONDS)
        return out
    }

    override fun deliver(id: String, resultJson: String) {
        val call = "window.MD_actDone&&window.MD_actDone(${Json.write(id)},${Json.write(resultJson)})"
        runOnUiThread { if (::web.isInitialized) web.evaluateJavascript(call, null) }
    }

    override fun act(actJson: String, done: (String) -> Unit) = acts.run(actJson, done)

    companion object {
        /** Whether this build carries the driver pages (copied from prototype/driver-ui at build time). */
        fun hasDriverPages(context: Context): Boolean = context.assets.list("driver-ui")?.contains("index.html") == true
    }
}
