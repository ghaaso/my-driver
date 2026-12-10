# P56: what the My Driver Android app needs from a phone (part 1)

Session: P56, kind run (judged), Sonnet, effort high. Deliverable: this file. Built from the `build` tip 057d409 (`git show 057d409:<path>`; the release APK was built in a private worktree under `C:\my-driver-work\p56`, now removed).
The user's question: "have we made an estimate of the system requirements of the app and whether its too much for mid range phones or not?"

Tags: **[measured]** run on an emulator or read from a built file; **[code]** read from code with file:line; **[web]** from a search result (see §1; most pages were not opened); **[inferred]** my reasoning, no run behind it.

## 0. Answer in five lines

1. No estimate existed. The repo had targets only (ADR-001 L125: base install under 40 MB, PSS under 90 MB, cold start under 5 s, "targets, not measurements", L127; `md-x-size` never run).
2. **Budget phone (4 GB, PKR 27-41k): fits** on RAM, storage and processor by emulator evidence. **Mid-range (6-8 GB, PKR 43-50k): fits easily.** The 1-2 GB Go-class floor that ADR-001 D10 names: **tight** on RAM (no such phone is in the 2026 retail guides I read, all are 4 GB or more).
3. Memory is higher than the repo's 90 MB line once the WebView is counted: the driver's first page costs **67-79 MB** in the app process plus **40-48 MB** in the WebView renderer process = **about 109-127 MB** PSS [measured]. The role screen alone is 29 MB.
4. Size: the release APK with all three ABIs is **42.7 MB**, 2.7 MB over the 40 MB line, only because the emulator's x86_64 libraries (11.5 MB) are in it. An arm64 phone gets **about 24.0 MB** (armeabi-v7a **about 21.1 MB**) if the store delivers per ABI [measured file sizes, computed split].
5. What the numbers cannot say: **battery, OEM background killers and heat** (the on-duty phone asks for GPS every second and an accelerometer at about 50 Hz for a whole shift). Those need the user's own phone test. Emulator times do not transfer to phones.

## 1. Reference phones (item 1)

The product's market is Pakistan (`docs\product\DEFINITION.md:39` A1 "Launch in Pakistan", L197). Sources: Daily Pakistan guides of 2026-10-07 and 2026-05-09 (pages fetched in this run), and search-result summaries for the rest (pages not opened: [web], treat as unverified). Prices are PKR retail and move often. No web query carried a project name, path or code.

| Class | Typical phone (price PKR) | RAM / storage | SoC | Android shipped | Source |
|---|---|---|---|---|---|
| **Budget** (the likely driver phone) | Samsung Galaxy A07 4 GB/64 GB (27,500-39,999 by seller) | 4 GB / 64 GB | Helio G99 | 15 | search summaries of urdupoint / phoneworld / whatmobile pages; Daily Pakistan 2026-10-07 lists it "below 40,000" |
| | Infinix Smart 20 4 GB/64 GB (official about 39,000, market 36-37k) | 4 / 64 | Helio G81 | not stated | Daily Pakistan 2026-10-07 |
| | Honor X5c Plus (about 35-37k) | 4 / 128 | Helio G81 | not stated | Daily Pakistan 2026-10-07 |
| | ZTE A56 (about 30k) | 4 / 128 | Unisoc (model not named) | not stated | Daily Pakistan 2026-10-07 |
| | Tecno Spark Go 3, Itel City 200, Redmi A7 Pro, Realme C100i | not stated | Unisoc T7250 | not stated | Daily Pakistan 2026-10-07 |
| **Mid-range** (the typical owner phone) | Tecno Spark 50 (43,999) | 6 GB (+12 GB "extended" virtual) / 128 GB | Helio G81 | 16 (HiOS 16) | Daily Pakistan 2026-05-09; ProPakistani summary for Android 16 |
| | Infinix Hot 60i (45,000) | 8 / 256 | not stated | not stated | Daily Pakistan 2026-05-09 |
| | OPPO A6x (about 47,000) | 6 / 128 | not stated | not stated | Daily Pakistan 2026-05-09 |
| | Itel Super 26 Ultra (about 50,000) | 8 / 256 | not stated | not stated | Daily Pakistan 2026-05-09 |
| | Samsung Galaxy A16 (54,999), A26 (73,500-94,999) | 4-8 GB | Helio G99 / Exynos 1380 | 14 / 15 | search summary; sources disagree on the A16 chipset |
| **Floor** (ADR-001 D10, not in the 2026 guides) | Go-class | 1-2 GB / 16-32 GB | entry Unisoc/MediaTek | Android Go | `docs\architecture\adr\ADR-001-client-technology.md:36, 125` |

