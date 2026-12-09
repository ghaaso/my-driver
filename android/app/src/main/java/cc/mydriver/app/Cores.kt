package cc.mydriver.app

import uniffi.md_ffi.DriverApp
import uniffi.md_ffi.FfiException
import uniffi.md_ffi.OwnerApp
import uniffi.md_ffi.PasskeyFfi

/** The owner's core: the UniFFI OwnerApp. Strings go through unchanged. */
class OwnerCore(private val app: OwnerApp) : AppCore {
    override fun query(viewId: String, paramsJson: String): String = app.query(viewId, paramsJson)
    override fun handle(commandJson: String): String = app.handle(commandJson)
    override fun sync(): String = app.sync()

    /** True once this phone is signed up (the core answers `ok` to `sign_up` only then). */
    fun signedUp(): Boolean = app.handle("""{"cmd":"sign_up"}""").contains("\"ok\":true")

    /** Signs this phone up with the passkey; returns `{"household":..,"recovery_codes":[..]}`. */
    fun signUp(passkey: PasskeyFfi): String = app.signUp(passkey)

    /** A new invite: the text of the QR code, `mdinv1.<household>.<code>`. */
    fun invite(): String = app.invite()
}

enum class JoinResult { JOINED, WRONG_CODE, OFFLINE }

/**
 * The driver's core: the UniFFI DriverApp. The pages' `join` command (K-D2) is answered here with `DriverApp.enrol`; everything else
 * goes to the core unchanged.
 */
class DriverCore(private val app: DriverApp) : AppCore {
    override fun query(viewId: String, paramsJson: String): String = app.query(viewId, paramsJson)

    override fun handle(commandJson: String): String {
        val command = runCatching { Json.parseObject(commandJson) }.getOrNull()
        val name = listOf("cmd", "type", "name", "command").firstNotNullOfOrNull { command?.get(it) as? String }
        if (name != "join") return app.handle(commandJson)
        // A scanned QR or an opened link also sends the full invite (`mdinv1.<household>.<code>`); it is what the core can enrol with.
        val code = (command?.get("invite") as? String)?.takeIf { InviteCode.isQrPayload(it) } ?: command?.get("code") as? String ?: return JOIN_REFUSED
        return when (join(code)) {
            JoinResult.JOINED -> """{"ok":true,"effects":["join","profile"]}"""
            JoinResult.OFFLINE -> """{"ok":false,"error":"offline","effects":[]}"""
            JoinResult.WRONG_CODE -> JOIN_REFUSED
        }
    }

    override fun sync(): String = app.sync()

    /**
     * Enrols with what the driver scanned or typed. A scanned QR or opened link is the full payload (`mdinv1.<household>.<code>`);
     * typed digits are passed on as typed: md-client refuses a bare code until the server can look one up across households
     * (HANDBACK, "what is missing on the Rust side").
     */
    fun join(code: String): JoinResult = try {
        app.enrol(code.trim())
        JoinResult.JOINED
    } catch (e: FfiException) {
        if ((e.message ?: "").contains("the transport failed")) JoinResult.OFFLINE else JoinResult.WRONG_CODE
    }

    /** True once this phone is enrolled (a driver's sync answers `auth_needed` until then). */
    fun enrolled(): Boolean = !app.sync().contains("auth_needed")

    private companion object {
        const val JOIN_REFUSED = """{"ok":false,"error":"code_refused","effects":[]}"""
    }
}
