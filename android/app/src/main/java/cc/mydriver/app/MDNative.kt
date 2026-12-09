package cc.mydriver.app

import android.webkit.JavascriptInterface

/** What the pages' bridge calls: K1 (query), K2 (handle) and K3 (sync) as JSON text. The real one is [OwnerCore] or [DriverCore]. */
interface AppCore {
    fun query(viewId: String, paramsJson: String): String
    fun handle(commandJson: String): String
    fun sync(): String
}

/** md-x-int-w3-shell: what the bridge reads of the stored map packs (the real one is `w3.UniffiPackReader` over md-ffi's MapPacks). */
interface PackReader {
    fun tile(key: String): ByteArray?
    fun search(prefix: String, limit: Int): String
    fun reverse(latE7: Int, lonE7: Int): String
}

/** The reader of the chosen role's packs, set by the shell at start; a bridge asks it on every call. */
object PackReaders {
    @Volatile
    var source: () -> PackReader? = { null }

    fun reader(): PackReader? = source()
}

/** What the bridge needs from the screen that hosts the page. */
interface BridgeHost {
    /** Called after every `handle`, with the command and the core's answer (the app syncs after a successful write). */
    fun afterHandle(commandJson: String, answerJson: String)

    /** K-D3: runs the device act [actJson] for the page and calls [done] once, later, with the result JSON. */
    fun act(actJson: String, done: (String) -> Unit)

    /** The Blob export of a page, handed to the share sheet. Returns a short result JSON. */
    fun share(name: String, mime: String, base64: String): String

    /** The invite code a link or the role screen left for this page, or "". */
    fun pendingInvite(): String

    /** Delivers the result of a device act to the page (`window.MD_actDone(id, resultJson)`). */
    fun deliver(id: String, resultJson: String)
}

/**
 * `window.MDNative` (contract K9). `query` and `handle` take and return the K1 and K2 strings unchanged: the bridge adds nothing
 * and removes nothing between the page and the core. Every method answers on the thread the WebView calls it from (a background
 * thread), so a slow call never blocks the screen.
 *
 * `act` (K-D3) is the one asynchronous door, for what needs the user or the camera: it returns an id at once and the result comes
 * back through `window.MD_actDone(id, resultJson)`.
 */
class MDNativeBridge(
    private val core: AppCore,
    private val host: BridgeHost,
    // md-x-int-w3-shell: the offline map packs the pages read (prototype/owner-ui/js/tiles.js); null reader = no packs, the pages keep their sketches.
    private val packs: () -> PackReader? = { PackReaders.reader() },
) {
    private var nextAct = 0L

    @JavascriptInterface
    fun query(viewId: String, paramsJson: String): String = try {
        core.query(viewId, paramsJson)
    } catch (e: Exception) {
        FAULT_VIEW
    }

    @JavascriptInterface
    fun handle(commandJson: String): String {
        val answer = try {
            core.handle(commandJson)
        } catch (e: Exception) {
            FAULT_COMMAND
        }
        try {
            host.afterHandle(commandJson, answer)
        } catch (e: Exception) {
            // The page's answer does not depend on what the host does afterwards.
        }
        return answer
    }

    @JavascriptInterface
    fun sync(): String = try {
        core.sync()
    } catch (e: Exception) {
        FAULT_SYNC
    }

    /** K-D3: starts a device act; returns its id. */
    @JavascriptInterface
    fun act(actJson: String): String {
        val id = synchronized(this) { "act-${++nextAct}" }
        try {
            host.act(actJson) { result -> host.deliver(id, result) }
        } catch (e: Exception) {
            host.deliver(id, """{"ok":false,"error":"fault"}""")
        }
        return id
    }

    /** The page's Blob export, handed to the share sheet (called by the shell's own script, see [ExportHook]). */
    @JavascriptInterface
    fun shareFile(name: String, mime: String, base64: String): String = try {
        host.share(name, mime, base64)
    } catch (e: Exception) {
        """{"ok":false,"error":"fault"}"""
    }

    @JavascriptInterface
    fun pendingInvite(): String = host.pendingInvite()

    // ---- md-x-int-w3-shell: the offline map packs (md-ffi's MapPacks); an empty answer means "the phone holds nothing" ----------

    /** The bytes of one road tile (`<level>_<row>_<col>`) as base64 text, or "". */
    @JavascriptInterface
    fun packTile(key: String): String = try {
        packs()?.tile(key)?.let { java.util.Base64.getEncoder().encodeToString(it) } ?: ""
    } catch (e: Exception) {
        ""
    }

    /** Places and roads whose name starts with [prefix], at most [n], as JSON text (an array), or "". */
    @JavascriptInterface
    fun packSearch(prefix: String, n: Int): String = try {
        packs()?.search(prefix, n) ?: ""
    } catch (e: Exception) {
        ""
    }

    /** The nearest road and place to a point (degrees times 10^7) as JSON text `{road, place}`, or "". */
    @JavascriptInterface
    fun packReverse(latE7: Int, lonE7: Int): String = try {
        packs()?.reverse(latE7, lonE7) ?: ""
    } catch (e: Exception) {
        ""
    }

    companion object {
        const val FAULT_VIEW = """{"error":"fault"}"""
        const val FAULT_COMMAND = """{"ok":false,"error":"fault","effects":[]}"""
        const val FAULT_SYNC = """{"ok":false,"error":"fault"}"""
        const val NAME = "MDNative"
    }
}
