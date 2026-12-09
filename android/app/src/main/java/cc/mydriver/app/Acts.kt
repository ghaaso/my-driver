package cc.mydriver.app

/**
 * K-D3, the device acts the driver pages ask for (`MDNative.act(actJson)`), parsed and answered as JSON. The shell runs them; the
 * pages get `window.MD_actDone(id, resultJson)` later. Acts: scan_qr, photo, face_frames, ask_permission, open_maps, call_owner,
 * whatsapp_owner, share_file, open_vendor_battery.
 */
sealed class Act {
    object ScanQr : Act()
    data class Photo(val kind: String, val guide: String, val front: Boolean) : Act()
    object FaceFrames : Act()
    data class AskPermission(val which: String) : Act()
    data class OpenMaps(val lat: Double, val lng: Double, val label: String) : Act()
    data class CallOwner(val number: String?) : Act()
    data class WhatsappOwner(val number: String?) : Act()
    data class ShareFile(val path: String) : Act()
    object OpenVendorBattery : Act()
    data class Unknown(val name: String) : Act()

    companion object {
        val PERMISSIONS = setOf("notifications", "location", "battery")

        fun parse(actJson: String): Act {
            val m = runCatching { Json.parseObject(actJson) }.getOrNull() ?: return Unknown("")
            val name = listOf("act", "type", "name", "cmd").firstNotNullOfOrNull { m[it] as? String } ?: return Unknown("")
            fun str(key: String) = m[key] as? String
            fun num(key: String) = (m[key] as? Number)?.toDouble()
            return when (name) {
                "scan_qr" -> ScanQr
                "photo" -> {
                    val kind = str("kind").orEmpty().take(40)
                    Photo(kind, str("guide").orEmpty(), front = kind == "selfie" || m["front"] == true)
                }
                "face_frames" -> FaceFrames
                "ask_permission" -> str("which")?.takeIf { it in PERMISSIONS }?.let(::AskPermission) ?: Unknown(name)
                "open_maps" -> {
                    val lat = num("lat")
                    val lng = num("lng")
                    if (lat == null || lng == null || lat !in -90.0..90.0 || lng !in -180.0..180.0) Unknown(name) else OpenMaps(lat, lng, str("label").orEmpty().take(80))
                }
                "call_owner" -> CallOwner(str("number")?.let(::phoneNumber))
                "whatsapp_owner" -> WhatsappOwner(str("number")?.let(::phoneNumber))
                "share_file" -> str("path")?.let(::ShareFile) ?: Unknown(name)
                "open_vendor_battery" -> OpenVendorBattery
                else -> Unknown(name)
            }
        }

        /** Digits with an optional leading plus, 5 to 16 characters; null for anything else. */
        fun phoneNumber(text: String): String? = text.trim().takeIf { it.matches(Regex("\\+?[0-9]{5,16}")) }

        fun failure(error: String): String = """{"ok":false,"error":${Json.write(error)}}"""
        fun allowed(which: String, allowed: Boolean): String = """{"ok":true,"which":${Json.write(which)},"allowed":$allowed}"""
    }
}