- Market structure [web, summary only; the Business Recorder page returned 403]: Q2 2025 unit share Transsion (Tecno, Infinix, itel) 44 %, Xiaomi 18 %, Vivo 17 %, Samsung 10 %, Oppo 6 %; 95 % of sales through small shopkeepers. So the likely phones are Transsion and Chinese-brand 4 GB / Helio G81-G99 / Unisoc T7250 devices.
- Google's Android 15 rules push phones with 3 GB or less to the Go edition [web, Android Authority / Android Central summaries; the 3 GB point is disputed between sources]. Retail guides list nothing under 4 GB, so the 1-2 GB floor is mostly old or second-hand phones.
- **Mid-range in Pakistan is cheap**: the 2026 "mid-range" guide tops out near PKR 50,000. A true Western mid-range phone (8 GB, Snapdragon 7-series) is above this class and heavier than anything the app has to run on.
- WebView: it is a Play-updated package, so a phone with the Play Store usually runs a recent Chromium whatever its Android version [inferred, not sourced]. The emulator image has WebView 124.0.6367.219 [measured], older than a current phone's.

## 2. Static figures (item 2)

### 2.1 Package and install size [measured]

Build: `assembleRelease`, **release**, unsigned, `isMinifyEnabled = false` (`android/app/build.gradle.kts:51`), three ABIs (`:23`). `generateReleaseLintVitalReportModel` failed with a task-dependency error (the `dependsOn(copyUiAssets)` at `:102` matches `...LintReportModel`, not `...LintVitalReportModel`), so the lint-vital tasks were skipped with `-x`; the APK is unaffected. That is a defect in the build script: `assembleRelease` without `-x` fails at the tip. Signed afterwards with the debug key for the emulator only.

| Item | MB (10^6 B) | Note |
|---|---|---|
| `app-release-unsigned.apk`, all 3 ABIs | **42.74** (42,736,311 B) | signed copy 42,788,698 B |
| minus x86_64 libraries (emulator only) | 31.23 | arm64 + armeabi-v7a fat APK |
| **per ABI, computed** arm64-v8a | **24.02** | 42.74 - 11.51 - 7.21 |
| **per ABI, computed** armeabi-v7a | **21.11** | 42.74 - 11.51 - 10.12 |
| dex (2 files, no code shrinking) | 11.93 | about half of the arm64 figure |
| native, arm64-v8a / armeabi-v7a / x86_64 | 10.12 / 7.21 / 11.51 | all stored uncompressed (extractNativeLibs off) |
| `libmd_ffi.so` (the Rust core) | 4.98 / 3.83 / 5.43 | arm64 / v7a / x86_64 |
| `libbarhopper_v3.so` (ML Kit QR) | 4.95 / 3.24 / 5.91 | `libjnidispatch.so` 0.17 / 0.12 / 0.12 |
| UI pages (owner 14 files, driver 13 files) | 0.14 + 0.10 compressed (0.84 uncompressed) | `assets/owner-ui`, `assets/driver-ui` |
| ML Kit barcode models | 0.88 | bundled, no download |
| **Installed** on the emulator (`du /data/app/...`) | **42.2** (42,212 KB) | `base.apk` 41.8 MB + 0.4 MB odex; libraries are not extracted |
| App data right after install / after the driver page ran | 0.5 / 5.8 | WebView cache and profile |

Against ADR-001 D10 (40 MB base install): universal fails by 2.7 MB, arm-only and per-ABI pass. A 40 MB check for the base install is `md-x-size` / `size_inv_004`, gated by `MD_ANDROID=1` and never run. Installed size on a real arm64 phone is a split APK or the fat APK, depending on how it is shipped; Play delivers per ABI (D11 plans an AAB, `ADR-001:126-131`) [inferred]. The odex will grow once the system's background dexopt runs (profile-guided compile); not measured.

### 2.2 What downloads after install

