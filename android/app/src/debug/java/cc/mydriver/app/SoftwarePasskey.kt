package cc.mydriver.app

import java.security.KeyPairGenerator
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.Signature
import java.security.interfaces.ECPublicKey
import java.security.spec.ECGenParameterSpec
import uniffi.md_ffi.FfiPasskeyAssertion
import uniffi.md_ffi.PasskeyFfi

/**
 * DEBUG BUILD ONLY (this file is in src/debug): a passkey made in software, so the emulator checks need no Google account.
 * It answers like an authenticator would: client data `webauthn.get` over the nonce with the origin `https://<rp id>`, authenticator
 * data with the user-present flag, and an ES256 signature over `authenticator data || SHA-256(client data)`, converted from DER to
 * the raw 64-byte `r || s` md-server's PasskeyPolicy expects. The release build has no such class.
 */
class SoftwarePasskey : PasskeyFfi {
    override fun create(rpId: String, challenge: ByteArray): FfiPasskeyAssertion {
        val pair = KeyPairGenerator.getInstance("EC").apply { initialize(ECGenParameterSpec("secp256r1")) }.generateKeyPair()
        val credentialId = ByteArray(16).also(SecureRandom()::nextBytes)
        val clientData = """{"type":"webauthn.get","challenge":"${Ecdsa.b64url(challenge)}","origin":"https://$rpId","crossOrigin":false}""".toByteArray(Charsets.UTF_8)
        val rpHash = MessageDigest.getInstance("SHA-256").digest(rpId.toByteArray(Charsets.UTF_8))
        // rpIdHash, flags (user present + user verified), signature counter.
        val authData = rpHash + byteArrayOf(0x05) + byteArrayOf(0, 0, 0, 1)
        val signed = authData + MessageDigest.getInstance("SHA-256").digest(clientData)
        val der = Signature.getInstance("SHA256withECDSA").run {
            initSign(pair.private)
            update(signed)
            sign()
        }
        return FfiPasskeyAssertion(credentialId, Ecdsa.sec1(pair.public as ECPublicKey), Ecdsa.derToRaw(der), clientData, authData)
    }
}
