package cc.mydriver.app

import uniffi.md_ffi.FfiPasskeyAssertion
import uniffi.md_ffi.PasskeyFfiException

/**
 * The WebAuthn JSON that Credential Manager takes and returns, built and read without Android classes so the tests can run it.
 *
 * md-server wants an assertion (`webauthn.get`) over its nonce, so sign-up is two Credential Manager calls on the owner's screen:
 * `create` makes the passkey for `mydriver.cc` (a one-time key and its public key), then `get` signs the server's nonce with it.
 * The signature comes back as DER; [Ecdsa.derToRaw] turns it into the raw 64-byte `r || s` of `PasskeyFfi`.
 */
object WebAuthn {
    private const val TIMEOUT_MS = 1_800_000L

    /** `PublicKeyCredentialCreationOptions` for a discoverable ES256 platform passkey; [challenge] is any fresh random bytes. */
    fun createRequest(rpId: String, challenge: ByteArray, userId: ByteArray): String = Json.write(
        linkedMapOf(
            "challenge" to Ecdsa.b64url(challenge),
            "rp" to linkedMapOf("name" to "My Driver", "id" to rpId),
            "user" to linkedMapOf("id" to Ecdsa.b64url(userId), "name" to "My Driver owner", "displayName" to "My Driver owner"),
            "pubKeyCredParams" to listOf(linkedMapOf("type" to "public-key", "alg" to -7L)),
            "authenticatorSelection" to linkedMapOf("authenticatorAttachment" to "platform", "residentKey" to "required", "userVerification" to "preferred"),
            "attestation" to "none",
            "timeout" to TIMEOUT_MS,
        ),
    )

    /** `PublicKeyCredentialRequestOptions` for the passkey just made; [challenge] is the server's nonce. */
    fun getRequest(rpId: String, challenge: ByteArray, credentialId: ByteArray): String = Json.write(
        linkedMapOf(
            "challenge" to Ecdsa.b64url(challenge),
            "rpId" to rpId,
            "allowCredentials" to listOf(linkedMapOf("type" to "public-key", "id" to Ecdsa.b64url(credentialId))),
            "userVerification" to "preferred",
            "timeout" to TIMEOUT_MS,
        ),
    )

    /** The credential id and the SEC1 public key from a registration response. */
    fun readRegistration(responseJson: String): Pair<ByteArray, ByteArray> {
        val root = Json.parseObject(responseJson)
        val response = root["response"] as? Map<*, *> ?: throw PasskeyFfiException.Unexpected("registration answer has no response")
        val id = ((root["rawId"] ?: root["id"]) as? String)?.let(Ecdsa::fromB64url) ?: throw PasskeyFfiException.Unexpected("registration answer has no credential id")
        val spki = response["publicKey"] as? String
        val key = try {
            if (spki != null) {
                Ecdsa.sec1FromSpki(Ecdsa.fromB64url(spki))
            } else {
                val att = response["attestationObject"] as? String ?: throw PasskeyFfiException.Unexpected("registration answer has no public key")
                Ecdsa.credentialFromAttestation(Ecdsa.fromB64url(att)).second
            }
        } catch (e: Ecdsa.FormatException) {
            throw PasskeyFfiException.Unexpected("the passkey's public key could not be read")
        } catch (e: java.security.GeneralSecurityException) {
            throw PasskeyFfiException.Unexpected("the passkey's public key could not be read")
        }
        return id to key
    }

    /** The assertion for `PasskeyFfi`: client data, authenticator data and the signature converted from DER to raw `r || s`. */
    fun readAssertion(responseJson: String, credentialId: ByteArray, publicKey: ByteArray): FfiPasskeyAssertion {
        val root = Json.parseObject(responseJson)
        val response = root["response"] as? Map<*, *> ?: throw PasskeyFfiException.Unexpected("sign-in answer has no response")
        fun field(name: String): ByteArray = (response[name] as? String)?.let(Ecdsa::fromB64url) ?: throw PasskeyFfiException.Unexpected("sign-in answer has no $name")
        val raw = try {
            Ecdsa.derToRaw(field("signature"))
        } catch (e: Ecdsa.FormatException) {
            throw PasskeyFfiException.Unexpected("the passkey's signature is not a DER ECDSA signature")
        }
        return FfiPasskeyAssertion(credentialId, publicKey, raw, field("clientDataJSON"), field("authenticatorData"))
    }
}