| What | Size | Basis |
|---|---|---|
| Road tiles and place index (`MapPacks.fetch()` once after sign-in, retried up to 3 times) | **unmeasured**; a file may be up to 64 MiB (`crates/md-maps/src/road_pack.rs:19`), a manifest up to 20,000 files (`crates/md-client/src/packs.rs:33`); no real Pakistan pack has been built; ADR-003 OR-3 says "not measured"; the only basis is the 151 MB Pakistan PBF | `android/app/.../w3/W3.kt:62-82` [code] |
| Face model | **0 today**: no LiteRT library and no model is in the APK; the crate `md-face-litert` is not wired into the build. Target bundle about 15 MB (`ADR-001:201`, FACE-14) | APK file list [measured] |
| On-device reading models (receipts, meters) | **0 today**; target about 25 MB (`EDGE-AI-SOLUTIONS.md:257`), held | [target, not built] |
| Planned total after install | **about 40 MB (face + reading models) plus the map packs, unmeasured** | sum of the two targets above [inferred] |

### 2.3 Permissions, service, cadence [code]

- Manifest permissions (`AndroidManifest.xml:5-18`): INTERNET, ACCESS_NETWORK_STATE, CAMERA, POST_NOTIFICATIONS, ACCESS_FINE_LOCATION, ACCESS_COARSE_LOCATION, ACTIVITY_RECOGNITION, REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, FOREGROUND_SERVICE, FOREGROUND_SERVICE_LOCATION, **ACCESS_BACKGROUND_LOCATION**. The merged manifest adds WAKE_LOCK, RECEIVE_BOOT_COMPLETED, USE_BIOMETRIC, USE_FINGERPRINT [measured, `aapt2 dump badging`]. Needs Google Play services for the location client (`build.gradle.kts` play-services-location 21.3.0).
- Foreground service: `.duty.DutyService`, type `location` (`AndroidManifest.xml:70-72`); `startForeground` at `duty/DutyRuntime.kt:192`; started by the Start-duty tap or an owner's find signal; not sticky (`START_NOT_STICKY`, `:194`).
- Location request on duty (`duty/Cadence.kt:18-20`, `duty/DutyPlatform.kt:80-82`): **moving: HIGH_ACCURACY every 1 s**; stopped: BALANCED every 5 min; an open find session: HIGH every 5 s on or off duty, at most 15 min (`duty/FindSession.kt:83`); off duty with no find: nothing.
- Accelerometer on while on duty and moving: `SENSOR_DELAY_GAME`, about 50 Hz (`DutyPlatform.kt:101`) [rate is Android's documented game delay, inferred]. A 1 s main-thread tick runs while the service lives (`DutyRuntime.kt:84`). Each fix on duty makes one `traffic_fix` FFI call (`DutyRuntime.kt:126`; at most 5,000 fixes held in memory, `crates/md-ffi/src/x_driver_cycle.rs:307`).
- Sync (both roles): on open, after each accepted write, **every 60 s while the app is in front** (`duty/FrontPull.kt:41`), and **every 15 min through WorkManager** with a network constraint (`Sync.kt:19`); no push.

### 2.4 Data per hour of polling [estimated from code; no server was run]

Round shape: driver = upload (only if records wait) + GET pay-book + GET workflow + GET outbox + GET driver-feed (4 or more GETs; `x_driver_cycle.rs:176-183`). Owner = upload + one cursored GET of records (`crates/md-client/src/device.rs:452-465`). The pay-book and workflow GETs carry **no cursor**, so every round reads them whole, and the bytes per round grow with the book [code]. Assumptions [inferred]: an empty answer costs about 1 KB including headers; a new TLS connection about 4 KB; no body larger than a few hundred bytes.

| Case | Rounds/h | Driver | Owner |
|---|---|---|---|
| App in front (60 s pull) | 60 | about 0.5 MB/h with empty lists; **grows with history** (a 100 KB pay-book would be about 6 MB/h) | about 0.3 MB/h |
| Phone in pocket on duty (15 min worker) | 4 | about 40 KB/h | about 20 KB/h |
| Trip speeds (driver, moving) | with each round | at most 200 summaries per post (`x_driver_cycle.rs:310`), about 20 KB or less | none |

Even the worst plausible figure is a few MB per hour; data is not a constraint, except that the full re-read of the pay-book and workflow is worth fixing before the books grow.

## 3. Emulator measurements (item 3)

Reuse of installed images: `system-images;android-35;google_apis;x86_64` only (the SDK's one image). **Nothing was downloaded**, so every class runs API 35 (a budget phone's real Android 13-15 is not shaped). Three private AVDs in `C:\my-driver-work\p56\avd` (removed): same image, hardware-accelerated (WHPX), headless, `-gpu swiftshader_indirect`, 4 cores, no snapshot. Run one at a time, release APK installed, measured with `adb shell am start -W` and `dumpsys meminfo <pid>`. The role screen and owner sign-up screen are native views (no WebView); the driver's first page (the Main activity, a WebView) is what the other numbers call "driver page". Owner pages past sign-up could not be reached (sign-up is being repaired): part 2.

| Shape | RAM (kernel MemTotal) | Screen | Cold start to role screen, `TotalTime` ms, 6 runs (sorted) | Median |
|---|---|---|---|---|
| Floor (Go-class stand-in) | 2 GB (2,531,952 kB) | 720x1600 @280 | 722, 723, 777, 1013, 1103, 1189 (page cache dropped) | **895** |
| Budget | 4 GB (4,013,932 kB) | 720x1600 @280 | 306, 308, 308, 360, 400, 505 (**page cache not dropped**, the root step came later) | **334** |
| Mid-range | 8 GB (8,136,556 kB) | 1080x2400 @420 | 395, 441, 481, 496, 582, 602 (page cache dropped; an earlier unrooted run without the drop: 359-803, median 465) | **489** |

Limits of these times: they run on this PC's x86 processor under hardware virtualisation, so a real budget phone (Helio G81, Unisoc T7250, Cortex-A55 class) will be slower by a factor I have not measured. They show the app does no work before its first screen that scales with RAM; they do not predict phone times against the 5 s line. The 2 GB shape is about 1.8x slower than the 8 GB shape (895 against 489 ms medians, both with the page cache dropped; the 4 GB figure is not comparable because its cache was warm), which hints at memory pressure and is the one thing here that may transfer qualitatively.

Driver page, cold start to the first WebView frame [measured; page cache dropped]: launcher `TotalTime` then the Main activity "Displayed" time (it is shown after the launcher routes): floor 356-526 + 566-606 ms; budget 290-519 + 407-644; mid-range 309-542 + 613-689. About 0.9-1.2 s in all. First frame, not the finished page.

**Memory (PSS, MB, `dumpsys meminfo`, TOTAL PSS)**

| Screen | Floor 2 GB | Budget 4 GB | Mid 8 GB |
|---|---|---|---|
| Role screen (app process) | 29.3 | 28.6 | 28.6 / 29.1 (two runs) |
| Owner sign-up screen (native) | 35.9 | 35.3 | 35.4 / 35.6 |
| Driver page (WebView), app process | 68.5 | 71.3 at 10 s, 67.0 at 100 s | 67.9 / 79.0 |
| Driver page, WebView renderer process | 40.2 | 42.7 | 41.2 / 47.9 |
| **Driver page, app + renderer** | **108.6** | **110-114** | **109-127** |
| Shared WebView service processes (system, shared by every app using WebView) | | 15.3 + 7.3 | |
| System used RAM with the page open (bare system image) | 1.54 GB of 2.53 | 1.85 of 4.0 | 1.73 of 8.1 |

Role-screen breakdown (budget): Java heap 2.1, native heap 9.2, code 9.4 MB. The ADR's "PSS under 90 MB" is met by the app process alone (67-79 MB), not by app plus renderer (109-127 MB); ADR-001 L145 once assumed "no WebView", so the line was set before the WebView was chosen. Graphics memory reads 0 (software GL on the emulator), so GPU memory on a phone is **not** in these numbers. The owner's WebView pages (0.5 MB of assets, similar in kind) were not measured; I expect a figure close to the driver page [inferred; part 2 records it after sign-up].

## 4. The estimate (item 4)

### 4.1 Per class

| Class | RAM | Storage | Processor | Data | Battery on duty | **Verdict** |
|---|---|---|---|---|---|---|
| **Budget 4 GB** | **fits**: app plus renderer about 110-127 MB of about 2.5-3 GB free to apps [measured; free share inferred] | **fits**: 24 MB download per ABI (42.7 MB fat), 64-128 GB phone | **fits** on emulator (0.3-0.6 s role screen, 0.9-1.2 s driver page); phone figure unmeasured | **fits** (about 0.3-0.5 MB/h in front, tens of KB in pocket) | **unknown** (see 4.3) | **FITS**, battery unproven |
| **Mid-range 6-8 GB** | **fits**: same 110-127 MB of 5-7 GB | **fits** | **fits** | **fits** | **unknown**; the larger battery (5,000-7,000 mAh listed) helps, the same GPS/sensor cost applies | **FITS** |
| **Floor 1-2 GB Go-class** | **tight**: 2 GB shape ran with 1.2 GB free and cached, but a real 2 GB phone has a heavier vendor skin and a smaller free share; the renderer is the first process Android kills [inferred]; cold start about 1.8x slower than the 8 GB shape on the same host | **fits** | **tight** (the 2 GB shape was the slowest) | **fits** | **unknown** | **TIGHT**; not a retail class in 2026 |

None is "too heavy" on the numbers I could measure. The limit that decides the question is the on-duty battery and the vendor background killers, which this session could not measure.

### 4.2 The three biggest costs and what would cut each

1. **On-duty tracking (battery, CPU wake-ups): GPS HIGH accuracy every second while moving, accelerometer at about 50 Hz, one FFI call and one tick per second, all for a whole shift** (`Cadence.kt:18`, `DutyPlatform.kt:80-82, 101`, `DutyRuntime.kt:84, 126`) [code]. The stored trail keeps about one fix in five (`Cadence.kt:12` comment), so the phone asks for about five times the fixes it keeps. Android's own guidance says intervals of a few seconds belong to foreground use and high accuracy "may cause significant battery drain" ([Android developer docs](https://developer.android.com/develop/sensors-and-location/location/battery), search summary; no mA figure was found). Cuts: ask at 2-5 s while moving (matches what is stored); read the accelerometer at the normal rate or batch it; run the tick only on change; keep the 5 min balanced mode for stops (already done). Size of saving: unmeasured; the user's phone test settles it.
2. **WebView memory: 109-127 MB against 29 MB for a native screen.** Of this, about 40-48 MB is the renderer process and about 30-40 MB is the WebView's code and heap inside the app process [measured]. Cuts: keep the WebView alive only while a page is on screen (let the activity release it when the app goes to the background; the duty service needs no page); lazy-load pages by role (both roles' pages are already split in assets); measure the owner page before promising anything. Replacing pages with native screens would cut the most but changes the architecture (ADR-001 once said no WebView).
3. **Downloads after install and the install itself: planned about 40 MB of models plus unmeasured map packs on top of a 24 MB app.** Today only the map packs download and only after sign-up; face and reading models are not in the build. Cuts: build one real Pakistan pack and measure it before the rest (OR-3); turn on R8 and resource shrinking (the 11.9 MB dex is half the per-ABI APK and nothing is shrunk, `build.gradle.kts:51`); drop the x86_64 libraries from release builds (11.5 MB); the bundled ML Kit QR library (4.95 MB on arm64) could be replaced by a smaller decoder if size ever binds. The size gain from R8 is not measured here.

