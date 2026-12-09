package cc.mydriver.app

import uniffi.md_ffi.PasskeyFfi

/** Debug build: the software passkey (no Google account on the emulator). */
object PasskeyFactory {
    fun create(): PasskeyFfi = SoftwarePasskey()
}
