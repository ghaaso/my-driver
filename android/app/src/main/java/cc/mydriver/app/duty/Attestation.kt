package cc.mydriver.app.duty

import android.content.Context
import android.content.pm.PackageManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import cc.mydriver.app.AndroidKeyStoreKeys
import cc.mydriver.app.Json
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.spec.ECGenParameterSpec
import java.util.Base64
import uniffi.md_ffi.NetTransportFfi
import uniffi.md_ffi.NetTransportFfiException
import uniffi.md_ffi.SecureKeyStoreFfi
import uniffi.md_ffi.SecureKeyStoreFfiException

/**
 * Hardware key attestation at enrolment (INT-01). The server wants `{"nonce","chain"}` (md-server `AttestationDoc`) in the
 * enrolment request's `attestation` field: the nonce is a single-use value from `/v1/auth/nonce`, the chain is the Keystore's
 * certificate chain of the device key, made with that nonce as its attestation challenge. md-client sends `attestation: null`, so
 * the shell makes the device key with the challenge ([AttestedKeys]) and fills the field on its way out ([AttestingTransport]).
 * The server only records the result; a failed or missing attestation never stops enrolment (ARCHITECTURE F11).
 */
class AttestationDoc(val nonce: ByteArray, val chain: List<ByteArray>) {
    fun toJson(): String {
        val b64 = Base64.getEncoder()
        return Json.write(mapOf("nonce" to b64.encodeToString(nonce), "chain" to chain.map { b64.encodeToString(it) }))
    }
}

/** The attestation made for the device key and not yet sent. */
class AttestationHolder {
    @Volatile
    private var doc: AttestationDoc? = null

    fun set(d: AttestationDoc) {
        doc = d
    }

    fun peek(): AttestationDoc? = doc

    fun clear() {
        doc = null
    }
}

/** Makes the device key with an attestation challenge. */
interface DeviceKeyMaker {
    fun exists(): Boolean

    /** Makes the key and returns its certificate chain (DER), leaf first. */
    fun createAttested(challenge: ByteArray): List<ByteArray>
}

fun interface NonceSource {
    /** A fresh single-use nonce from the server; throws when it cannot be had. */
    fun fetch(): ByteArray
}

/**
 * The device key store with attestation: the first time the key is asked for, the key is made against a fresh server nonce. When
 * the nonce cannot be had the key is not made and the core is told the store is unavailable (it reports "offline" and tries again
 * later), so a key never exists without the chance of an attestation. A phone that cannot attest at all gets a plain key.
 */
class AttestedKeys(
    private val inner: SecureKeyStoreFfi,
    private val maker: DeviceKeyMaker,
    private val nonces: NonceSource,
    private val holder: AttestationHolder,
) : SecureKeyStoreFfi {
    @Synchronized
    override fun publicKey(): ByteArray {
        if (!maker.exists()) {
            val nonce = try {
                nonces.fetch()
            } catch (e: Exception) {
                throw SecureKeyStoreFfiException.Unavailable()
            }
            try {
                holder.set(AttestationDoc(nonce, maker.createAttested(nonce)))
            } catch (e: Exception) {
                // No attestation on this phone: the plain key is made below.
            }
        }
        return inner.publicKey()
    }

    override fun sign(message: ByteArray, requireUserAuth: Boolean): ByteArray = inner.sign(message, requireUserAuth)
}

/** Puts the attestation into the enrolment request (`POST /v1/enrol/driver` and `/v1/enrol/owner`); everything else passes unchanged. */
class AttestingTransport(private val inner: NetTransportFfi, private val holder: AttestationHolder) : NetTransportFfi {
    override fun send(request: ByteArray): ByteArray {
        val doc = holder.peek() ?: return inner.send(request)
        val sent = withAttestation(request, doc) ?: return inner.send(request)
        val answer = inner.send(sent) // an unreachable server throws: the attestation stays for the next try (the nonce lives 5 minutes)
        holder.clear() // any answer used or refused the nonce
        return answer
    }

