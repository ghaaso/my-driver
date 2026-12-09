# Android environment record (run I2, session P50)

Result: **all of section 12 wave B (I2) installed and verified; emulator acceleration is available and one emulator booted headless once and was shut down.** Nothing is left running. (An earlier attempt at 04:10 stopped at the disk check, 24.16 GB free; the orchestrator's message said C: had 79 GB free at 08:36, and this run started from there.)

## Disk

| | Free on C: | Time |
|---|---|---|
| Before downloads | 78.84 GB (`Get-PSDrive C`) | 08:37 |
| After installs, before the emulator check | 68.27 GB | 08:49 |
| At the end | 64.83 GB | 08:50 |

`C:\Android` holds 11.17 GB at the end (7.69 GB right after the SDK installs; the rest is the emulator's AVD and temp data). The downloaded zips (about 340 MB) are still in `C:\Android\dl` with the logs; they may be deleted.

## Versions and paths

| Item | Version | Folder |
|---|---|---|
| JDK (Eclipse Temurin 17, zip from Adoptium's API) | 17.0.21.1+2 | `C:\Android\jdk-17` |
| Android command-line tools (`commandlinetools-win-17093898_latest.zip`, from dl.google.com) | `sdkmanager --version` 1.1.17123800 (Android CLI wrapper) | `C:\Android\sdk\cmdline-tools\latest` |
| platform-tools | 37.0.3 | `C:\Android\sdk\platform-tools` |
| platforms;android-35 | 2.0.0 | `C:\Android\sdk\platforms\android-35` |
| build-tools;35.0.0 | 35.0.0 | `C:\Android\sdk\build-tools\35.0.0` |
| ndk;28.2.13676358 (newest `28.*` the list offered) | 28.2.13676358 | `C:\Android\sdk\ndk\28.2.13676358` |
| emulator | 37.3.10 | `C:\Android\sdk\emulator` |
| system-images;android-35;google_apis;x86_64 | 9.0.0 | `C:\Android\sdk\system-images\android-35\google_apis\x86_64` |
| cargo-ndk | 4.1.2 | `C:\Users\User\.cargo\bin\cargo-ndk.exe` |
| Rust targets | aarch64-linux-android, armv7-linux-androideabi, x86_64-linux-android | rustup toolchain (rustc 1.100.0) |
| AVD for the check | `md-test` (pixel_6, the system image above) | `C:\Android\avd` |

## Environment variables (user scope, set with `[Environment]::SetEnvironmentVariable`; not yet in already-open shells)

- `JAVA_HOME=C:\Android\jdk-17`
- `ANDROID_HOME=C:\Android\sdk`
- `ANDROID_NDK_HOME=C:\Android\sdk\ndk\28.2.13676358`

PATH was not changed. `ANDROID_AVD_HOME` was set only inside the one boot script (`C:\Android\avd`), not for the user.

## Steps (exact commands, exit code, output tail)

| Step | Command | Exit | Output tail |
|---|---|---|---|
| Free space | `Get-PSDrive C` | 0 | 78.84 GB free |
| JDK download | `curl -fL -o jdk17.zip "https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse"` | 0 | 191,150,540 bytes |
| Command-line tools | `curl -fL -s -o cmdtools.zip https://dl.google.com/android/repository/commandlinetools-win-17093898_latest.zip` (newest number in `repository2-3.xml`) | 0 | 148,405,829 bytes |
| Unpack, set `JAVA_HOME` and `ANDROID_HOME` | `Expand-Archive` ... into `C:\Android\jdk-17` and `C:\Android\sdk\cmdline-tools\latest` | 0 | `openjdk version "17.0.21.1" 2026-11-17`, `Temurin-17.0.21.1+2` |
| List packages | `sdkmanager.bat --sdk_root=C:\Android\sdk --list` | 0 | 676 lines; newest NDK 28 is 28.2.13676358 |
| Install packages | `yes \| inst.cmd` running `sdkmanager.bat --sdk_root=C:\Android\sdk "platform-tools" "platforms;android-35" "build-tools;35.0.0" "ndk;28.2.13676358" "emulator" "system-images;android-35;google_apis;x86_64"` | 0 | `sdkmanager exit 0`; last line unzipped system image 3.5 GB |
| Rust targets | `rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android` | 0 | listed in `rustup target list --installed` below |
| cargo-ndk | `cargo install cargo-ndk --locked` (run from `C:\Android\dl`, not the repo) | 0 | `Installed package cargo-ndk v4.1.2` |
| Set NDK variable | `SetEnvironmentVariable('ANDROID_NDK_HOME', ...)` | 0 | |
| Acceleration | `emulator.exe -accel-check` | 0 | `WHPX(10.0.26300) is installed and usable.` |
| Feature query | `Get-WindowsOptionalFeature -Online -FeatureName HypervisorPlatform` | error | "The requested operation requires elevation" (not retried with elevation; the emulator check above answers the question) |
| Create AVD | `avdmanager create avd -n md-test -k "system-images;android-35;google_apis;x86_64" -d pixel_6 --force` with `ANDROID_AVD_HOME=C:\Android\avd` | 0 | `Auto-selecting single ABI x86_64` |
| Boot headless | `emulator -avd md-test -no-window -no-audio -no-snapshot -no-boot-anim -gpu swiftshader_indirect`, then `adb wait-for-device` | 0 | below |
| Shut down | `adb emu kill`, then `adb kill-server` | 0 | `OK: killing emulator, bye bye`; no emulator, qemu, adb or java process left |

### Shown outputs

`java -version`:
```
openjdk version "17.0.21.1" 2026-11-17
OpenJDK Runtime Environment Temurin-17.0.21.1+2 (build 17.0.21.1+2)
OpenJDK 64-Bit Server VM Temurin-17.0.21.1+2 (build 17.0.21.1+2, mixed mode, sharing)
```
`sdkmanager --list_installed`: build-tools/35.0.0 (35.0.0); emulator (37.3.10); ndk/28.2.13676358 (28.2.13676358); platform-tools (37.0.3); platforms/android-35 (2.0.0); system-images/android-35/google_apis/x86_64 (9.0.0).

`rustup target list --installed`: aarch64-linux-android, armv7-linux-androideabi, wasm32-unknown-unknown, x86_64-linux-android, x86_64-pc-windows-msvc.

`cargo ndk --version`: `cargo-ndk 4.1.2`.

Emulator check:
```
--- adb devices
List of devices attached
emulator-5554	device
--- boot_completed
1
OK: killing emulator, bye bye
```

## Deviations from section 12

1. The NDK package id is `ndk;28.2.13676358` (the newest 28.x listed), as section 12 says.
2. Licences were accepted by piping `yes` into `sdkmanager`; the tool has no accept flag that works with the listed form.
3. The JDK came as a zip (no administrator rights needed) and went to `C:\Android\jdk-17`, not an MSI install; PATH is unchanged, so tools are called by full path or through `JAVA_HOME`.
4. This sdkmanager is a wrapper that downloaded "Android CLI" on first run and prints that it collects usage data (`--no-metrics` turns it off); nothing project-specific was sent. Its `--list` uses `/` in package names (`ndk/28.2...`) but installs by the `;` ids.
5. The Windows feature query needs elevation and failed; acceleration was confirmed by the emulator's own check instead. No Windows feature was changed.
6. An AVD `md-test` and `C:\Android\avd` were created for the one boot check (inside the approved list's purpose); they can stay for later runs.

## Left running

Nothing (checked after shutdown: no emulator, qemu, adb or java process).

## How a builder calls the tools

```
set JAVA_HOME=C:\Android\jdk-17            (already a user variable; new shells see it)
set ANDROID_HOME=C:\Android\sdk
set ANDROID_NDK_HOME=C:\Android\sdk\ndk\28.2.13676358
C:\Android\sdk\cmdline-tools\latest\bin\sdkmanager.bat --sdk_root=C:\Android\sdk --list_installed
C:\Android\sdk\platform-tools\adb.exe devices
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 build --release -p md-ffi
set ANDROID_AVD_HOME=C:\Android\avd
C:\Android\sdk\emulator\emulator.exe -avd md-test -no-window -no-audio -no-snapshot -gpu swiftshader_indirect
```
Open a new shell after this record so the user variables are visible. Always `adb emu kill` and `adb kill-server` when finished.

DONE 2026-12-09 08:51 +0500