Also found: the release build fails at the tip without skipping the lint-vital tasks (§2.1), and the pay-book and workflow re-read in full on every round (§2.4).

### 4.3 What only a real phone shows (the user's own phone test is that evidence)

Per the orchestration rule "code yields candidates, device evidence yields conclusions" (`ORCHESTRATION.md:160`):

- **Battery drain per hour on duty** (moving and stopped), with the screen off; use `adb shell dumpsys batterystats --reset` before and `dumpsys batterystats` after a one-hour drive, or the phone's own battery page.
- **OEM background killers** (Transsion HiOS, Xiaomi, Oppo, Vivo): whether the foreground service and the 15-minute worker survive with the screen off for a shift, with and without the battery-optimisation exemption the app asks for (`REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`). Emulators have none.
- **Heat and throttling** after an hour of GPS plus the sensor on a plastic-body phone in a dashboard mount.
- **Cold start and page speed** on a real Helio G81 / Unisoc T7250 phone; memory under other apps' pressure (does the renderer get killed?); GPU memory; the real installed size of the split APK.
- **GPS fix quality and the 1 s cadence** in a moving car (the emulator gives no fixes at all).

### 4.4 Against the user's yardstick (added 2026-12-10, after the orchestrator relayed it)

The user's words, which outrank the brief: "it has to be light on the user's phone so that if the user has a cheap phone, the driver or the owner, either one, the app still works good perfectly and it doesn't require too much phone resource to actually use the app properly." So both roles are judged on the **budget class (4 GB, Helio G81/G99/Unisoc T7250)**, and a 2 GB phone is the stress case.

