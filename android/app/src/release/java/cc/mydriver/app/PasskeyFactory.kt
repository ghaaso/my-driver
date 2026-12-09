package cc.mydriver.app

import uniffi.md_ffi.PasskeyFfi

/** Release build: only the real passkey, through Credential Manager. There is no software passkey in this build. */
object PasskeyFactory {
    fun create(): PasskeyFfi = CredentialManagerPasskey { Foreground.activity }
}
