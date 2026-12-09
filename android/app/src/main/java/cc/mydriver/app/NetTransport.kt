package cc.mydriver.app

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.util.Base64
import uniffi.md_ffi.NetTransportFfi
import uniffi.md_ffi.NetTransportFfiException

/**
 * `NetTransportFfi` over HttpURLConnection. The core hands over one K8 envelope as UTF-8 JSON
 * `{"method","path","headers","body"(base64)}` and gets `{"status","headers","body"(base64)}` back. The path is relative to the
 * built-in [baseUrl]; the core never sees or sets an address. Non-2xx answers are answers (the core reads the status); only a
 * failure to reach the server is an error ([NetTransportFfiException.Unavailable], which the core reports as "offline").
 */
class HttpNetTransport(
    private val baseUrl: String,
    private val allowCleartext: Boolean,
    private val appVersion: String,
    private val connectTimeoutMs: Int = 15_000,
    private val readTimeoutMs: Int = 60_000,
) : NetTransportFfi {

    override fun send(request: ByteArray): ByteArray {
        if (request.size > MAX_BYTES) throw NetTransportFfiException.Refused("request is too large")
        val envelope = try {
            Json.parseObject(String(request, Charsets.UTF_8))
        } catch (e: Json.ParseException) {
            throw NetTransportFfiException.Refused("request is not an envelope")
        }
        val method = envelope["method"] as? String
        if (method !in METHODS) throw NetTransportFfiException.Refused("method is not GET, POST, PUT or DELETE")
        val path = envelope["path"] as? String ?: throw NetTransportFfiException.Refused("request has no path")
        val url = try {
            Endpoints.resolve(baseUrl, path, allowCleartext)
        } catch (e: IllegalArgumentException) {
            throw NetTransportFfiException.Refused(e.message ?: "request path refused")
        }
        val headers = (envelope["headers"] as? Map<*, *>).orEmpty()
        val body = try {
            Base64.getDecoder().decode((envelope["body"] as? String).orEmpty())
        } catch (e: IllegalArgumentException) {
            throw NetTransportFfiException.Refused("request body is not base64")
        }

        val conn = url.openConnection() as HttpURLConnection
        try {
            conn.requestMethod = method
            conn.instanceFollowRedirects = false
            conn.connectTimeout = connectTimeoutMs
            conn.readTimeout = readTimeoutMs
            conn.useCaches = false
            var hasVersion = false
            for ((k, v) in headers) {
                val name = k.toString()
                if (name.lowercase() in FORBIDDEN_HEADERS || v !is String) continue
                if (name.any { it.code < 0x21 || it.code > 0x7e } || v.any { it == '\r' || it == '\n' }) continue
                if (name.equals("App-Version", ignoreCase = true)) hasVersion = true
                conn.setRequestProperty(name, v)
            }
            if (!hasVersion) conn.setRequestProperty("App-Version", appVersion)
            if (body.isNotEmpty() || method == "POST" || method == "PUT") {
                conn.doOutput = true
                conn.setFixedLengthStreamingMode(body.size)
                conn.outputStream.use { it.write(body) }
            }
            val status = conn.responseCode
            val stream = if (status >= 400) conn.errorStream else conn.inputStream
            val payload = stream?.use { readLimited(it) } ?: ByteArray(0)
            val out = LinkedHashMap<String, Any?>()
            val outHeaders = LinkedHashMap<String, String>()
            for ((name, values) in conn.headerFields) {
                if (name == null || values.isNullOrEmpty()) continue
                outHeaders[name] = values.joinToString(", ")
            }
            out["status"] = status.toLong()
            out["headers"] = outHeaders
            out["body"] = if (payload.isEmpty()) "" else Base64.getEncoder().encodeToString(payload)
            return Json.write(out).toByteArray(Charsets.UTF_8)
        } catch (e: NetTransportFfiException) {
            throw e
        } catch (e: IOException) {
            throw NetTransportFfiException.Unavailable()
        } finally {
            conn.disconnect()
        }
    }

    private fun readLimited(input: InputStream): ByteArray {
        val out = ByteArrayOutputStream()
        val buf = ByteArray(16 * 1024)
        while (true) {
            val n = input.read(buf)
            if (n < 0) break
            out.write(buf, 0, n)
            if (out.size() > MAX_BYTES) throw NetTransportFfiException.Refused("response is too large")
        }
        return out.toByteArray()
    }

    private companion object {
        const val MAX_BYTES = 48 * 1024 * 1024
        val METHODS = setOf("GET", "POST", "PUT", "DELETE")
        // Set by the platform or by the connection itself.
        val FORBIDDEN_HEADERS = setOf("host", "content-length", "connection", "transfer-encoding", "upgrade", "expect")
    }
}