    private fun withAttestation(request: ByteArray, doc: AttestationDoc): ByteArray? {
        val envelope = runCatching { Json.parseObject(String(request, Charsets.UTF_8)) }.getOrNull() ?: return null
        if (envelope["method"] != "POST" || envelope["path"] !in ENROL_PATHS) return null
        val body = runCatching { Base64.getDecoder().decode(envelope["body"] as? String ?: "") }.getOrNull() ?: return null
        val fields = runCatching { Json.parseObject(String(body, Charsets.UTF_8)) }.getOrNull() ?: return null
        val withDoc = LinkedHashMap(fields)
        withDoc["attestation"] = doc.toJson()
        val out = LinkedHashMap(envelope)
        out["body"] = Base64.getEncoder().encodeToString(Json.write(withDoc).toByteArray(Charsets.UTF_8))
        return Json.write(out).toByteArray(Charsets.UTF_8)
    }

    companion object {
        val ENROL_PATHS = setOf("/v1/enrol/driver", "/v1/enrol/owner")
    }
}

/** A nonce from the server through the shell's own transport (the K8 envelope of md-client's `fetch_nonce`). */
class ServerNonce(private val transport: NetTransportFfi) : NonceSource {
    override fun fetch(): ByteArray {
        // md-x-int-w4-signup: the server refuses every non-GET without an Idempotency-Key (ADR-004 D9, 1..=128 printable ASCII); the nonce route stores none, so a fresh random one per request is enough.
        val headers = mapOf("Idempotency-Key" to java.util.UUID.randomUUID().toString())
        val request = Json.write(mapOf("method" to "POST", "path" to "/v1/auth/nonce", "headers" to headers, "body" to Base64.getEncoder().encodeToString("{}".toByteArray())))
        val answer = try {
            Json.parseObject(String(transport.send(request.toByteArray(Charsets.UTF_8)), Charsets.UTF_8))
        } catch (e: NetTransportFfiException) {
            throw IllegalStateException("the server could not be reached")
        }
        check((answer["status"] as? Number)?.toInt() == 200) { "the server refused a nonce" }
        val body = Json.parseObject(String(Base64.getDecoder().decode(answer["body"] as? String ?: ""), Charsets.UTF_8))
        val nonce = Base64.getDecoder().decode(body["nonce"] as? String ?: throw IllegalStateException("no nonce"))
        check(nonce.size in 16..32) { "the nonce has an unexpected length" }
        return nonce
    }
}

/** The device key in the Android Keystore, made with [setAttestationChallenge][KeyGenParameterSpec.Builder.setAttestationChallenge]. */
class AndroidDeviceKeyMaker(private val context: Context) : DeviceKeyMaker {
    private val store: KeyStore = KeyStore.getInstance(AndroidKeyStoreKeys.PROVIDER).apply { load(null) }

    override fun exists(): Boolean = store.containsAlias(AndroidKeyStoreKeys.DEVICE_ALIAS)

    override fun createAttested(challenge: ByteArray): List<ByteArray> {
        val strongBox = context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)
        try {
            generate(challenge, strongBox)
        } catch (e: StrongBoxUnavailableException) {
            generate(challenge, false)
        }
        return store.getCertificateChain(AndroidKeyStoreKeys.DEVICE_ALIAS).orEmpty().map { it.encoded }
    }

    private fun generate(challenge: ByteArray, strongBox: Boolean) {
        val b = KeyGenParameterSpec.Builder(AndroidKeyStoreKeys.DEVICE_ALIAS, KeyProperties.PURPOSE_SIGN)
            .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
            .setDigests(KeyProperties.DIGEST_SHA256)
            .setAttestationChallenge(challenge)
        if (strongBox) b.setIsStrongBoxBacked(true)
        KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, AndroidKeyStoreKeys.PROVIDER).apply { initialize(b.build()) }.generateKeyPair()
    }
}
