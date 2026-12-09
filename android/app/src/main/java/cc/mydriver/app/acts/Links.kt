package cc.mydriver.app.acts

import java.net.URI

/** The system intent a link of a page turns into: the action name and the data URI (checked, never taken from the page unchecked). */
data class LinkTarget(val action: String, val uri: String)

/**
 * The links a page may open outside the app (the owner's Call, WhatsApp and Directions, the driver's call and maps): `tel:` goes to
 * the dialer (never dials by itself), `https://wa.me/<number>` and `geo:` and Google Maps links to the apps that handle them. Any
 * other address is not a link the shell opens (the WebView never leaves the app's own pages).
 */
object Links {
    const val ACTION_DIAL = "android.intent.action.DIAL"
    const val ACTION_VIEW = "android.intent.action.VIEW"

    private const val MAX_LENGTH = 400
    private val PHONE = Regex("\\+?[0-9]{3,16}")
    private val WA_PATH = Regex("/[0-9]{5,16}")

    fun classify(url: String): LinkTarget? {
        if (url.length > MAX_LENGTH || url.any { it.isISOControl() || it == ' ' && !url.startsWith("tel:") }) return null
        return when {
            url.startsWith("tel:") -> tel(url.removePrefix("tel:"))
            url.startsWith("geo:") -> geo(url)
            url.startsWith("google.navigation:") -> url.takeIf { it.removePrefix("google.navigation:").startsWith("q=") }?.let { LinkTarget(ACTION_VIEW, it) }
            url.startsWith("https://") -> web(url)
            else -> null
        }
    }

    private fun tel(body: String): LinkTarget? {
        val number = body.filter { it.isDigit() || it == '+' }
        if (body.any { !(it.isDigit() || it in "+ ()-") }) return null
        return number.takeIf { PHONE.matches(it) }?.let { LinkTarget(ACTION_DIAL, "tel:$it") }
    }

    private fun geo(url: String): LinkTarget? {
        val point = url.removePrefix("geo:").substringBefore('?').split(',')
        if (point.size != 2) return null
        val lat = point[0].toDoubleOrNull() ?: return null
        val lng = point[1].toDoubleOrNull() ?: return null
        return if (lat in -90.0..90.0 && lng in -180.0..180.0) LinkTarget(ACTION_VIEW, url) else null
    }

    private fun web(url: String): LinkTarget? {
        val uri = try {
            URI(url)
        } catch (e: java.net.URISyntaxException) {
            return null
        }
        val host = uri.host?.lowercase() ?: return null
        val path = uri.rawPath.orEmpty()
        val ok = when (host) {
            "wa.me" -> WA_PATH.matches(path)
            "maps.google.com", "maps.app.goo.gl" -> true
            "www.google.com", "google.com" -> path == "/maps" || path.startsWith("/maps/")
            else -> false
        }
        return if (ok && uri.userInfo == null && uri.port == -1) LinkTarget(ACTION_VIEW, url) else null
    }
}
