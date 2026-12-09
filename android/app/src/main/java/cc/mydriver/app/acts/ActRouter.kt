package cc.mydriver.app.acts

import cc.mydriver.app.Act
import cc.mydriver.app.Json
import cc.mydriver.app.Role

/** What each K-D3 act does on the phone. Every method answers once, later or at once, through [done] with the result JSON. */
interface ActHandlers {
    fun scanQr(done: (String) -> Unit)
    fun photo(kind: String, guide: String, front: Boolean, done: (String) -> Unit)
    fun faceFrames(moves: List<String>, done: (String) -> Unit)
    fun askPermission(which: String, done: (String) -> Unit)
    fun openMaps(lat: Double, lng: Double, label: String, done: (String) -> Unit)
    fun callOwner(number: String?, done: (String) -> Unit)
    fun whatsappOwner(number: String?, done: (String) -> Unit)
    fun shareFile(path: String, done: (String) -> Unit)
    fun openVendorBattery(done: (String) -> Unit)
}

/**
 * K-D3 (DRIVER-UI section 5): turns the page's act JSON into one call of [ActHandlers]. Unknown names and malformed arguments are
 * answered `unknown_act`; the acts that put a screen in front of the driver (scan, photo, face frames, permission) run one at a
 * time (`busy`). Only the scan and the share also work for an owner's phone; the rest are the driver pages' (`not_for_this_role`).
 */
class ActRouter(private val handlers: ActHandlers, private val role: () -> Role?) {
    private var interactive = false

    fun route(actJson: String, done: (String) -> Unit) {
        val act = Act.parse(actJson)
        if (act is Act.Unknown) return done(Act.failure("unknown_act"))
        if (role() != Role.DRIVER && act !is Act.ScanQr && act !is Act.ShareFile) return done(Act.failure("not_for_this_role"))
        val screen = act is Act.ScanQr || act is Act.Photo || act is Act.FaceFrames || act is Act.AskPermission
        var finish = done
        if (screen) {
            if (interactive) return done(Act.failure("busy"))
            interactive = true
            finish = { result ->
                interactive = false
                done(result)
            }
        }
        try {
            dispatch(act, actJson, finish)
        } catch (e: Exception) {
            finish(Act.failure("fault"))
        }
    }

    private fun dispatch(act: Act, actJson: String, done: (String) -> Unit) {
        when (act) {
            is Act.ScanQr -> handlers.scanQr(done)
            is Act.Photo -> handlers.photo(act.kind, act.guide, act.front, done)
            is Act.FaceFrames -> handlers.faceFrames(FaceMoves.parse(actJson), done)
            is Act.AskPermission -> handlers.askPermission(act.which, done)
            is Act.OpenMaps -> handlers.openMaps(act.lat, act.lng, act.label, done)
            is Act.CallOwner -> handlers.callOwner(act.number, done)
            is Act.WhatsappOwner -> handlers.whatsappOwner(act.number, done)
            is Act.ShareFile -> handlers.shareFile(act.path, done)
            is Act.OpenVendorBattery -> handlers.openVendorBattery(done)
            is Act.Unknown -> done(Act.failure("unknown_act"))
        }
    }
}

/** The head movements the face check asks for, one front-camera frame each. */
object FaceMoves {
    val KNOWN = listOf("left", "right", "up", "blink")
    const val MAX = 6

    /** The page's `moves` list kept to the known names (at most [MAX]); with none given, three frames: left, right, up. */
    fun parse(actJson: String): List<String> {
        val given = (runCatching { Json.parseObject(actJson)["moves"] }.getOrNull() as? List<*>)
            ?.mapNotNull { (it as? String)?.takeIf { m -> m in KNOWN } }
            .orEmpty()
        return (given.ifEmpty { KNOWN.take(3) }).take(MAX)
    }
}

/** The result JSON of the acts, in the shapes the driver pages read (the stub's samples: prototype/driver-ui/data/ffi-stub.js). */
object ActResults {
    fun scan(payload: String): String = """{"ok":true,"text":${Json.write(payload)},"code":${Json.write(payload.substringAfterLast('.'))}}"""

    fun photo(kind: String, name: String, bytes: Long, hash: String): String =
        """{"ok":true,"kind":${Json.write(kind)},"uri":${Json.write("captures/$name")},"file":${Json.write(name)},"bytes":$bytes,"mime":"image/jpeg","hash":${Json.write(hash)}}"""

    fun frames(moves: List<String>, names: List<String>): String =
        """{"ok":true,"moves":${Json.write(moves)},"frames":${names.size},"files":${Json.write(names.map { "captures/$it" })}}"""

    /** `granted` is what join.js reads, `allowed` what duty.js reads. */
    fun permission(which: String, allowed: Boolean): String = """{"ok":true,"which":${Json.write(which)},"granted":$allowed,"allowed":$allowed}"""

    fun opened(extra: String = ""): String = """{"ok":true,"opened":true$extra}"""
}
