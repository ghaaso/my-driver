# P58p phones: read of P56 phone requirements
Input: .harness\units\P56-phone-requirements.md (223 lines). Has a DONE line: L222 "DONE Thu Dec 10 07:05:57 PST 2026"; "PART 1 DONE" at L182. File mtime 2026-12-10 07:06:17 +0500 (32,320 B). (An earlier version of this file said P56 was absent; it was written while I ran.) No hop to other files. Tags: [m]=measured, [c]=code, [w]=web summary, [i]=inferred (as P56 L6).

## 1. Reference phones (L16-37)
Market Pakistan (L18). Budget (likely driver phone, L22-26):
- Samsung Galaxy A07, 4 GB/64 GB, Helio G99, Android 15, PKR 27,500-39,999 [w]
- Infinix Smart 20, 4/64, Helio G81, PKR ~39,000 official, 36-37k market
- Honor X5c Plus, 4/128, Helio G81, ~35-37k
- ZTE A56, 4/128, Unisoc (unnamed), ~30k
- Tecno Spark Go 3, Itel City 200, Redmi A7 Pro, Realme C100i: Unisoc T7250, RAM not stated
Mid-range (L27-31): Tecno Spark 50 6 GB (+12 GB virtual)/128, Helio G81, Android 16, PKR 43,999; Infinix Hot 60i 8/256, 45,000; OPPO A6x 6/128, ~47,000; Itel Super 26 Ultra 8/256, ~50,000; Galaxy A16 (54,999; Helio G99 or other, sources disagree, Android 14), A26 (73,500-94,999; Exynos 1380; Android 15), 4-8 GB.
Floor (L32): Go-class 1-2 GB / 16-32 GB, entry Unisoc/MediaTek, Android Go (ADR-001:36, 125); not in 2026 retail guides.
Not stated anywhere in P56: CPU cores/GHz, screen size/density of the real phones, GPU, OEM battery-saver notes by brand.
Market (L34, [w], Business Recorder page 403): Q2 2025 share Transsion 44 %, Xiaomi 18 %, Vivo 17 %, Samsung 10 %, Oppo 6 %; 95 % of sales via small shopkeepers. Android 15 pushes <=3 GB phones to Go (L35, disputed). Battery sizes listed 5,000-7,000 mAh (L126).
OEM notes: only a to-test list, no behaviour recorded: Transsion HiOS, Xiaomi, Oppo, Vivo background killers; whether foreground service and 15-min worker survive screen-off (L144). Emulators have none.
Emulator WebView 124.0.6367.219 [m] (L37).

