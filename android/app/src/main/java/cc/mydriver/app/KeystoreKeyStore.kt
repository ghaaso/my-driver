package cc.mydriver.app

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import java.security.KeyPairGenerator
import java.security.KeyStore
import java.security.PrivateKey
import java.security.Signature
import java.security.interfaces.ECPublicKey
import java.security.spec.ECGenParameterSpec
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import uniffi.md_ffi.SecureKeyStoreFfi
import uniffi.md_ffi.SecureKeyStoreFfiException

/** The user-presence step of a money or flag confirmation. */
interface UserAuthenticator {
    /** Blocks until the user has confirmed; throws [SecureKeyStoreFfiException] when they did not or cannot. */
    fun confirm(title: String)
}

/**
 * `SecureKeyStoreFfi` over the Android Keystore: one P-256 device key, non-exportable, in StrongBox when the phone has it (else the
 * TEE). The public key goes out as a SEC1 point; the signature as the raw 64-byte `r || s` (the Keystore signs as DER).
 *
 * `require_user_auth` (money and flag confirmations): the shell asks for the user's screen lock or biometric through
 * [BiometricPrompt] with a `CryptoObject` on a second Keystore key that needs authentication for every use (API 30 and later), and
 * only then signs with the device key. The server knows one key per device (the core's port has a single `public_key`), so the
 * registered key itself cannot be authentication-bound; the hardware-checked step is the second key's use.
 */
class AndroidKeyStoreKeys(
    private val context: Context,
    private val authenticator: UserAuthenticator = BiometricConfirm(context),
) : SecureKeyStoreFfi {

    private val store: KeyStore = KeyStore.getInstance(PROVIDER).apply { load(null) }

    @Synchronized
    override fun publicKey(): ByteArray {
        ensureDeviceKey()
        val cert = store.getCertificate(DEVICE_ALIAS) ?: throw SecureKeyStoreFfiException.Unavailable()
        return Ecdsa.sec1(cert.publicKey as ECPublicKey)
    }

    @Synchronized
    override fun sign(message: ByteArray, requireUserAuth: Boolean): ByteArray {
        if (message.size > MAX_MESSAGE) throw SecureKeyStoreFfiException.Refused("message is too large")
        if (requireUserAuth) authenticator.confirm("Confirm with your fingerprint or screen lock")
        ensureDeviceKey()
        val key = store.getKey(DEVICE_ALIAS, null) as? PrivateKey ?: throw SecureKeyStoreFfiException.Unavailable()
        try {
            val sig = Signature.getInstance("SHA256withECDSA")
            sig.initSign(key)
            sig.update(message)
            return Ecdsa.derToRaw(sig.sign())
        } catch (e: Exception) {
            throw SecureKeyStoreFfiException.Unexpected("signing failed: ${e.javaClass.simpleName}")
        }
    }

    private fun ensureDeviceKey() {
        if (store.containsAlias(DEVICE_ALIAS)) return
        generate(context, DEVICE_ALIAS, authBound = false)
    }

    companion object {
        const val PROVIDER = "AndroidKeyStore"
        const val DEVICE_ALIAS = "md_device_key"
        const val CONFIRM_ALIAS = "md_confirm_key"
        private const val MAX_MESSAGE = 1024 * 1024

        /** Makes a P-256 signing key in StrongBox when the phone has it, else in the trusted environment. */
        fun generate(context: Context, alias: String, authBound: Boolean) {
            val strongBox = context.packageManager.hasSystemFeature(PackageManager.FEATURE_STRONGBOX_KEYSTORE)
            try {
                generateOnce(alias, authBound, strongBox)
            } catch (e: StrongBoxUnavailableException) {
                generateOnce(alias, authBound, false)
            }
        }

        private fun generateOnce(alias: String, authBound: Boolean, strongBox: Boolean) {
            val b = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
                .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
                .setDigests(KeyProperties.DIGEST_SHA256)
            if (strongBox) b.setIsStrongBoxBacked(true)
            if (authBound) {
                b.setUserAuthenticationRequired(true)
                if (Build.VERSION.SDK_INT >= 30) {
                    b.setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL)
                } else {
                    @Suppress("DEPRECATION")
                    b.setUserAuthenticationValidityDurationSeconds(-1)
                }
                b.setInvalidatedByBiometricEnrollment(false)
            }
            KeyPairGenerator.getInstance(KeyProperties.KEY_ALGORITHM_EC, PROVIDER).apply { initialize(b.build()) }.generateKeyPair()
        }
    }
}

