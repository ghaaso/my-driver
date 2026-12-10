# P58p machine and harness facts (read-only; command output copied; clock 2026-12-10 03:2x PST)

## 1. Harness
- kit-queue: `.harness\bin\kit-queue.exe` (source `tools\kit-src\crates`). Usage line (run `--help`): `kit-queue [--dir DIR] [--label L] [--heap MB] [--timeout-s N] [--max-timeout-s N] [--wait-s N] -- <program> [args...]` and `kit-queue [--dir DIR] --capacity [N]`. `--capacity` printed `4`. kit.json `queue_slots: 4` (ORCHESTRATION.md section 4: max 4 heavy commands at once, 1.06-1.15x each; above 4 not measured). Git Bash cannot run the extensionless `kit-queue`/`kit-unit` (Exec format error); use the `.exe`.
- kit-unit: `kit-unit start <name> | land <name> [test file...] | list | report   [--project DIR] [--json]`.
- `.harness\WIDTHS.md`: DOES NOT EXIST (Read: file does not exist). ORCHESTRATION.md section 4 default: at most 20 helpers at once.
- `.harness\kit.json`: `check_one` = node tools/landing-check.mjs --for-file {file}; `check_all` = node tools/landing-check.mjs; timeouts 1800 s; `landing_branch: build`; `unit_prefix: u/`; `copies_dir: C:/my-driver-work/units`; `queue_slots: 4`; `test_files: **/tests/*.rs`; `shards: {}`.
- `.claude\hooks\tier-routes.json` (version my-driver-2): run = haiku|sonnet, efforts low|medium|high; test = haiku, low only; build = sonnet medium|high; build-invariant sonnet high; read/collect sonnet medium|high; locate/extract haiku|sonnet low|medium; analyse/refute/orchestrate(-deep) opus high; large-context fable high; never mythos. No separate "run (judged)" key: ORCHESTRATION.md section 3 maps it to Sonnet medium, started as kind `run` (tier file note says "tester session starts as kind run on Sonnet").
- `docs\harness\TOOLS-INVENTORY.md` (snapshot 2026-12-05 17:43, STALE for Android/Java/Gradle): says Android, adb, sdkmanager, java, gradle not present; Docker 29.9.2 yes; node v24.22.1, npm 11.19.1, git 2.56.0 yes; python Store alias only; Flutter no; psql/sqlite3/redis no; cargo 1.100.0 MSVC (targets wasm32, x86_64-msvc); cargo-nextest/mutants/audit/deny no; cargo-tauri, miri yes; link.exe not on PATH. No lines on maestro, Toxiproxy, playwright. Today's checks below supersede the Android lines.

## 2. Machine
- RAM total 31.1 GB; free 0.8 GB at first read, 6.2 GB at a later read (varies). Biggest process: vmmemWSL 8.1 GB (WSL/Docker VM), OneDrive 1.88, claude 0.7.
- CPU AMD Ryzen 9 7900X, 12 cores / 24 logical. GPU RTX 5070 (and AMD Radeon iGPU).
- Disk: only drive C: ; free 12.5 GB, then 13.5 GB (inventory of 2026-12-05 said 62.8 GB free). Very tight.
- Hypervisor present: True. `emulator -accel-check`: `WHPX(10.0.26300) is installed and usable.` Windows build 26300 (11 Pro 10.0.26300).

## 3. Android tooling (SDK at `C:\Android\sdk`; ANDROID_HOME=C:\Android\sdk in the Bash env; ANDROID_SDK_ROOT empty; none of adb/emulator/sdkmanager are on PATH)
- Emulator 37.3.10.0 (build 16970787). adb 1.0.41 version 37.0.3-16887417. build-tools 34.0.0, 35.0.0. platforms: android-35. ndk 28.2.13676358. cmdline-tools\latest (sdkmanager prints "deprecated, Android CLI will be used"). system-images: android-35\google_apis\x86_64 only (no PlayStore image).
- Java: JAVA_HOME=C:\Android\jdk-17, openjdk 17.0.21.1 (not on PATH). Gradle: wrapper dist gradle-8.10.2-bin in ~\.gradle\wrapper\dists; no global gradle.
- AVD home: `C:\Android\avd` (ANDROID_AVD_HOME not set in my shell, so `emulator -list-avds` printed nothing and `~\.android\avd` does not exist). AVDs: md-driver, md-owner, md-test. Identical config.ini in all three: image system-images\android-35\google_apis\x86_64, tag google_apis, abi x86_64, hw.ramSize=2G, hw.cpu.ncore=4, 1080x2400 density 420, vm.heapSize=228M, PlayStore.enabled=no, disk.dataPartition.size=10G, hw.gpu.enabled=no mode=auto. Sizes on disk: driver 4220 MB, owner 4279 MB, test 3502 MB. md-driver has multiinstance.lock; md-test has snapshot default_boot.
- Devices now: `adb devices -l` = empty list (no device, no emulator, no phone). I started the adb daemon for this check and killed it afterwards. No emulator/qemu process running.

## 4. Other tools (where / version)
- Present: node (C:\Program Files\nodejs), npx, cargo (~\.cargo\bin), ffmpeg 9.1 (WinGet), docker (Program Files\Docker; WSL VM uses 8.1 GB), git.
- Absent (where found nothing): maestro, appium, toxiproxy-server, k6, locust, scrcpy, psql, pg_ctl, cloudflared, standalone gradle, flutter, java on PATH. Python: only the Microsoft Store alias (not verified working). Playwright: no ms-playwright browsers folder; `npm ls -g` failed (no global npm dir), so no global playwright.

## 5. Build locations
- `C:\my-driver-work` (outside OneDrive, same C: drive, 13.5 GB free): units (copies_dir; md-x-android-lib, md-x-dui-duty, _landing ...), target-p54, target-p54-and, target-android-lib, p54, p56, gradle-dl, demo-video, logs, build.log. Folder size not measured (du hung, killed by timeout).

## Limits on emulator count (facts)
- RAM: 3 AVDs x 2 GB guest + overhead against 31 GB with WSL 8 GB and free RAM 0.8-6.2 GB; each AVD 4 vCPU of 24 logical.
- Disk: 12.5-13.5 GB free; each AVD already 3.5-4.3 GB on disk (data partition cap 10G), cargo targets share the drive.
- WHPX works; no real phone connected now.

DONE Thu Dec 10 03:27:24 PST 2026