| | Owner app | Driver app |
|---|---|---|
| RAM | native screens 29-36 MB [measured]; WebView pages **not yet measured** (sign-up is being repaired); expected close to the driver page, about 105-125 MB with the renderer [inferred] | 109-127 MB on the driver page [measured] |
| Storage | same APK: about 24 MB per ABI | same |
| Background work | none on its own: a 60 s pull in front, a 15 min worker, one cursored GET per round (`device.rs:452-465`); the only location use is an open find session, HIGH every 5 s for at most 15 min (`FindSession.kt:83`) [code] | a foreground location service for the whole shift, GPS 1 s, accelerometer about 50 Hz, one FFI call per fix, 4+ GETs per round [code] |
| Data | tens of KB/h to 0.3 MB/h [estimated] | tens of KB/h to 0.5 MB/h, growing with the pay book [estimated] |
| Battery | **light by design**; no measurement needed beyond a quick check | **the one unproven cost**; decides "works perfectly" |
| Verdict on a 4 GB budget phone | **fits** (provisional until the owner pages are measured in part 2) | **fits on RAM, storage, data; battery unproven and the most likely thing to fail the yardstick** |

What would make each item fit if it does not (options for the orchestrator and the architects; none is decided here):

1. **Driver battery (the main risk).** (a) Request GPS every 2-5 s while moving instead of 1 s: the stored trail keeps one fix in five anyway (`Cadence.kt:12`). (b) Read the accelerometer at the normal rate or batched (`DutyPlatform.kt:101`), or use only the activity-recognition transitions already requested (`DutyPlatform.kt:105-119`). (c) Drop the 1 s main-thread tick when nothing changes (`DutyRuntime.kt:84`). (d) **Move work to the server:** today each fix is map-matched and summarised on the phone (a road pack of unmeasured size plus one FFI call per second, `x_driver_cycle.rs:298-360`); the phone could instead send fixes in batches every 30-60 s and the server do the matching, which also removes the road-pack download from the driver's phone. This trades phone CPU and storage for data (a few KB per minute) and needs the traffic design (ADR-003) to allow it. All four are unmeasured savings; only the user's phone can size them.
2. **WebView memory on a 2 GB phone.** (a) Release the WebView when the app is not in front; the duty service needs no page. (b) A lighter UI layer for the screens a driver uses most (duty screen, pay) as native views: native screens cost 29-36 MB against 68-79 MB for the first WebView page, a saving of about 40 MB in the app process plus the 40-48 MB renderer. This changes the architecture (the pages are the same HTML for the prototype) and is the largest single memory cut. (c) Keep the page set small; the pages are only 0.84 MB, so the baseline WebView cost, not the page, dominates.
3. **Download and install size.** Ship per-ABI splits (arm64 24 MB, armeabi-v7a 21 MB instead of 42.7 MB), drop the x86_64 libraries from release builds (-11.5 MB), turn on R8 and resource shrinking (the 11.9 MB dex is half the per-ABI APK and nothing is shrunk, `build.gradle.kts:51`; saving unmeasured). Moving traffic matching to the server (item 1d) also removes the map-pack download from the driver phone.
4. **Sync data.** Add a cursor or a "changed since" to the driver's pay-book and workflow reads (`x_driver_cycle.rs:176-177`), or let the server answer 304 / an empty delta; otherwise bytes per round grow with history. Raise the foreground pull from 60 s only if the 2-minute urgent target (WATCH-006) allows.

