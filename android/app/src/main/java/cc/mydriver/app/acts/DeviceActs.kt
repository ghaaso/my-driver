package cc.mydriver.app.acts

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import cc.mydriver.app.Act
import cc.mydriver.app.AppCore
import cc.mydriver.app.CaptureActivity
import cc.mydriver.app.Json
import cc.mydriver.app.R
import cc.mydriver.app.Role
import cc.mydriver.app.ScanActivity
import cc.mydriver.app.Share
import cc.mydriver.app.w3.LocationAsk
import java.io.File
import java.security.MessageDigest

/** Opens the links of [Links] outside the app: the dialer, WhatsApp, a maps app. Returns whether the link was one of those. */
object LinkOpener {
    fun open(context: Context, url: String): Boolean {
        val target = Links.classify(url) ?: return false
        return start(context, Intent(target.action, Uri.parse(target.uri))) == null
    }

    /** Starts [intent]; null when it started, else the error word for the act's answer. */
    fun start(context: Context, intent: Intent): String? = try {
        context.startActivity(intent)
        null
    } catch (e: ActivityNotFoundException) {
        "no_app"
    } catch (e: SecurityException) {
        "refused"
    }
}

/**
 * The K-D3 acts on the phone (MainActivity makes one at construction, because activity-result launchers must be registered
 * before the screen starts). The one entry is [run]: it hops to the main thread and hands the act JSON to the [ActRouter].
 * [core] answers the `me` view for the owner's number when an act brings none.
 */
class DeviceActs(private val activity: FragmentActivity, role: () -> Role?, private val core: () -> AppCore?) : ActHandlers {
    private val router = ActRouter(this, role)
    private var pending: ((String) -> Unit)? = null
    private var pendingPermission = ""
    private var photoKind = ""
    private var faceMoves: List<String> = emptyList()
    private val faceFiles = ArrayList<String>()