## 2. App cost (all emulator or file or code; no phone)
Tool: adb shell am start -W; dumpsys meminfo <pid>; aapt2 dump badging; du; image system-images;android-35;google_apis;x86_64 only (API 35 for every shape), WHPX, -gpu swiftshader_indirect, 4 cores, headless, no snapshot (L93).
APK/install [m] (L45-58): release unsigned, all 3 ABIs 42.74 MB (42,736,311 B); minus x86_64 31.23; per-ABI computed arm64-v8a 24.02, armeabi-v7a 21.11; dex 11.93; native arm64/v7a/x86_64 10.12/7.21/11.51; libmd_ffi.so 4.98/3.83/5.43; libbarhopper_v3.so 4.95/3.24/5.91; UI pages 0.14+0.10 compressed; ML Kit models 0.88; installed on emulator 42.2 MB (42,212 KB); app data after install 0.5, after driver page 5.8 MB. Minify off (build.gradle.kts:51). assembleRelease fails at tip without -x lint-vital tasks (L43).
RAM PSS [m] (L105-117), MB, floor 2 GB / budget 4 GB / mid 8 GB:
- Role screen app process: 29.3 / 28.6 / 28.6, 29.1
- Owner sign-up screen (native): 35.9 / 35.3 / 35.4, 35.6
- Driver page app process: 68.5 / 71.3 (10 s), 67.0 (100 s) / 67.9, 79.0
- Driver page WebView renderer: 40.2 / 42.7 / 41.2, 47.9
- App + renderer: 108.6 / 110-114 / 109-127. Shared WebView service processes 15.3 + 7.3 (budget).
- Role screen budget: Java heap 2.1, native heap 9.2, code 9.4. Graphics memory reads 0 (software GL).
- System used RAM with page open: 1.54 of 2.53 GB / 1.85 of 4.0 / 1.73 of 8.1.
P55 fold-in (L184-203; P55's 2 GB pixel_6 emulators, API 35, app process only, sampled 0.5-3 s): owner fresh 33.9-50.9; after sign-up 117.1 (peak 124.7); after pairing 46.4. Driver fresh 14.4-59.5; after join/profile 126.8 (peak 131.1); fresh process after 55.0. After 10 min on duty: NOT measured (E4a failed at duty_start, L197). P56 inferred sum could reach ~160-175 MB (L201).
Startup [m] (L95-103), TotalTime ms to role screen, 6 runs: floor 722,723,777,1013,1103,1189 median 895 (cache dropped); budget 306,308,308,360,400,505 median 334 (cache NOT dropped); mid 395,441,481,496,582,602 median 489 (cache dropped). Driver page first frame: launcher + Main "Displayed": floor 356-526 + 566-606; budget 290-519 + 407-644; mid 309-542 + 613-689; about 0.9-1.2 s. Host x86 PC, will differ on phones.
CPU: not measured (L179 no CPU-frequency measurement). Battery per hour: not measured; no mA figure found. Frame/jank: not measured (gfxinfo only planned, L171). Heat: not measured.
Duty cost, code [c] (L71-77): GPS HIGH every 1 s moving (Cadence.kt:18-20, DutyPlatform.kt:80-82); stopped BALANCED 5 min; find session HIGH 5 s up to 15 min (FindSession.kt:83); accelerometer SENSOR_DELAY_GAME ~50 Hz (DutyPlatform.kt:101); 1 s tick (DutyRuntime.kt:84); 1 traffic_fix FFI call per fix (:126), 5,000 fixes cap (x_driver_cycle.rs:307); foreground service type location, START_NOT_STICKY; pull every 60 s in front, WorkManager every 15 min.
Network [i, no server run] (L83-89): driver in front ~0.5 MB/h (empty lists; ~6 MB/h with 100 KB pay-book), pocket ~40 KB/h; owner front ~0.3 MB/h, pocket ~20 KB/h; speeds post <=200 summaries, ~20 KB. Per day not stated. Assumes 1 KB per empty answer, 4 KB per new TLS connection. Pay-book/workflow GETs have no cursor.
Storage growth: not measured. Downloads after install (L62-69): map packs unmeasured (file up to 64 MiB road_pack.rs:19, 20,000 files packs.rs:33; basis 151 MB Pakistan PBF); face model 0 today (target ~15 MB, ADR-001:201); reading models 0 today (target ~25 MB, EDGE-AI-SOLUTIONS.md:257); planned ~40 MB + packs.
Repo targets (L10): base install <40 MB, PSS <90 MB, cold start <5 s (ADR-001 L125, "targets, not measurements").

## 3. Pass bars and emulator shape
Proposed pass bars, budget class, [i], "for the orchestrator to accept or change" (L169): (a) app + renderer <=150 MB PSS on 4 GB phone; (b) <=120 MB on the 2 GB shape; (c) driver page first frame <=3 s on the user's phone; (d) battery drain on duty <= a figure the user names per hour (repo has none); (e) service and 15-min worker alive after a full shift with screen off.
How to measure (L143-146, 171): dumpsys meminfo of app and renderer on owner and driver pages; am start -W cold start; pm path + du installed size per ABI; dumpsys batterystats --reset then dumpsys batterystats after a one-hour drive (screen off); dumpsys gfxinfo for jank; dumpsys activity after 30 min screen-off for service survival.
Repo lines it cites: 40 MB install, 90 MB PSS, 5 s cold start (L10); P56 says app process alone meets 90 (67-79) but app+renderer does not (109-127) (L117).
Emulator shapes it ran (L95-97): floor 2 GB (MemTotal 2,531,952 kB), 720x1600 @280; budget 4 GB (4,013,932 kB), 720x1600 @280; mid 8 GB (8,136,556 kB), 1080x2400 @420; all 4 cores, API 35 google_apis x86_64. P56 gives no -memory flag or hw.ramSize text (P55 used hw.ramSize=2G, L186). No explicit "cheap phone" emulator proposal beyond these; it says API 13-15 budget Android is not shaped (L93) and the 2 GB shape ran 1.8x slower than 8 GB (L101).
Verdicts (L125-127, 160, 209-212): budget 4 GB FITS (battery unproven); mid FITS; floor 2 GB TIGHT; driver battery unproven and likeliest failure.

## 4. Open items and gaps it states (L139-147, 179, 195-220)
- Battery per hour, OEM killers, heat, real-phone cold start/page speed, renderer kill under pressure, GPU memory, real split-APK installed size, GPS quality at 1 s in a moving car: need a real phone.
- 10-minute-on-duty memory column empty; needs E2eTest.kt e4a fix (add fix lat/lng to duty_start), then a re-run keeping the app alive.
- Owner WebView pages not measured; owner past sign-up not reached by P56 (L93, L220).
- No server run, so sync data estimated; no CPU-frequency/battery measurement; USB phone not connected (L219).
- Map pack size unmeasured (ADR-003 OR-3); md-x-size / size_inv_004 (MD_ANDROID=1) never run (L60).
- Class API versions: only API 35 image available, nothing downloaded (L93).
- Budget cold-start cache not dropped, so 4 GB time not comparable (L98, L177).
- Release build fails without -x lint-vital (L43); R8 saving unmeasured (L135); pay-book/workflow re-read in full each round (L89).

DONE Thu Dec 10 09:37:29 PST 2026
