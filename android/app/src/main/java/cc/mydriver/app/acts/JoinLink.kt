package cc.mydriver.app.acts

import cc.mydriver.app.AppCore
import cc.mydriver.app.InviteCode
import cc.mydriver.app.Json

/**
 * The invite link `https://mydriver.cc/join/<code>` (an App Link; LauncherActivity keeps the payload `mdinv1.<household>.<code>`).
 * The driver pages open `join` with the code filled from `?code=<digits>` (prototype/driver-ui/js/shell.js `launchPage`), so the
 * link's digits go on the page's address; the full payload, which the core needs to enrol, is added to the page's `join` command
 * by [JoinLinkCore] when the digits are the link's own.
 */
class JoinLink(@Volatile var payload: String? = null) {
    /** The digits a driver would type for [payload], or null. */
    fun digits(): String? = payload?.let { digitsOf(it) }

    /** What follows `.../index.html` for a page that should open `join` with the link's code filled, or "". */
    fun query(): String = digits()?.let { "?code=$it" } ?: ""

    fun clear() {
        payload = null
    }

    companion object {
        fun digitsOf(payload: String): String? = InviteCode.codeOf(payload).takeIf { it.isNotEmpty() && it.all { c -> c in '0'..'9' } }
    }
}

/**
 * Wraps the core of the driver's page so that a `join` command that carries only the link's digits also carries the link's full
 * payload (`invite`), and forgets the link once the join took. Every other call goes to [inner] unchanged.
 */
class JoinLinkCore(private val inner: AppCore, private val link: JoinLink) : AppCore {
    override fun query(viewId: String, paramsJson: String): String = inner.query(viewId, paramsJson)

    override fun sync(): String = inner.sync()

    override fun handle(commandJson: String): String {
        val command = runCatching { Json.parseObject(commandJson) }.getOrNull()
        val name = listOf("cmd", "type", "name", "command").firstNotNullOfOrNull { command?.get(it) as? String }
        if (command == null || name != "join") return inner.handle(commandJson)
        val payload = link.payload
        val typed = (command["code"] as? String)?.filter { it.isDigit() }
        val withInvite = if (payload != null && command["invite"] == null && typed != null && typed == link.digits()) {
            Json.write(command + ("invite" to payload))
        } else {
            commandJson
        }
        val answer = inner.handle(withInvite)
        if (answer.contains("\"ok\":true")) link.clear()
        return answer
    }
}