    private val scan = activity.registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val payload = r.data?.getStringExtra(ScanActivity.EXTRA_CODE)
        finish(if (r.resultCode == RESULT_OK && payload != null) ActResults.scan(payload) else Act.failure("cancelled"))
    }
    private val photo = activity.registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val name = r.data?.getStringExtra(CaptureActivity.EXTRA_FILE)
        val bytes = r.data?.getLongExtra(CaptureActivity.EXTRA_BYTES, 0L) ?: 0L
        finish(if (r.resultCode == RESULT_OK && name != null) ActResults.photo(photoKind, name, bytes, sha256(name)) else Act.failure("cancelled"))
    }
    private val frames = activity.registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { r ->
        val name = r.data?.getStringExtra(CaptureActivity.EXTRA_FILE)
        if (r.resultCode != RESULT_OK || name == null) {
            faceFiles.forEach { File(captures(), it).delete() }
            faceFiles.clear()
            finish(Act.failure("cancelled"))
        } else {
            faceFiles.add(name)
            if (faceFiles.size < faceMoves.size) nextFrame() else finish(ActResults.frames(faceMoves, faceFiles.toList()))
        }
    }
    private val permissions: ActivityResultLauncher<Array<String>> = activity.registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { grants ->
        // md-x-int-w3-shell: location asks for the all-the-time permission as a separate second request, after the foreground ones.
        if (pendingPermission == "location" && !askedBackground && locationAsk().backgroundDue()) {
            askedBackground = true
            permissions.launch(arrayOf(Manifest.permission.ACCESS_BACKGROUND_LOCATION))
        } else {
            askedBackground = false
            val allowed = if (pendingPermission == "location") locationAsk().let { it.granted(LocationAsk.FINE) || it.granted(LocationAsk.COARSE) } else grants.isEmpty() || grants.values.any { it }
            finish(ActResults.permission(pendingPermission, allowed))
        }
    }
    private val battery = activity.registerForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        finish(ActResults.permission("battery", ignoringBattery()))
    }

    /** The one door from the shell's bridge: runs the act JSON on the main thread; [done] gets the result JSON once. */
    fun run(actJson: String, done: (String) -> Unit) {
        activity.runOnUiThread { router.route(actJson, done) }
    }

    private fun finish(result: String) {
        val done = pending
        pending = null
        done?.invoke(result)
    }

    private fun captures() = File(activity.filesDir, "captures")

    private fun sha256(name: String): String = runCatching {
        "sha256:" + MessageDigest.getInstance("SHA-256").digest(File(captures(), name).readBytes()).joinToString("") { "%02x".format(it) }
    }.getOrDefault("")

    // ---- ActHandlers ----------------------------------------------------------------------------------------------------

    override fun scanQr(done: (String) -> Unit) {
        pending = done
        scan.launch(Intent(activity, ScanActivity::class.java))
    }

    override fun photo(kind: String, guide: String, front: Boolean, done: (String) -> Unit) {
        pending = done
        photoKind = kind
        photo.launch(Intent(activity, CaptureActivity::class.java).putExtra(CaptureActivity.EXTRA_FRONT, front).putExtra(CaptureActivity.EXTRA_GUIDE, guide))
    }

    override fun faceFrames(moves: List<String>, done: (String) -> Unit) {
        pending = done
        faceMoves = moves
        faceFiles.clear()
        nextFrame()
    }

    private fun nextFrame() {
        val guide = when (faceMoves[faceFiles.size]) {
            "left" -> R.string.face_move_left
            "right" -> R.string.face_move_right
            "up" -> R.string.face_move_up
            else -> R.string.face_move_blink
        }
        frames.launch(
            Intent(activity, CaptureActivity::class.java).putExtra(CaptureActivity.EXTRA_FRONT, true).putExtra(CaptureActivity.EXTRA_GUIDE, activity.getString(guide)),
        )
    }

    override fun askPermission(which: String, done: (String) -> Unit) {
        if (which == "battery") {
            if (ignoringBattery()) return done(ActResults.permission(which, true))
            pending = done
            battery.launch(Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.parse("package:${activity.packageName}")))
            return
        }
        val wanted = when (which) {
            "notifications" -> if (Build.VERSION.SDK_INT >= 33) arrayOf(Manifest.permission.POST_NOTIFICATIONS) else emptyArray()
            else -> arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION, Manifest.permission.ACTIVITY_RECOGNITION)
        }
        val missing = wanted.filter { ContextCompat.checkSelfPermission(activity, it) != PackageManager.PERMISSION_GRANTED }
        if (missing.isEmpty()) {
            // md-x-int-w3-shell: the foreground permissions are held; location still asks once for the all-the-time one (a request of its own).
            if (which == "location" && locationAsk().backgroundDue()) {
                pending = done
                pendingPermission = which
                askedBackground = true
                permissions.launch(arrayOf(Manifest.permission.ACCESS_BACKGROUND_LOCATION))
                return
            }
            return done(ActResults.permission(which, true))
        }
        pending = done
        pendingPermission = which
        askedBackground = false
        permissions.launch(missing.toTypedArray())
    }

    // md-x-int-w3-shell
    private var askedBackground = false

    private fun locationAsk() = LocationAsk(Build.VERSION.SDK_INT) { ContextCompat.checkSelfPermission(activity, it) == PackageManager.PERMISSION_GRANTED }

    private fun ignoringBattery(): Boolean = (activity.getSystemService(Context.POWER_SERVICE) as PowerManager).isIgnoringBatteryOptimizations(activity.packageName)

    override fun openMaps(lat: Double, lng: Double, label: String, done: (String) -> Unit) {
        val uri = Uri.parse("geo:$lat,$lng?q=$lat,$lng(${Uri.encode(label)})")
        done(LinkOpener.start(activity, Intent(Intent.ACTION_VIEW, uri))?.let { Act.failure(it) } ?: ActResults.opened(""","label":${Json.write(label)}"""))
    }

    override fun callOwner(number: String?, done: (String) -> Unit) {
        val n = number ?: ownerNumber("phone") ?: return done(Act.failure("no_number"))
        done(LinkOpener.start(activity, Intent(Intent.ACTION_DIAL, Uri.parse("tel:$n")))?.let { Act.failure(it) } ?: """{"ok":true,"number":${Json.write(n)}}""")
    }

    override fun whatsappOwner(number: String?, done: (String) -> Unit) {
        val n = number ?: ownerNumber("whatsapp") ?: return done(Act.failure("no_number"))
        val link = "https://wa.me/${n.removePrefix("+")}"
        done(LinkOpener.start(activity, Intent(Intent.ACTION_VIEW, Uri.parse(link)))?.let { Act.failure(it) } ?: """{"ok":true,"number":${Json.write(n)}}""")
    }

    override fun shareFile(path: String, done: (String) -> Unit) {
        val answer = Share.shareKnownFile(activity, path)
        done(if (answer.contains("\"ok\":true")) """{"ok":true,"shared":${Json.write(path)}}""" else answer)
    }

    override fun openVendorBattery(done: (String) -> Unit) {
        val first = LinkOpener.start(activity, Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        val error = if (first == null) null else LinkOpener.start(activity, Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.parse("package:${activity.packageName}")))
        done(error?.let { Act.failure(it) } ?: ActResults.opened())
    }

    /** The owner's number when the page sent none: the `me` view's `owner.<key>`, if the core gives one (digits and a leading plus). */
    private fun ownerNumber(key: String): String? {
        val me = runCatching { Json.parseObject(core()?.query("me", "{}") ?: return null) }.getOrNull() ?: return null
        val raw = (me["owner"] as? Map<*, *>)?.get(key) as? String ?: return null
        return Act.phoneNumber(raw.filter { it.isDigit() || it == '+' })
    }

    private companion object {
        const val RESULT_OK = android.app.Activity.RESULT_OK
    }
}