Proposed pass bars for the budget class, for the orchestrator to accept or change [inferred, not from any source]: app plus renderer at most 150 MB PSS on a 4 GB phone and 120 MB on the 2 GB shape; driver page first frame at most 3 s on the user's phone; battery drain on duty at most a figure the user names per hour (the repo has none); the service and 15-minute worker alive after a full shift with the screen off.

Part 2 on the user's USB phone (when the orchestrator says it is connected) can give, with no emulator caveat: `dumpsys meminfo` of the app and the WebView renderer on the owner and driver pages, `am start -W` cold start, installed size per ABI (`pm path` and `du`), `dumpsys batterystats` over an on-duty hour, `dumpsys gfxinfo` for jank, and `dumpsys activity` after the screen has been off for 30 minutes to see whether the service survived.

## 5. Method notes and what was left out

- Emulators: `p56-floor` (2 GB), `p56-budget` (4 GB), `p56-mid` (8 GB), created from the one installed API 35 image; deleted. No emulator, qemu or adb process was left; the Gradle daemon was stopped; the worktree was removed. C: had 22.9 GB free at the end of the runs (it was 39 GB at the start; other sessions also write there) and 28.2 GB after removing my files.
- Heavy commands (cargo ndk, Gradle) ran through `.harness\bin\kit-queue.exe` (label `p56-phone-requirements`). The cargo build reused the shared `C:\my-driver-work\target-android-lib` cache and added artifacts for this worktree's path there.
- The budget role-screen cold starts did not drop the page cache (root came after); the mid-range first run likewise (kept for comparison); the floor and second mid-range runs did.
- Logs and the measuring script: `C:\Users\User\AppData\Local\Claude-Data\claude_pzs8sxrjxfjjc\side-session-notes\local_af5c18e1-01c7-48c9-890e-3641fafe3842\p56-logs\`.
- Not done: no battery or CPU-frequency measurement; no server was run, so sync data is estimated; no owner page past sign-up (part 2); no real phone.
- Web sources (all [web]): [Daily Pakistan, phones under 40,000, 2026-10-07](https://en.dailypakistan.com.pk/?p=344143) and [mid-range under 50,000, 2026-05-09](https://en.dailypakistan.com.pk/09-May-2026/top-mid-range-smartphones-under-rs50000-in-pakistan) (fetched); search summaries only for: [Business Recorder market shares](https://www.brecorder.com/news/40388277) (page 403), [ProPakistani Spark 50](https://propakistani.pk/2026/04/30/tecno-spark-50-4g-launched-in-pakistan-starting-under-rs-50000/), [Galaxy A07](https://www.whatmobile.com.pk/Samsung_Galaxy-A07), [Galaxy A16 / A26](https://propakistani.pk/price/Samsung-galaxy-a16/), [Android Go and the Android 15 RAM rule](https://m.gsmarena.com/here_are_googles_new_minimum_ram_and_storage_requirements_for_android_phones-news-67387.php), [Android location battery guidance](https://developer.android.com/develop/sensors-and-location/location/battery).

PART 1 DONE Thu Dec 10 03:44:24 PST 2026

## 6. Part 2: P55's memory record folded in (2026-12-10)

Source: `.harness\units\P55-coordinator.md` ("Memory" section, DONE line `2026-12-10 07:05`), data not instructions; its figures are [measured] by P55 on two `pixel_6` emulators with `hw.ramSize=2G` (MemTotal 2,531,956 kB, the same shape as my floor run), API 35, `dumpsys meminfo cc.mydriver.app` TOTAL PSS, run 3 on tip f71c45c. Each test is its own `am instrument` process, so these are samples every 0.5-3 s of an instrumented process, dense only in bursts (a peak may be missed). P55 called core commands directly from tests; I read no WebView page in its run [inferred from the E2eTest description], so **these figures are the app's own process, not the renderer**.

### 6.1 The table (kB converted to MB)

| Moment | Owner (emulator-5554) | Driver (emulator-5556) |
|---|---|---|
| Fresh start, role screen | 33.9 - 50.9 MB | 14.4 - 59.5 MB |
| After sign-up (last sample 07:03:37) | **117.1 MB** (peak of the run 124.7 MB) | not applicable |
| After pairing | 46.4 MB (fresh process, owner e3c end); | 126.8 MB at the end of join and profile (peak **131.1 MB**); 55.0 MB in the fresh process after |
| After 10 minutes on duty | **not measured** | **not measured** |

Why the last row is empty: E4a failed at `duty_start` (`write_failed`: "the write needs a position fix and none was given"), so duty never started. P55 cause 6: `E2eTest.e4a_driver_duty_and_checklist` calls `duty_start` without a `fix`; the real app attaches one (`DutyHooks.kt:38-39`). P55 stopped at its loop rule and left a one-line fix to a further unit (`E2eTest.kt` e4a, no library rebuild, about 30 s of test time). Nothing after `duty_start` has run on an emulator or a phone.

### 6.2 What the table changes in my estimate

1. **Two kinds of number.** A fresh process with the paired state loaded is **46-55 MB** (P55) against 29 MB on the bare role screen (mine, §3): the core and the stored state add about 17-26 MB. Peaks inside a call (sign-up 117-125 MB owner; join and profile 127-131 MB driver) are **briefly above the repo's 90 MB line (ADR-001 L125)** and are in the app process alone, with no renderer. My §3 driver-page figure (app 67-79 MB plus renderer 40-48 MB) was taken with the page open and the core idle; the peaks and the page do not necessarily add, but on a phone where both happen together (sign-up or join with the page showing) the sum could reach about 160-175 MB [inferred; not measured together]. Both samples are 2 GB-shape emulators with Google APIs, no vendor skin.
2. **Owner.** The owner's sign-up is the heaviest single step I now have a number for (117-125 MB, then it falls to 46 MB once the call ends). That is a short spike, not a resident cost. Resident owner cost after pairing: **46 MB core (P55) plus an unmeasured owner WebView page** (I expect about 105-125 MB with the renderer, §4.4 [inferred]). On a 4 GB budget phone, about 2.5-3 GB free to apps (§4.1), this still **fits**; on a 2 GB phone it is **tight** during sign-up only if the page and the call overlap.
3. **Driver.** After pairing the driver's resident cost is 55 MB core plus the page (§3: 109-127 MB total for app and renderer). The join-and-profile spike (131 MB peak) is again brief. **On duty is the missing number**: the code bounds the trail in memory to 5,000 fixes (`x_driver_cycle.rs:307`) and runs one FFI call per second, so memory should grow slowly and then level off [inferred from the cap, not measured]; whether it levels, and how much the foreground service, GPS listener and accelerometer add, is exactly what the 10-minute column was for.

### 6.3 Verdict against the user's yardstick (budget class, 4 GB)

| | Owner | Driver |
|---|---|---|
| Memory | **fits** (resident about 46 MB core plus one page; sign-up spike 117-125 MB, brief) | **fits** on the numbers I have (resident 55 MB core plus page; join spike 131 MB, brief); **on duty: not measured** |
| Install, data | fits (§2) | fits (§2) |
| Battery | light by design, still unmeasured | **unproven and the likeliest failure** (§4.2 item 1) |
| Overall | **FITS**, provisional on the owner page being measured | **FITS on memory, storage and data; duty memory and battery unproven** |

What would make a failing item fit is in §4.4 (relax GPS to 2-5 s, lower or batch the accelerometer, drop the idle tick, server-side map matching, release the WebView in the background, native screens for the busiest driver pages, per-ABI splits, R8, delta reads). Nothing in P55's table needs a new item on that list; it adds one measurement to ask for: release memory after a call returns (the 117-131 MB peaks) if the 2 GB phone is to be supported, since a heap that high on a 2 GB phone is where the system starts to kill background processes [inferred].

### 6.4 What is still open

- **The 10-minute duty column**: needs P55's cause 6 fixed (one line in `E2eTest.kt` e4a: add a `fix` with `lat` and `lng` in the shape `GnssFix.toCommandJson()` makes), then a re-run that keeps the app process alive (for example `am start` of the launcher after the instrumented run) so `dumpsys meminfo` can be sampled for 10 minutes. Not done here: it is not my task, and a unit on `E2eTest.kt` belongs to the owning coordinator.
- **The user's USB phone**: not connected as of this writing, so no real-phone measurement was taken. The list in §4.4 ("Part 2 on the user's USB phone") stands.
- **The owner's WebView pages and the owner on a real phone** remain unmeasured by me (the emulator owner flow was blocked by P55's causes 1 and 5 until now; both are fixed and landed on `build`).

DONE Thu Dec 10 07:05:57 PST 2026
