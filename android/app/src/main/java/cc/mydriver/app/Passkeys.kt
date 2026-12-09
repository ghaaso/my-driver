package cc.mydriver.app

import android.app.Activity
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.CredentialManager
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialCancellationException
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.NoCredentialException
import java.security.SecureRandom
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ExecutionException
import java.util.concurrent.TimeUnit
import uniffi.md_ffi.FfiPasskeyAssertion
import uniffi.md_ffi.PasskeyFfi
import uniffi.md_ffi.PasskeyFfiException

/**
 * The owner's passkey through Credential Manager, for the relying party `mydriver.cc` (the release build's only passkey). The
 * relying party must list this app's signing certificate in `/.well-known/assetlinks.json` (ops/android/README.md).
 */
class CredentialManagerPasskey(private val screen: () -> Activity?) : PasskeyFfi {
    private val random = SecureRandom()

    override fun create(rpId: String, challenge: ByteArray): FfiPasskeyAssertion {
        val activity = screen() ?: throw PasskeyFfiException.Unavailable()
        val manager = CredentialManager.create(activity)
        val executor = androidx.core.content.ContextCompat.getMainExecutor(activity)

        // 1. Make the passkey (any fresh challenge: the server only checks the second step).
        val made = CompletableFuture<CreatePublicKeyCredentialResponse>()
        val userId = ByteArray(16).also(random::nextBytes)
        val fresh = ByteArray(32).also(random::nextBytes)
        Foreground.onMain {
            manager.createCredentialAsync(
                activity,
                CreatePublicKeyCredentialRequest(WebAuthn.createRequest(rpId, fresh, userId)),
                null,
                executor,
                object : CredentialManagerCallback<androidx.credentials.CreateCredentialResponse, CreateCredentialException> {
                    override fun onResult(result: androidx.credentials.CreateCredentialResponse) {
                        if (result is CreatePublicKeyCredentialResponse) made.complete(result) else made.completeExceptionally(PasskeyFfiException.Unexpected("unexpected credential type"))
                    }

                    override fun onError(e: CreateCredentialException) {
                        made.completeExceptionally(
                            if (e is CreateCredentialCancellationException) PasskeyFfiException.Refused("the passkey was cancelled") else PasskeyFfiException.Unavailable(),
                        )
                    }
                },
            )
        }
        val (credentialId, publicKey) = WebAuthn.readRegistration(await(made).registrationResponseJson)

        // 2. Sign the server's nonce with it.
        val signed = CompletableFuture<GetCredentialResponse>()
        Foreground.onMain {
            manager.getCredentialAsync(
                activity,
                GetCredentialRequest(listOf(GetPublicKeyCredentialOption(WebAuthn.getRequest(rpId, challenge, credentialId)))),
                null,
                executor,
                object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
                    override fun onResult(result: GetCredentialResponse) {
                        signed.complete(result)
                    }

                    override fun onError(e: GetCredentialException) {
                        signed.completeExceptionally(
                            when (e) {
                                is GetCredentialCancellationException -> PasskeyFfiException.Refused("the passkey was cancelled")
                                is NoCredentialException -> PasskeyFfiException.Unavailable()
                                else -> PasskeyFfiException.Unavailable()
                            },
                        )
                    }
                },
            )
        }
        val credential = await(signed).credential as? PublicKeyCredential ?: throw PasskeyFfiException.Unexpected("unexpected credential type")
        return WebAuthn.readAssertion(credential.authenticationResponseJson, credentialId, publicKey)
    }

    private fun <T> await(f: CompletableFuture<T>): T = try {
        f.get(180, TimeUnit.SECONDS)
    } catch (e: ExecutionException) {
        throw (e.cause as? PasskeyFfiException) ?: PasskeyFfiException.Unexpected("passkey failed")
    } catch (e: java.util.concurrent.TimeoutException) {
        throw PasskeyFfiException.Refused("the passkey was not made in time")
    }
}
