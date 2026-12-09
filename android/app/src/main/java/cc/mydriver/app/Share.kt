package cc.mydriver.app

import android.content.Context
import android.content.Intent
import androidx.core.content.FileProvider
import java.io.File
import java.util.Base64

/** The Blob export of a page, and any file the driver pages ask to share, handed to Android's share sheet. */
object Share {
    private const val MAX_BYTES = 24 * 1024 * 1024

    /** A file name that is safe to create: letters, digits, dot, dash, underscore; no path; never empty. */
    fun safeName(name: String): String {
        val cleaned = name.substringAfterLast('/').substringAfterLast('\\').map { if (it.isLetterOrDigit() && it.code < 128 || it in "._-") it else '_' }.joinToString("")
        val trimmed = cleaned.trimStart('.').take(80)
        return trimmed.ifEmpty { "my-driver-export" }
    }

    /** Writes the export under the cache's `exports` folder and opens the share sheet. Returns a short result JSON. */
    fun exportBlob(context: Context, name: String, mime: String, base64: String): String {
        val bytes = try {
            Base64.getDecoder().decode(base64)
        } catch (e: IllegalArgumentException) {
            return """{"ok":false,"error":"bad_data"}"""
        }
        if (bytes.size > MAX_BYTES) return """{"ok":false,"error":"too_large"}"""
        val dir = File(context.cacheDir, "exports").apply { mkdirs() }
        val file = File(dir, safeName(name))
        file.writeBytes(bytes)
        return open(context, file, mime.takeIf { it.matches(Regex("[A-Za-z0-9.+-]+/[A-Za-z0-9.+-]+")) } ?: "application/octet-stream")
    }

    /** Shares a file the app made (`exports/<name>` in the cache or `captures/<name>` in the private files). */
    fun shareKnownFile(context: Context, path: String): String {
        val (folder, name) = path.split('/', limit = 2).let { if (it.size == 2) it[0] to it[1] else return """{"ok":false,"error":"bad_path"}""" }
        val base = when (folder) {
            "exports" -> File(context.cacheDir, "exports")
            "captures" -> File(context.filesDir, "captures")
            else -> return """{"ok":false,"error":"bad_path"}"""
        }
        if (name != safeName(name) && !name.matches(Regex("[A-Za-z0-9._-]{1,80}"))) return """{"ok":false,"error":"bad_path"}"""
        val file = File(base, name)
        if (!file.isFile) return """{"ok":false,"error":"missing"}"""
        val mime = if (name.endsWith(".jpg")) "image/jpeg" else "application/octet-stream"
        return open(context, file, mime)
    }

    private fun open(context: Context, file: File, mime: String): String {
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.files", file)
        val send = Intent(Intent.ACTION_SEND).setType(mime).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val chooser = Intent.createChooser(send, context.getString(R.string.export_share)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(chooser)
        return """{"ok":true,"name":${Json.write(file.name)}}"""
    }
}
