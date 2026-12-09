package cc.mydriver.app

/**
 * The invite code the driver types. The user's ruling (2026-12-09): 8 digits, shown and typed as 4 + 4. [CODE_LENGTH] is the one
 * place that says how many; the groups follow from it.
 */
object InviteCode {
    const val CODE_LENGTH = 8
    const val GROUP_SIZE = 4

    /** The text of the QR code starts with this (md-identity's QR prefix); the code is the last dot-separated part. */
    const val QR_PREFIX = "mdinv1."

    /** "47192058" shown as "4719 2058". */
    fun display(code: String): String = code.chunked(GROUP_SIZE).joinToString(" ")

    /** What the driver typed or pasted, reduced to its digits; null when it is not exactly [CODE_LENGTH] digits. */
    fun typed(text: String): String? {
        val digits = text.filter { it.isDigit() }
        return digits.takeIf { it.length == CODE_LENGTH && digits.all { c -> c in '0'..'9' } }
    }

    fun isQrPayload(text: String): Boolean = text.startsWith(QR_PREFIX) && text.count { it == '.' } == 2

    /** The part of a scanned payload or link a driver would type (its last dot-separated part). */
    fun codeOf(payload: String): String = payload.substringAfterLast('.')

    /** The invite code inside an opened link `https://mydriver.cc/join/<payload>`, or null when the link is not one. */
    fun fromLink(host: String?, path: String?): String? {
        if (host != Endpoints.JOIN_HOST || path == null || !path.startsWith(Endpoints.JOIN_PATH_PREFIX)) return null
        val payload = path.removePrefix(Endpoints.JOIN_PATH_PREFIX)
        return payload.takeIf { isQrPayload(it) && it.length <= 128 }
    }
}
