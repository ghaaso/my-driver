# The Android app (cc.mydriver.app)

One Android app for both roles: the first screen asks "I employ a driver" or "I am a driver"; after that the other role is unreachable (PROF-007). Kotlin shell, the Rust core through UniFFI, the pages (HTML) in a WebView from the app's own assets. Everything below is checked on Windows with the paths of `docs/ops/ANDROID-ENV-RECORD.md`.

## Build

```
powershell -NoProfile -ExecutionPolicy Bypass -File ops\android\build-lib.ps1      # the three libmd_ffi.so and the Kotlin bindings (untracked outputs)
set JAVA_HOME=C:\Android\jdk-17
set ANDROID_HOME=C:\Android\sdk
android\gradlew.bat -p android assembleDebug testDebugUnitTest
```

- `build-lib.ps1` must run first in a fresh copy: `android/app/src/main/jniLibs/<abi>/libmd_ffi.so` and `android/app/src/main/java/uniffi/md_ffi/md_ffi.kt` are build outputs (git-ignored).
- The debug APK is `android/app/build/outputs/apk/debug/app-debug.apk`; it is debug-signed (the SDK's debug keystore).
- `prototype/owner-ui` (and `prototype/driver-ui` when that folder exists) is copied into the APK's assets by the Gradle task `copyUiAssets`; the pages are never edited by the app build. The driver pages are shown when they are in the build, otherwise a plain "you are in" page.
- Gradle downloads only: the Gradle distribution of the wrapper (8.10.2), Android Gradle Plugin 8.7.3, Kotlin 2.0.21, androidx.webkit 1.12.1, androidx.biometric 1.1.0, androidx.credentials (+ credentials-play-services-auth) 1.3.0, androidx.work 2.9.1, androidx.camera 1.3.4, ML Kit barcode-scanning 17.3.0 (bundled model), JNA 5.14.0 (aar), JUnit 4.13.2 and, for the instrumented sources, androidx.test and espresso-web.
- Stop the Gradle daemon when done: `android\gradlew.bat -p android --stop`.

## Where the app talks to

| Build | Base URL | Cleartext |
|---|---|---|
| release | `https://api.mydriver.cc` | forbidden (manifest, the one network security config, and the transport) |
| debug | `http://<the emulator's host alias>:18080` (the emulator's name for this PC, the Android emulator host alias; WSL forwards md-server's port there) | allowed for that host alias only, in `src/debug/res/xml/network_security_config.xml` |

Nobody types an address. The core hands the shell one K8 envelope at a time (`{"method","path","headers","body"}`); the path is always relative and is refused if it could leave the server (`//host`, a scheme, a space, a control character).

## Release signing (the user's decision D7; no key exists yet)

This build never reads `C:\my-driver-secrets`. When the user has made the release key (`keytool -genkeypair -v -keystore C:\my-driver-secrets\release.jks -alias mydriver -keyalg RSA -keysize 4096 -validity 10000`), a release build is made by naming it on the command line (never in a file in the repo):

```
android\gradlew.bat -p android assembleRelease ^
  -Pmd.release.keystore=C:\my-driver-secrets\release.jks -Pmd.release.alias=mydriver ^
  -Pmd.release.storepass=<password> -Pmd.release.keypass=<password>
```

Without the four `-P` properties `assembleRelease` makes an unsigned APK. The release build has no software passkey; its only passkey is Credential Manager's.

### The release certificate's hash, for the server

Two server settings come from the same certificate:

1. `MD_ANDROID_APK_HASHES` of md-server: the SHA-256 of the signing certificate as **base64url without padding** (43 characters). md-server accepts an assertion whose origin is `android:apk-key-hash:<that hash>`.
2. `/.well-known/assetlinks.json` (served by md-server from `MD_PUBLIC_DIR`, `assetlinks.json`): the same SHA-256 as colon-separated upper-case hex.

Get both (PowerShell, `JAVA_HOME=C:\Android\jdk-17`):

```powershell
$keytool = 'C:\Android\jdk-17\bin\keytool.exe'
$out = & $keytool -list -v -keystore C:\my-driver-secrets\release.jks -alias mydriver | Out-String
$colon = ([regex]::Match($out, 'SHA256:\s*([0-9A-F:]{95})')).Groups[1].Value          # AA:BB:...: for assetlinks.json
$bytes = [byte[]]($colon.Split(':') | ForEach-Object { [Convert]::ToByte($_, 16) })
$b64url = [Convert]::ToBase64String($bytes).TrimEnd('=').Replace('+', '-').Replace('/', '_')  # for MD_ANDROID_APK_HASHES
"$colon`n$b64url"
```

`assetlinks.json` (one statement for passkeys and one for the invite links):

```json
[
  {
    "relation": ["delegate_permission/common.handle_all_urls", "delegate_permission/common.get_login_creds"],
    "target": {
      "namespace": "android_app",
      "package_name": "cc.mydriver.app",
      "sha256_cert_fingerprints": ["AA:BB:...:FF"]
    }
  }
]
```

Put the colon form in `sha256_cert_fingerprints` and the base64url form in `MD_ANDROID_APK_HASHES=<hash>` (a comma list when there are more certificates, for example a Play signing certificate later). The relying party id is `mydriver.cc`, so the file must be served at `https://mydriver.cc/.well-known/assetlinks.json` (the tunnel routes the root domain, INTEGRATION-PLAN section 8 item 18). Check it with `https://digitalassetlinks.googleapis.com/v1/statements:list?source.web.site=https://mydriver.cc&relation=delegate_permission/common.get_login_creds`.

The debug build needs none of this: it signs the owner's passkey in software with the origin `https://mydriver.cc`, which md-server always accepts.

## What the shell does

- **Role first.** `LauncherActivity` asks once; the choice is kept (`RoleStore`) and every later start goes straight to that role. Only the chosen role's core is ever opened (`ShellRuntime.core` asks the role store first), so the other role's screens and data folder do not exist in the install.
- **Owner sign-up.** `SignUpActivity`: "Create passkey" runs two Credential Manager calls for relying party `mydriver.cc` (make the passkey, then sign the server's nonce with it). Credential Manager returns a DER ECDSA signature; `Ecdsa.derToRaw` turns it into the raw 64-byte `r || s` that md-server's `PasskeyPolicy` verifies, and the shell implements `PasskeyFfi` for `OwnerApp.sign_up`. The eight recovery codes are shown once and kept in private storage until the owner taps "I have saved them".
- **Pages and the bridge.** `window.MDNative` has synchronous `query(viewId, paramsJson)` and `handle(commandJson)` (K9, strings pass through unchanged), plus `sync()`, `pendingInvite()`, `shareFile(name, mime, base64)` and `act(actJson)`. `act` is the asynchronous door of the driver pages (K-D3): it returns an id and the result comes back as `window.MD_actDone(id, resultJson)`. Acts: `scan_qr`, `photo {kind, guide}` (in-app camera, no gallery), `face_frames` (answers `not_built`), `ask_permission {which: notifications|location|battery}`, `open_maps`, `call_owner`, `whatsapp_owner` (need a `number`), `share_file {path}`, `open_vendor_battery`.
- **Keys.** `AndroidKeyStoreKeys`: one P-256 device key in StrongBox when the phone has it (else the TEE), signatures converted from DER to raw `r || s`. `require_user_auth` goes through `BiometricPrompt` with a `CryptoObject` on a second, authentication-bound key (API 30 and later), then the device key signs. A phone with no screen lock cannot confirm money in the release build.
- **Network.** `HttpNetTransport` (HttpURLConnection) executes K8 envelopes against the built-in base URL; no redirects; an unreachable server is `Unavailable`, which the core reports as offline.
- **Sync.** On open (`onResume`), after every write the core accepted (folded, one round at a time) and every 15 minutes through WorkManager (network required).
- **Invite.** The owner's `invite_driver` command opens a sheet with the real code (8 digits as 4 + 4, constant `InviteCode.CODE_LENGTH`), the QR of the full payload `mdinv1.<household>.<code>`, a 10-minute countdown and a share button. The driver types the code or scans the QR (ML Kit, on device), or opens `https://mydriver.cc/join/<payload>` (App Link).
- **Export.** The owner page's Blob download is caught by a script the shell adds to its own pages and sent to Android's share sheet.

## Tests

`android/app/src/test/java/cc/mydriver/app/ShellTest.kt` holds `int_android_shell_001` to `004` (APK has libmd_ffi.so for the three ABIs; base URL per build and no cleartext in release; the bridge passes strings unchanged; a chosen role locks the other). `LogicTest.kt` covers the DER conversion, the software passkey against the server's checks, the transport against a local server, the invite code, acts and the QR encoder. `src/androidTest` has an instrumented test for the emulator checks (not run by this unit).
