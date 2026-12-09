package cc.mydriver.app

import java.io.ByteArrayOutputStream
import java.security.KeyFactory
import java.security.interfaces.ECPublicKey
import java.security.spec.X509EncodedKeySpec
import java.util.Base64

/**
 * The byte formats between Android and md-server. Android's Keystore and Credential Manager return an ECDSA signature as ASN.1 DER
 * (`SEQUENCE { INTEGER r, INTEGER s }`); md-server verifies the raw 64-byte `r || s` (`Signature::from_slice`, and the
 * PasskeyPolicy of the owner passkey). Public keys go as SEC1 points.
 */
object Ecdsa {
    private const val SCALAR = 32

    class FormatException(message: String) : IllegalArgumentException(message)

    /** DER `SEQUENCE { INTEGER r, INTEGER s }` of a P-256 signature to the raw 64 bytes `r || s` (each left-padded to 32 bytes). */
    fun derToRaw(der: ByteArray): ByteArray {
        var i = 0
        fun byte(): Int {
            if (i >= der.size) throw FormatException("DER signature is cut short")
            return der[i++].toInt() and 0xff
        }
        fun length(): Int {
            val first = byte()
            if (first < 0x80) return first
            val n = first and 0x7f
            if (n !in 1..2) throw FormatException("DER length form is not supported")
            var len = 0
            repeat(n) { len = (len shl 8) or byte() }
            return len
        }
        fun integer(): ByteArray {
            if (byte() != 0x02) throw FormatException("DER INTEGER expected")
            val len = length()
            if (len < 1 || i + len > der.size) throw FormatException("DER INTEGER length is wrong")
            var v = der.copyOfRange(i, i + len)
            i += len
            if (v[0].toInt() < 0) throw FormatException("DER INTEGER is negative")
            while (v.size > 1 && v[0].toInt() == 0) v = v.copyOfRange(1, v.size)
            if (v.size > SCALAR) throw FormatException("DER INTEGER is longer than 32 bytes")
            return ByteArray(SCALAR - v.size) + v
        }
        if (byte() != 0x30) throw FormatException("DER SEQUENCE expected")
        val total = length()
        if (i + total != der.size) throw FormatException("DER SEQUENCE length is wrong")
        val r = integer()
        val s = integer()
        if (i != der.size) throw FormatException("trailing bytes after the DER signature")
        return r + s
    }

    /** The inverse of [derToRaw] (used by the software passkey's tests and by nothing on the wire). */
    fun rawToDer(raw: ByteArray): ByteArray {
        if (raw.size != 2 * SCALAR) throw FormatException("a raw signature is 64 bytes")
        fun integer(from: Int): ByteArray {
            var v = raw.copyOfRange(from, from + SCALAR)
            while (v.size > 1 && v[0].toInt() == 0) v = v.copyOfRange(1, v.size)
            return if (v[0].toInt() < 0) byteArrayOf(0) + v else v
        }
        val r = integer(0)
        val s = integer(SCALAR)
        val body = ByteArrayOutputStream()
        body.write(0x02); body.write(r.size); body.write(r)
        body.write(0x02); body.write(s.size); body.write(s)
        val b = body.toByteArray()
        val out = ByteArrayOutputStream()
        out.write(0x30)
        if (b.size >= 0x80) { out.write(0x81) }
        out.write(b.size)
        out.write(b)
        return out.toByteArray()
    }

    /** The SEC1 uncompressed point `04 || x || y` of a P-256 public key (65 bytes). */
    fun sec1(key: ECPublicKey): ByteArray {
        fun fixed(v: java.math.BigInteger): ByteArray {
            val raw = v.toByteArray().let { if (it.size > SCALAR && it[0].toInt() == 0) it.copyOfRange(1, it.size) else it }
            if (raw.size > SCALAR) throw FormatException("coordinate is longer than 32 bytes")
            return ByteArray(SCALAR - raw.size) + raw
        }
        return byteArrayOf(4) + fixed(key.w.affineX) + fixed(key.w.affineY)
    }

