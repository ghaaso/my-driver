package cc.mydriver.app

import java.net.URI
import java.net.URL

/**
 * Where the app talks to. The server address is built into the app (the user never types one): release is the permanent
 * tunnel `https://api.mydriver.cc`, debug is the emulator's address for this PC. Cleartext HTTP is allowed for the debug
 * address only, here and in `src/debug/res/xml/network_security_config.xml`.
 */
object Endpoints {
    const val RELEASE_BASE_URL = "https://api.mydriver.cc"
    const val DEBUG_BASE_URL = "http://10.0.2.2:18080"

    /** The relying party of the owner's passkey (md-server's MD_PASSKEY_RP_ID default). */
    const val RP_ID = "mydriver.cc"

    /** The host of the app's own pages (WebViewAssetLoader). */
    const val ASSET_HOST = "appassets.androidplatform.net"

    /** The link a driver can open to join (App Links); the last path part is the invite code (`mdinv1.<household>.<code>`). */
    const val JOIN_HOST = "mydriver.cc"
    const val JOIN_PATH_PREFIX = "/join/"

    fun baseUrlFor(debugBuild: Boolean): String = if (debugBuild) DEBUG_BASE_URL else RELEASE_BASE_URL

    /** The base URL of this build. */
    val baseUrl: String get() = BuildConfig.BASE_URL

    /**
     * The URL of a request path under [base]. [path] is always relative to the server (K8): it must start with one `/`, hold no
     * scheme, authority, control character or space, so a request can never leave the built-in server. Cleartext `http` is
     * accepted only when [allowCleartext] is true (the debug build).
     */
    fun resolve(base: String, path: String, allowCleartext: Boolean): URL {
        val b = URI(base)
        val scheme = b.scheme?.lowercase()
        require(scheme == "https" || (scheme == "http" && allowCleartext)) { "cleartext is not allowed" }
        require(path.startsWith("/") && !path.startsWith("//")) { "the request path must be relative to the server" }
        require(path.none { it.code < 0x21 || it.code == 0x7f || it == '\\' }) { "the request path has a forbidden character" }
        val root = base.trimEnd('/')
        return URI(root + path).also { require(it.host == b.host && it.scheme == b.scheme && it.port == b.port) { "the request path changes the host" } }.toURL()
    }
}
