package cc.mydriver.app.duty

import android.os.Build
import cc.mydriver.app.KeyValue
import java.io.File

/**
 * A root, hook or emulator signal (INT-15). Always soft: it is written as evidence and shown to the employer next to the day,
 * never a hard flag and never a reason to refuse anything. [kind] 0 root, 1 hook, 2 emulator (md-integrity's
 * `DeviceIntegritySignal`); [layer] 0 Java, 1 native.
 */
data class IntegritySignal(val kind: Int, val layer: Int) {
    val soft: Boolean get() = true

    companion object {
        const val ROOT = 0
        const val HOOK = 1
        const val EMULATOR = 2
        const val JAVA = 0
        const val NATIVE = 1
    }
}

/** What the probe may look at; the app's implementation reads the phone, the tests give a made-up one. */
interface ProbeEnv {
    fun fileExists(path: String): Boolean
    fun build(field: String): String
    fun classLoads(name: String): Boolean

    /** The text of /proc/self/maps (the native libraries loaded into this process). */
    fun mapsText(): String

    /** The text of a stack trace taken in this process. */
    fun stackText(): String
}

object IntegrityProbe {
    val SU_PATHS = listOf("/system/bin/su", "/system/xbin/su", "/sbin/su", "/system/sbin/su", "/vendor/bin/su", "/su/bin/su", "/data/local/bin/su", "/data/local/xbin/su", "/system/app/Superuser.apk", "/sbin/.magisk", "/data/adb/magisk")
    val HOOK_CLASSES = listOf("de.robv.android.xposed.XposedBridge", "org.lsposed.lspd.core.Main")
    val HOOK_MAPS = listOf("frida", "gum-js-loop", "gmain", "libxposed", "liblspd", "substrate")
    val HOOK_STACK = listOf("de.robv.android.xposed", "com.saurik.substrate", "org.lsposed")
    val EMULATOR_HARDWARE = listOf("goldfish", "ranchu", "vbox86", "nox")

    fun run(env: ProbeEnv): List<IntegritySignal> {
        val found = LinkedHashSet<IntegritySignal>()
        if (env.build("TAGS").contains("test-keys") || SU_PATHS.any { env.fileExists(it) }) found.add(IntegritySignal(IntegritySignal.ROOT, IntegritySignal.JAVA))
        val maps = env.mapsText().lowercase()
        if (HOOK_CLASSES.any { env.classLoads(it) } || HOOK_STACK.any { env.stackText().contains(it) }) found.add(IntegritySignal(IntegritySignal.HOOK, IntegritySignal.JAVA))
        if (HOOK_MAPS.any { maps.contains(it) }) found.add(IntegritySignal(IntegritySignal.HOOK, IntegritySignal.NATIVE))
        val fingerprint = env.build("FINGERPRINT")
        val hardware = env.build("HARDWARE").lowercase()
        val model = env.build("MODEL")
        if (fingerprint.startsWith("generic") || fingerprint.contains("emulator") || model.contains("Emulator") || model.startsWith("Android SDK built for") ||
            env.build("PRODUCT").startsWith("sdk") || EMULATOR_HARDWARE.any { hardware.contains(it) } || env.build("MANUFACTURER").contains("Genymotion")
        ) found.add(IntegritySignal(IntegritySignal.EMULATOR, IntegritySignal.JAVA))
        return found.toList()
    }
}

class AndroidProbeEnv : ProbeEnv {
    override fun fileExists(path: String): Boolean = runCatching { File(path).exists() }.getOrDefault(false)

    override fun build(field: String): String = when (field) {
        "TAGS" -> Build.TAGS
        "FINGERPRINT" -> Build.FINGERPRINT
        "HARDWARE" -> Build.HARDWARE
        "MODEL" -> Build.MODEL
        "PRODUCT" -> Build.PRODUCT
        "MANUFACTURER" -> Build.MANUFACTURER
        else -> ""
    }.orEmpty()

    override fun classLoads(name: String): Boolean = try {
        Class.forName(name, false, javaClass.classLoader)
        true
    } catch (e: Throwable) {
        false
    }

    override fun mapsText(): String = runCatching { File("/proc/self/maps").readText() }.getOrDefault("")

    override fun stackText(): String = runCatching { throw Exception("probe") }.exceptionOrNull()?.stackTrace?.joinToString("\n") { it.className }.orEmpty()
}

/** Reports each signal once per install (the signals found are remembered once the core has taken them). */
class IntegrityReporter(private val env: ProbeEnv, private val sink: RecordSink, private val memory: KeyValue, private val nowMs: () -> Long = System::currentTimeMillis) {
    /** Runs the probe and sends the signals not yet reported; returns the signals found. */
    fun reportOnce(): List<IntegritySignal> {
        val signals = IntegrityProbe.run(env)
        val done = (memory.get(KEY) ?: "").split(',').filter { it.isNotEmpty() }.toMutableSet()
        var changed = false
        for (s in signals) {
            val id = "${s.kind}.${s.layer}"
            if (id in done) continue
            if (sink.integritySignal(s.kind, s.layer, nowMs())) {
                done.add(id)
                changed = true
            }
        }
        if (changed) memory.put(KEY, done.sorted().joinToString(","))
        return signals
    }

    companion object {
        const val KEY = "duty.integrity.reported"
    }
}