    /** The SEC1 point of an X.509 SubjectPublicKeyInfo (what WebAuthn's `getPublicKey()` returns). */
    fun sec1FromSpki(spki: ByteArray): ByteArray = sec1(KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(spki)) as ECPublicKey)

    /** The SEC1 point of a COSE_Key map (EC2, P-256): labels -2 (x) and -3 (y). */
    fun sec1FromCose(cose: ByteArray): ByteArray {
        val map = Cbor(cose).read() as? Map<*, *> ?: throw FormatException("COSE key is not a map")
        val x = map[-2L] as? ByteArray
        val y = map[-3L] as? ByteArray
        if (x == null || y == null || x.size != SCALAR || y.size != SCALAR) throw FormatException("COSE key has no P-256 x and y")
        return byteArrayOf(4) + x + y
    }

    /** The credential id and the SEC1 public key out of a WebAuthn attestation object (CBOR `{"authData": ..}`). */
    fun credentialFromAttestation(attestationObject: ByteArray): Pair<ByteArray, ByteArray> {
        val map = Cbor(attestationObject).read() as? Map<*, *> ?: throw FormatException("attestation object is not a map")
        val auth = map["authData"] as? ByteArray ?: throw FormatException("attestation object has no authData")
        return credentialFromAuthData(auth)
    }

    fun credentialFromAuthData(auth: ByteArray): Pair<ByteArray, ByteArray> {
        // rpIdHash (32), flags (1), counter (4), aaguid (16), credential id length (2), credential id, COSE key.
        if (auth.size < 55 || (auth[32].toInt() and 0x40) == 0) throw FormatException("authenticator data has no attested credential")
        val len = ((auth[53].toInt() and 0xff) shl 8) or (auth[54].toInt() and 0xff)
        if (len < 1 || 55 + len >= auth.size) throw FormatException("credential id length is wrong")
        val id = auth.copyOfRange(55, 55 + len)
        return id to sec1FromCose(auth.copyOfRange(55 + len, auth.size))
    }

    fun b64url(bytes: ByteArray): String = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)

    fun fromB64url(text: String): ByteArray = Base64.getUrlDecoder().decode(text)
}

/** A minimal CBOR reader: unsigned and negative integers, byte and text strings, arrays and maps (enough for a COSE key and an attestation object). */
class Cbor(private val b: ByteArray) {
    private var i = 0

    fun read(): Any? {
        val (major, arg) = head()
        return when (major) {
            0 -> arg
            1 -> -1L - arg
            2 -> take(arg)
            3 -> String(take(arg), Charsets.UTF_8)
            4 -> List(count(arg)) { read() }
            5 -> LinkedHashMap<Any?, Any?>().also { m -> repeat(count(arg)) { val k = read(); m[k] = read() } }
            else -> throw Ecdsa.FormatException("CBOR major type $major is not supported")
        }
    }

    private fun count(arg: Long): Int {
        if (arg < 0 || arg > 1024) throw Ecdsa.FormatException("CBOR item count is too large")
        return arg.toInt()
    }

    private fun take(n: Long): ByteArray {
        if (n < 0 || i + n > b.size) throw Ecdsa.FormatException("CBOR string is cut short")
        return b.copyOfRange(i, i + n.toInt()).also { i += n.toInt() }
    }

    private fun head(): Pair<Int, Long> {
        if (i >= b.size) throw Ecdsa.FormatException("CBOR is cut short")
        val first = b[i++].toInt() and 0xff
        val major = first shr 5
        val info = first and 0x1f
        val arg: Long = when {
            info < 24 -> info.toLong()
            info == 24 -> take(1)[0].toLong() and 0xff
            info == 25 -> take(2).fold(0L) { a, x -> (a shl 8) or (x.toLong() and 0xff) }
            info == 26 -> take(4).fold(0L) { a, x -> (a shl 8) or (x.toLong() and 0xff) }
            else -> throw Ecdsa.FormatException("CBOR argument form is not supported")
        }
        return major to arg
    }
}
