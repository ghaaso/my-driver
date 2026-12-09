package cc.mydriver.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature

/**
 * Hosts the role's pages in a WebView, from the app's own assets through WebViewAssetLoader (no file:// and no network page). The
 * owner install shows prototype/owner-ui; the driver install shows prototype/driver-ui when it is in the build, else a plain page.
 * `window.MDNative` is the bridge (K9) to the core of the role; `MDNative.act` is the device door (K-D3).
 */
class MainActivity : FragmentActivity(), BridgeHost {
    private lateinit var web: WebView
    private lateinit var role: Role
    private var lastBack = 0L
    private var pendingAct: ((String) -> Unit)? = null
    private var pendingPermission: String? = null

    private val scan = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val code = r.data?.getStringExtra(ScanActivity.EXTRA_CODE)
        finishAct(if (r.resultCode == RESULT_OK && code != null) """{"ok":true,"code":${Json.write(code)}}""" else Act.failure("cancelled"))
    }
    private val photo = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val file = r.data?.getStringExtra(CaptureActivity.EXTRA_FILE)
        val bytes = r.data?.getLongExtra(CaptureActivity.EXTRA_BYTES, 0L) ?: 0L
        finishAct(if (r.resultCode == RESULT_OK && file != null) """{"ok":true,"file":${Json.write(file)},"bytes":$bytes,"mime":"image/jpeg"}""" else Act.failure("cancelled"))
    }
    private val permissions = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { grants ->
        val which = pendingPermission.orEmpty()
        finishAct(Act.allowed(which, grants.isEmpty() || grants.values.any { it }))
    }
    private val battery = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
        finishAct(Act.allowed("battery", pm.isIgnoringBatteryOptimizations(packageName)))
    }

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
        val core = runtime.core(role)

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

            // The pages never leave the app's own origin; anything else is refused (no remote page can reach MDNative).
            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean = request.url.host != Endpoints.ASSET_HOST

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
        return "https://${Endpoints.ASSET_HOST}/assets/$path"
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

    override fun pendingInvite(): String = PendingInvite.take() ?: ""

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

    override fun act(actJson: String, done: (String) -> Unit) {
        runOnUiThread { run(Act.parse(actJson), done) }
    }

    private fun finishAct(result: String) {
        pendingAct?.invoke(result)
        pendingAct = null
    }

    private fun run(act: Act, done: (String) -> Unit) {
        if (role != Role.DRIVER && act !is Act.ScanQr && act !is Act.ShareFile) return done(Act.failure("not_for_this_role"))
        if (pendingAct != null && (act is Act.ScanQr || act is Act.Photo || act is Act.AskPermission)) return done(Act.failure("busy"))
        when (act) {
            is Act.ScanQr -> { pendingAct = done; scan.launch(Intent(this, ScanActivity::class.java)) }
            is Act.Photo -> {
                pendingAct = done
                photo.launch(Intent(this, CaptureActivity::class.java).putExtra(CaptureActivity.EXTRA_FRONT, act.front).putExtra(CaptureActivity.EXTRA_GUIDE, act.guide))
            }
            is Act.FaceFrames -> done(Act.failure("not_built"))
            is Act.AskPermission -> askPermission(act.which, done)
            is Act.OpenMaps -> done(start(Intent(Intent.ACTION_VIEW, Uri.parse("geo:${act.lat},${act.lng}?q=${act.lat},${act.lng}(${Uri.encode(act.label)})"))))
            is Act.CallOwner -> done(act.number?.let { start(Intent(Intent.ACTION_DIAL, Uri.parse("tel:$it"))) } ?: Act.failure("no_number"))
            is Act.WhatsappOwner -> done(act.number?.let { start(Intent(Intent.ACTION_VIEW, Uri.parse("https://wa.me/${it.removePrefix("+")}"))) } ?: Act.failure("no_number"))
            is Act.ShareFile -> done(Share.shareKnownFile(this, act.path))
            is Act.OpenVendorBattery -> done(
                start(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)).takeIf { it.contains("\"ok\":true") }
                    ?: start(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:$packageName"))),
            )
            is Act.Unknown -> done(Act.failure("unknown_act"))
        }
    }

    private fun start(intent: Intent): String = try {
        startActivity(intent)
        """{"ok":true}"""
    } catch (e: android.content.ActivityNotFoundException) {
        Act.failure("no_app")
    } catch (e: SecurityException) {
        Act.failure("refused")
    }

    private fun askPermission(which: String, done: (String) -> Unit) {
        when (which) {
            "battery" -> {
                val pm = getSystemService(Context.POWER_SERVICE) as PowerManager
                if (pm.isIgnoringBatteryOptimizations(packageName)) return done(Act.allowed(which, true))
                pendingAct = done
                battery.launch(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:$packageName")))
            }
            else -> {
                val wanted = when (which) {
                    "notifications" -> if (Build.VERSION.SDK_INT >= 33) arrayOf(Manifest.permission.POST_NOTIFICATIONS) else emptyArray()
                    else -> arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION, Manifest.permission.ACTIVITY_RECOGNITION)
                        .filter { Build.VERSION.SDK_INT >= 29 || it != Manifest.permission.ACTIVITY_RECOGNITION }.toTypedArray()
                }
                val missing = wanted.filter { ContextCompat.checkSelfPermission(this, it) != PackageManager.PERMISSION_GRANTED }
                if (missing.isEmpty()) return done(Act.allowed(which, true))
                pendingAct = done
                pendingPermission = which
                permissions.launch(missing.toTypedArray())
            }
        }
    }

    companion object {
        /** Whether this build carries the driver pages (copied from prototype/driver-ui at build time). */
        fun hasDriverPages(context: Context): Boolean = context.assets.list("driver-ui")?.contains("index.html") == true
    }
}