/**
 * [BiometricPrompt] on the screen that is showing. API 30 and later: a `CryptoObject` over the authentication-bound key, with the
 * screen lock allowed as well as biometrics. Before API 30 a crypto-bound prompt cannot offer the screen lock, so the prompt is a
 * plain presence check (biometric or weak class). A phone with no screen lock at all cannot confirm money: the release build
 * refuses; the debug build lets the emulator through.
 */
class BiometricConfirm(private val context: Context, private val allowWithoutLock: Boolean = BuildConfig.DEBUG) : UserAuthenticator {

    override fun confirm(title: String) {
        val authenticators = if (Build.VERSION.SDK_INT >= 30) {
            BiometricManager.Authenticators.BIOMETRIC_STRONG or BiometricManager.Authenticators.DEVICE_CREDENTIAL
        } else {
            BiometricManager.Authenticators.BIOMETRIC_WEAK
        }
        val can = BiometricManager.from(context).canAuthenticate(authenticators)
        if (can != BiometricManager.BIOMETRIC_SUCCESS) {
            if (allowWithoutLock) return
            throw SecureKeyStoreFfiException.Refused("set a screen lock on this phone to confirm money")
        }
        val activity: FragmentActivity = Foreground.activity ?: throw SecureKeyStoreFfiException.Unavailable()
        val result = CompletableFuture<Result<Unit>>()
        Foreground.onMain {
            val crypto = if (Build.VERSION.SDK_INT >= 30) cryptoObject() else null
            val executor = ContextCompat.getMainExecutor(activity)
            val prompt = BiometricPrompt(activity, executor, object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(r: BiometricPrompt.AuthenticationResult) {
                    val sig = r.cryptoObject?.signature
                    runCatching { if (sig != null) { sig.update(ByteArray(1)); sig.sign() } }
                        .onSuccess { result.complete(Result.success(Unit)) }
                        .onFailure { result.complete(Result.failure(SecureKeyStoreFfiException.Refused("the confirmation key did not sign"))) }
                }

                override fun onAuthenticationError(code: Int, msg: CharSequence) {
                    result.complete(Result.failure(SecureKeyStoreFfiException.Refused("not confirmed")))
                }
            })
            val info = BiometricPrompt.PromptInfo.Builder().setTitle(title).setAllowedAuthenticators(authenticators).build()
            if (crypto != null) prompt.authenticate(info, crypto) else prompt.authenticate(info)
        }
        try {
            result.get(120, TimeUnit.SECONDS).getOrThrow()
        } catch (e: java.util.concurrent.TimeoutException) {
            throw SecureKeyStoreFfiException.Refused("not confirmed in time")
        }
    }

    private fun cryptoObject(): BiometricPrompt.CryptoObject {
        val ks = KeyStore.getInstance(AndroidKeyStoreKeys.PROVIDER).apply { load(null) }
        if (!ks.containsAlias(AndroidKeyStoreKeys.CONFIRM_ALIAS)) AndroidKeyStoreKeys.generate(context, AndroidKeyStoreKeys.CONFIRM_ALIAS, authBound = true)
        val key = ks.getKey(AndroidKeyStoreKeys.CONFIRM_ALIAS, null) as PrivateKey
        val sig = Signature.getInstance("SHA256withECDSA").apply { initSign(key) }
        return BiometricPrompt.CryptoObject(sig)
    }
}
