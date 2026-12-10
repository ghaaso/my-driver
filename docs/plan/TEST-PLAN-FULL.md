# My Driver: full test plan (simulation, emulators, cheap phones, real phone)

Deliverable of session P58-plan (kind analyse, Opus, high), successor of P58 (learning record `docs\learning\P58-learning-record.md`, cited "LR §"). Written 2026-12-10 from the clock. This is a plan; nothing in it has run. Run briefs: `.harness\briefs\P58-run-1.md` … `P58-run-10.md`.

**The user's words outrank this plan** (2026-12-10, relayed by the orchestrator):
- about 03:05: "So I guess we've done the simulation part of it, and not that fully. It has to be done fully, I suppose. And the emulation is also important. So I need you to plan that out as well."
- "I didn't consider the possibility of a household having multiple drivers, or two households sharing one driver. I mean, two households sharing one driver could be excluded for now, but a household having multiple drivers has to be taken a look in. And before recording anything, doing anything, we're gonna test how this works in emulation and see how the app behaves accordingly."
- Later: one Android phone can be plugged into this PC by USB for automated runs.
- about 03:20: "it has to be light on the user's phone so that if the user has a cheap phone, the driver or the owner, either one, the app still works good perfectly and it doesn't require too much phone resource to actually use the app properly."
- 2026-12-09 about 21:51 (from `.harness\briefs\P55-common.md` §"The user's words"): "not supposed to waste our tokens with running the whole pipeline every 2 seconds, or doing adversarial review after adversarial review". The plan therefore runs each suite once, reruns a failure only after its cause is fixed, and has no reviews (ORCHESTRATION §1 decision 10).

Inputs read through Sonnet read helpers. Their extracts are in `.harness\units\`:
- `P58p-definition.md`, cited "DEF": every DEFINITION id with its line.
- `P58p-runs-so-far.md`, cited "RUNS": what P54 and P55 ran and how.
- `P58p-code-seams.md`, cited "SEAMS": code layout and test seams.
- `P58p-machine.md`, cited "MACH": this PC and its tools.
- `P58p-phones.md`, cited "PH": P56 is not on disk yet.

## 1. Decisions

| # | Decision | Why |
|---|---|---|
| D1 | Four test layers, each used only for what it can show: **(a)** the existing crate tests and fixtures (pure rules); **(b)** a seeded, model-based simulation of whole households against the real server; **(c)** the real app on emulators; **(d)** one real phone over USB plus one short drive. | Use the lowest layer that gives the right feedback (LR §2.6, R7). Device evidence gives conclusions, code gives candidates (ORCHESTRATION §6). |
| D2 | The simulation is made complete by **extending the existing test vehicle `md-owner-host`**, not by a new framework. It gets a seed, a light reference model, operation sequences with preconditions, a fault transport, per-device clocks, a time-travel mode on a fake server clock, and shrinking of failing sequences. The PRNG is an in-house SplitMix64 (no new crate); proptest 1.12 is already in the lock if a property test needs it. | RUNS §2: md-loadsim has no seed, no clock control and no faults except a server restart. SEAMS §4: `FakeClock` and the injected `ServerClock` already exist. Model-based sequences find what fixed scenarios miss (LR §2.4, R43-R45). P55 rule: no new external crate. |
| D3 | WebView screens are driven **from the PC over the Chrome DevTools Protocol** (CDP). A script on the PC finds an element, reads its on-screen box, then taps it with `adb shell input tap` (a real touch). Native screens (sign-up, join, scan, camera) keep the existing instrumented `E2eTest` methods. System state is set through adb and the emulator console. One PowerShell runner coordinates all devices by serial. | SEAMS §2, §4: the UI is HTML in a WebView, debuggable in debug builds; Gradle has no UI Automator, Compose test or orchestrator, and adding them needs downloads. One host script can wait on conditions across devices (LR §2.3). This works unchanged on the real phone. |
| D4 | Every emulator, every simulation run and every Gradle or cargo build goes through `kit-queue` (4 slots). **One running emulator holds one slot.** So at most 4 emulators run at once, and fewer when something else heavy runs. Run P58-run-3 measures whether 4 fit in RAM, CPU and disk before any later run relies on 4. | ORCHESTRATION §4: heavy commands use the queue, never above 4. MACH: 31.1 GB RAM with WSL holding 8.1 GB, 12 cores / 24 threads, and C: had 12.5-13.5 GB free. |
| D5 | Households bigger than the emulators allow mix the two: a real-app owner on an emulator (or the phone) plus simulated drivers (`md-driver-sim`) that join with real invite codes. | It keeps the emulator count at or under 4 and still loads the owner's real screens with 3 drivers and 90 days of data. |
| D6 | **The multi-driver household runs first** (P58-run-4), with the existing tests plus CDP. It **observes and records**; where DEFINITION has no rule it asserts nothing. Nothing about multiple drivers is written into rules or code until the user has seen its record. | The user's words: "before recording anything, doing anything, we're gonna test how this works in emulation". DEF §3: no rule covers overlapping duty, a shared vehicle, or several pending join requests. |
| D7 | Video comes from screenshots stitched by ffmpeg: one clip per device, plus a side-by-side mosaic of owner and drivers in step order. Short `screenrecord` clips (≤180 s, 540p) are used only for motion segments such as a route or a live view. | It is cheap: ffmpeg is present (MACH), and on-device screenrecord costs emulator CPU and caps at 3 minutes (LR §2.1). |
| D8 | The cheap-phone shape is an AVD sized to P56's budget class on the only image installed (API 35 google_apis x86_64). It shows memory, storage, network bytes, wakeups and location cadence. It does **not** show CPU speed, frame timing or battery mAh: an emulator on a Ryzen core is not a slow phone. Speed bars are judged on the real phone. If P56 names an older Android level, that image is a download and needs the user's word (§11, O3). | MACH: android-35 is the only image. LR §2.5: the limits of emulator fidelity. |
| D9 | The real phone reaches the server through `adb reverse tcp:18080 tcp:18080`. That needs a debug-only build property `-PmdBaseUrl=http://127.0.0.1:18080` with cleartext allowed for 127.0.0.1 in debug only (built in P58-run-5). The drive itself is done **offline**: the phone records while away and syncs back over USB. So the tunnel is not needed, and the offline queue is tested for real. | SEAMS §3: BASE_URL is a compile-time constant (10.0.2.2 in debug) and cleartext is allowed for 10.0.2.2 only. |
| D10 | A run reports every DEFINITION id it touches as PASS, FAIL, OBSERVED (no rule; behaviour recorded), NOT-IMPLEMENTED (no route, writer or screen exists) or NOT-RUN with the reason. Nothing is dropped silently; a cut states its count. | ISTQB traceability (LR §2.5, R46 §1.4.4); ORCHESTRATION §4 (never cap silently). Many domain crates are still module skeletons (SEAMS §1). |
| D11 | A lost-response and partition proxy, `md-faultproxy` (std::net, about 200 lines, in md-owner-host, built in P58-run-2), sits between emulators or the phone and the server. Emulator console throttling is not relied on for loss. | Lost responses are where duplicates come from (LR §2.4, R42). The console has no packet-loss command and throttles only Ethernet and cellular (LR §2.2, gap 4). Toxiproxy is not installed, and installing it needs the user's word (MACH). |

## 2. Facts the plan stands on

- **Built and run so far** (RUNS §1):
  - P54 ran 20×5 and 100×10 simulations. Each household was 1 owner and 2 drivers; there were 5 properties (isolation, money, convergence, liveness, restart) and one server restart. All passed: 141,981 requests, p95 45 ms, md-server 82 MB, PostgreSQL 2.3 GB.
  - Emulators: E1 passed and E2 failed (nonce 400). E3, E4 and the demo flow never ran.
  - P55 landed the sign-up fix (c903f63) and is running E2-E4 and the demo on two emulators. It is done when `.harness\units\P55-coordinator.md` ends with a `DONE` line; at 03:32 it had none.
- **App** (SEAMS §1-3):
  - One APK, `cc.mydriver.app`, with both roles. Kotlin shell around a WebView (owner-ui and driver-ui pages); minSdk 28, targetSdk 35.
  - The duty foreground service has type location. ACCESS_BACKGROUND_LOCATION is requested and a battery-optimisation exemption is offered.
  - Sync runs on app open, after each write, and every 15 minutes through WorkManager. No push client is in the app; notifications are local.
  - Debug builds use a software passkey.
- **Seams** (SEAMS §4):
  - Every non-GET request needs an Idempotency-Key. Keys come from a persisted counter.
  - Backoff is a pure function with no jitter.
  - There is no testTag. Some pages carry ARIA and data-test strings.
- **Machine** (MACH):
  - WHPX works.
  - AVDs `md-owner`, `md-driver` and `md-test` exist: API 35, 2 GB, 4 cores, 1080×2400, no Play Store. Each takes 3.5-4.3 GB of disk.
  - `ANDROID_AVD_HOME` must be set to `C:\Android\avd`. adb and emulator are not on PATH.
  - No phone was connected at 03:2x.
  - Present: node, ffmpeg, docker (WSL), cargo. Absent: Maestro, Appium, Toxiproxy, k6, scrcpy.
- **Rules** (DEF): about 540 ids. The ones that need several actors, time or faults are listed in §10.

## 3. What each layer can and cannot show

| Layer | Shows | Cannot show |
|---|---|---|
| (a) crate tests | pure functions and worked fixtures (PAY-035..039 sums, MOV-020 formula, DRIVE-002 vectors) | anything between devices |
| (b) simulation | many households over days to 90 days of simulated time; ordering, idempotency, duplicates, lost responses, restarts, clock skew, isolation, money agreeing on three sides | the app's screens, Android lifecycle, real GPS, phones' memory and battery |
| (c) emulators | real screens on several roles at once; pairing, duty, pay and sync through the UI; GPS routes; offline; process death; Doze; permissions; memory and storage counts on a cheap shape | OEM battery managers, real GPS noise, cellular hand-overs, a slow CPU, Google-account passkeys (debug uses a software passkey; no Play image), 72-hour or 90-day windows on a device |
| (d) real phone + drive | the user's phone maker's background behaviour, real GPS while moving, real speed and memory on that phone, real offline-then-sync | other makers, a budget phone if the user's phone is not one, many hours of duty |

Field targets that stay open after this plan, because they need reference phones and real drives:
- FACE-14: decision in under 1 s.
- DRIVE-001: recall and precision ≥80 %.
- DRIVE-005: battery use ≤5 pp per 8-hour duty.
- WATCH-006: p95 under 2 minutes in the field.
- FACE-15: calibration.

DEFINITION calls these field-test targets (DEF §5), so they are recorded, never passed or failed here.

## 4. The simulation, done fully (built by P58-run-2, run by P58-run-6)

### 4.1 Engine, in `crates/md-owner-host`
- Module `modelsim.rs` holds the generator, model, fault transport, clocks, properties and shrink. Two entry points use it:
  - a **time-travel test target** `tests/it/int_modelsim.rs`: server in-process on PostgreSQL with a shared fake clock (the pattern at `tests/it/int_host.rs:591`); sequential; seeds from `MD_SIM_SEEDS=a..b`.
  - a **wall-clock binary** `md-modelsim`: many households, threads, against the distro's md-server or a second instance of its own.
- **Seed:** SplitMix64. Every choice (operation, actor, argument, fault, clock offset) is drawn from it. The seed and the git commit are printed first and written into the report. A failing seed is shrunk: delete operations from the end, then one at a time, re-checking each time (LR §2.4). It is then appended to `crates/md-owner-host/seeds/regressions.txt`, which is replayed before new seeds (proptest's practice, LR R45).
- **Households:** owners 1 (80 %) or 2 (20 %); drivers 1 (30 %), 2 (40 %) or 3 (30 %); vehicles 1 or 2. Zone Asia/Karachi. Two households sharing one driver is **out of scope** (the user's words) and is never generated.
- **Light reference model:** who is enrolled, paired, accepted or revoked; duty state per driver; invites (created at, uses, wrong tries); pay book per driver as plain sums (posted payouts, pending payouts, confirmed deductions, floor set or not, loans and instalments); flags raised and confirmed; records each device sent; last sync per device. It predicts what the properties check. Money amounts are independent arithmetic, not a call to the pure pay function.

### 4.2 Operations (each with its precondition)

| Area | Operations | DEFINITION ids it reaches |
|---|---|---|
| Pairing | owner makes invite; driver joins with a valid, used, expired (+11 min) or wrong code (up to 6 tries); owner accepts or declines; driver new phone with owner approval; old key used after revoke | PROF-002, PROF-008..010, D-48, INT-01, INT-16 |
| Duty and location | duty start/stop by driver; fixes along a route (1 s moving, 5 min stopped); stops of 4 and 6 min; trip start twice; place crossing; mock fix; accuracy 150 m; forgotten end past shift cap | MOV-001..003, 006..016, 020..023, 029, 037, INT-27, INT-33, WF-08 |
| Work | checklist instance answer and replay; errand transitions, including a forbidden one; leave request and approval | WF-01..05, WF-15..28, WF-38..39 |
| Money | set floor; post wages; payout bank (receipt hash) or cash; receipt hash reused; driver Received / Not received / no answer; employer posts after 72 h; repayment; loan plan, instalments, early repayment; flag → confirm deduction (twice), withdraw; pay run (twice); statement Confirmed / Not confirmed | PAY-001..015, 031..039, 041..044, UR-10, D-29, D-41, G-09..G-16 |
| Sync | pull on any device; device offline for N operations then back; late sync more than 24 h | WF-02, PAY-006, MOV-045, G-05, WATCH-008, D-44 |
| Watchdog | emergency on duty / off duty; urgent items of one kind about one driver inside 30 min; last-sync check | WATCH-002, 003, 008, 009, D-49 |
| Find | owner opens a find session; it ends at close or at 15 min; driver tries to open one | FIND-002, 003, D-33, D-46 |
| Isolation | driver A reads driver B's own records; a foreign household's token on 8 routes; delegate role where implemented | PRV-001, 002, 018, 027, RWD-10 |
| Time travel (fake clock only) | advance by 1 min, 1 h, 25 h, 73 h, 8 days, 91 days; land on local midnight, week cut, month end | PAY-033/034 (72 h), D-44 (24 h), MOV-036 / D-45 (90 days), G-01, RWD-20, WF-20 |

### 4.3 Faults (each drawn from the seed, each with a rate the report records)
- **Request lost** (never reached the server): 2 %.
- **Response lost** (server did the work, reply dropped, client retries with the same Idempotency-Key): 2 %.
- **Duplicate delivery** (same bytes twice, at once and 30 s later): 1 %.
- **Delay and reorder:** a request held 0-5 s while later ones go: 3 %.
- **Device offline window:** 1-30 simulated minutes, 0-3 per device per run.
- **Device restart:** in-memory state dropped, reloaded from its data folder. This is the simulation's stand-in for process death.
- **Server restart:** every 15 minutes in wall mode, and once inside a sequence in time-travel mode.
- **PostgreSQL restart:** once per soak, only on the run's own server instance and database (§4.5).
- **Device clock offset per device:** 0, ±30 s, ±5 min, +3 h (wrong zone), plus one jump. The server's clock stays authoritative. INT-26 says drift of 120 s or more is flagged.

### 4.4 Properties checked: after every operation in time-travel mode, and every minute plus at the end in wall mode

| Id | Property | Ids |
|---|---|---|
| SP1 | **Isolation**: no read crosses households (403/404 on 8 routes plus a leak search); a driver reads only their own data; the owner reads every driver of their household | PRV-001, 002, 027, RWD-10 |
| SP2 | **Money**: the ledger sums to zero; each driver's book equals the model; net pay is identical on the owner replica, the driver replica and the server, offline too; no deduction without confirmation; no deduction with the floor unset; a second confirmation posts nothing; a payout stays pending until answered or past 72 h | PAY-001..013, 033..038, UR-10, G-10, G-14 |
| SP3 | **Convergence**: after quiet plus sync, every replica holds exactly the server's records it may see; union of ids; no duplicate | PAY-006, WF-02, convergence (P54) |
| SP4 | **Idempotency**: a replay with the same key gives the same answer and the same state; the same id with different fields is refused; the key counter survives a restart | WF-02, PAY-005, PAY-008, PAY-017, G-41 |
| SP5 | **Chains**: each device's sequence is contiguous with no fork, also after a restart and a new phone; the old key is refused after revoke | INT-06, INT-16, PROF-010, restart (P54) |
| SP6 | **Attribution, multi-driver**: every record is attributed to its own driver and device; an operation on driver A never changes driver B's book, duty, flags, last-sync or notices; urgent-item grouping is per driver | WATCH-003, WATCH-008, PAY-035, FACE-01 |
| SP7 | **Pairing rules**: an invite is single use, refused after 10 min and after 5 wrong tries; an unaccepted driver cannot start duty for that household | PROF-002, PROF-009, D-48 |
| SP8 | **Time**: records order by the monotonic field despite device clock offsets; drift of 120 s or more is flagged; windows of 24 h, 72 h and 90 days fire on the right side of their edge; the week cut follows household local time | MOV-037, INT-26, PAY-034, D-44, D-45, G-01 |
| SP9 | **Liveness**: no 5xx outside fault windows; no request over 15 s; no thread stuck past the deadline plus 90 s | liveness (P54) |
| SP10 | **Observed, multi-driver** (no assertion): overlapping duty of two drivers; two drivers on one vehicle; two pending join requests; posting from a second owner device. Counted and listed. | DEF §3 (no rule) |

### 4.5 Runs (P58-run-6). Seeds are fixed, so a rerun is the same run.

| Step | Mode | Size | Expected time |
|---|---|---|---|
| 6.0 | regressions file replay | all lines | minutes |
| 6.1 | time-travel sweep | seeds 1..500, 200 operations each, mixed households | about 60 min (measured, then fixed) |
| 6.2 | wall soak with all faults | seed 58001; 300 households (90 with 1 driver, 120 with 2, 90 with 3; 20 % with 2 owners); 60 min; server restart every 15 min; PostgreSQL restart once at 40 min | 60 min |
| 6.3 | ramp to the breaking point | seed 58002; 100 → 200 → 400 → 800 households, 5 min each. Stop at the first step where p95 > 2 s, errors outside fault windows > 0.5 %, host free RAM < 4 GB, or C: free < 8 GB | ≤ 25 min |
| 6.4 | P54 sizes not yet run | 20×10 with restart at 5; 100×5 | 15 min |
| 6.5 | trace check | a Haiku `test` helper greps every DEFINITION id (from DEF) through `crates\**\tests` and `src` and the run's reports → `trace.csv` (id, tests found, simulation property, emulator scenario, status) | 10 min |

- **Own server instance:** steps 6.2-6.4 run their own md-server on port 18180 against database `md_sim` in the distro. They restart only that instance, so emulator runs that use 18080 are not disturbed. The run starts it and stops it.
- **Load model:** md-modelsim is closed-loop per device (each device thinks, acts, then waits). So the ramp is stated in households, not arrival rate, and the report says so (LR §2.4: coordinated omission).
- **Scale:** A7's 10,000-30,000 users is about 3,000-10,000 households. This PC is expected to reach about 800; the report states the measured breaking point and that the target was not reached here.
- **Disk:** a guard stops at C: free < 8 GB; `md_sim` is dropped at the end.

## 5. The emulator rig (built by P58-run-5)

- `ops\vm-test\emu-scenario.ps1`:
  - reads a scenario file `ops\vm-test\scenarios\emu\*.json`: roles mapped to device (AVD or serial), then steps;
  - starts each emulator through `kit-queue` (one slot each, `-no-window -no-audio -no-boot-anim -wipe-data`, `-read-only` if run-3 shows it works for several instances of one AVD) and stops everything it started.
- **Step kinds:**
  - `instrument` (an `E2eTest` method with `-e` args);
  - `cdp-tap` and `cdp-type` (find by visible text or aria-label or data-test, tap by `input tap` at the element's box);
  - `cdp-wait` (a DOM condition, never a sleep, with a timeout);
  - `server-wait` (GET until a condition holds);
  - `geo-route` (CSV of lat, lon, speed, played at 1 Hz with `adb emu geo fix`; or with `cmd location providers set-test-provider-location` when accuracy or a mock flag is needed; check `cmd location` on first use, LR gap 4);
  - `net` (offline/online with `svc wifi`/`svc data` and `cmd connectivity airplane-mode`, emulator `network delay/speed` with explicit numbers, never profile names, LR §2.2);
  - `proxy` (md-faultproxy mode: lost-response, delay, reset, blackhole);
  - `kill` (`am kill` after HOME; `kill -9` of the app pid through `adb root` on the google_apis image; `am crash` on the phone);
  - `reboot`;
  - `doze` (`dumpsys deviceidle force-idle` / `unforce`, `dumpsys battery unplug` / `reset`);
  - `standby` (`am set-inactive`);
  - `perm` (`pm grant` / `pm revoke`, `appops`);
  - `clock` (`adb root`, `settings put global auto_time 0`, `date`; restore at the end);
  - `screen` (on/off);
  - `server` (restart or stop/start of the run's own server instance);
  - `measure` (§7).
- **WebView driver:** `ops\vm-test\cdp.ps1`, PowerShell with .NET `ClientWebSocket`, no install. It finds `webview_devtools_remote_<pid>` in `/proc/net/unix`, runs `adb forward tcp:<port> localabstract:...`, reads `/json`, then uses `Runtime.evaluate`. The on-screen offset of the WebView comes from `uiautomator dump`. node is allowed only if `ClientWebSocket` fails, with the reason recorded.
- **Artifacts** per run, in `C:\my-driver-work\runs\<run>\`:
  - a screenshot of every device after every step;
  - logcat per device (`-G 16M`, read for FATAL and ANR);
  - the server log for the window;
  - `steps.jsonl` (step, device, expected, seen, time, PASS/FAIL/OBSERVED);
  - per-device MP4 and a mosaic MP4 (ffmpeg);
  - `index.html` (steps down, devices across, thumbnails linked).
- **New `E2eTest` methods** only where a native screen must be crossed, for example a typed join code for wrong tries. **Pages:** `data-test` attributes may be added where text is ambiguous, with no behaviour change; the JS page tests must still pass.
- **Build property:** `-PmdBaseUrl=<url>` sets BuildConfig.BASE_URL for debug only; cleartext is allowed for 127.0.0.1 and 10.0.2.2 in debug only; release is unchanged.
- **md-faultproxy:** listens on Windows 18090 and forwards to 18080. Its mode is set by a control line on 18091. Emulators then use a debug APK built with `-PmdBaseUrl=http://10.0.2.2:18090`.
- **Scenario files:** S1-S10 (§6.2) for households HH1, HH2 and HH3, plus `look-multi.json` (the run-4 steps made repeatable).

## 6. Emulators: the real app

### 6.1 First: the multi-driver look (P58-run-4), before anything else about multiple drivers
- **When:** P55 DONE, and run-3 says 4 emulators fit (else 3: owner and 2 drivers, with the third driver simulated by `md-driver-sim`).
- **Devices:** owner `md-owner`, drivers `md-driver`, `md-test` and a fourth AVD `md-driver3` (a copy of md-driver; about 4 GB, only if disk allows, else D5).
- **Tools:** the existing `E2eTest` methods for native screens, and a throwaway CDP script in `C:\my-driver-work\p58-run-4\` for pages. It is not committed; run-5 makes it repeatable.

**Steps.** Screenshots on every device after each step; logcat throughout.
1. Owner signs up (e2).
2. Owner makes three invite codes (e3a three times). Observe whether an earlier code survives a later one.
3. The three drivers join with the three codes (e3b). Observe: three pending requests side by side on the owner.
4. Owner accepts drivers 1 and 2 and declines driver 3 (e3c, then the owner's request list through CDP). Observe which request each tap acts on.
5. Each driver sees its own status (e3d). Driver 3 tries Start duty and must be refused (PROF-002).
6. Drivers 1 and 2 start duty at the same time and play two different routes (geo-route).
7. Owner Home, Day and live view show both drivers separately (MOV-035, OA-2).
8. Each driver does the checklist (e4a). Owner Day shows each driver's checklist (e4b).
9. Owner pays driver 1 (bank) and driver 2 (cash) through the Money page.
10. Each driver sees only their own payout. Driver 1 taps Received and driver 2 taps Not received. Owner sees one posted payout and one urgent "not received" for driver 2 only.
11. Owner's Money page per driver; pay figures compared with the server's pay-book per driver.
12. Driver 2 goes offline for 5 minutes on duty, then back. Owner converges, and its last-sync shows per driver.
13. Driver 1 ends duty, while driver 2 stays on.
14. Owner household page lists both drivers. Observe vehicles and assignment if a screen exists.
15. Stop everything, then build the index and the mosaic video.

**Output:** `.harness\units\P58-run-4.md`:
- each step's observation with screenshot paths;
- M1-M14 (§9) marked PASS, FAIL or OBSERVED;
- the link to `index.html` and the mosaic MP4, for the orchestrator to open for the user.

**Expected run time:** about 1.5 h.

### 6.2 The full emulator suite (P58-run-7, on the rig)
Households: HH1 (1 owner and 1 driver), HH2 (owner and 2 drivers), HH3 (owner and 3 drivers, or 2 emulators plus 1 simulated if slots are short). Standard AVD shape. Each scenario runs on HH2; S1, S2, S4 and S6 run on all three.

| Scenario | Steps (abridged) | Ids |
|---|---|---|
| S1 Sign-up and pairing | owner passkey sign-up, recovery codes; invite per driver; typed wrong code ×5, then 6th refused; used code refused; join request with photos (virtual camera); accept/decline | PROF-001, 002, 008, 009, D-48, INT-01, OA-1, PROF-007 (driver install cannot reach owner functions) |
| S2 Duty and GPS | permissions asked in order (notifications, location, activity, battery last; refusal never blocks); Start duty by tap; notification present; route with 6-min stop (stop recorded), 4-min stop (none), leave and enter home (prompts, debounce); stopped cadence; owner live view only while on duty; end duty, then zero fixes | MOV-001, 002, 004..011, 016, 029, 034, 035, 039..041, PRV-007, 008 |
| S3 Work | checklist with photo step (camera only), forbidden transition refused, process kill mid-wizard resumes; errand states; leave suppresses an instance | WF-15..28, WF-24 |
| S4 Pay | floor set; wages; bank payout with receipt photo, cash payout; Received / Not received; repayment; loan plan; statement Confirmed / Not confirmed; net equal on both phones and server | PAY-009..013, 032..038, 041..044, D-29, D-42 |
| S5 Flags | mock fix through the test provider → flag reaches owner → confirm deduction → driver notified; second confirm is a no-op; accuracy 150 m gives verdict unknown | INT-27, INT-33, MOV-020, UR-10, PAY-012, WF-33 |
| S6 Sync and network | driver offline 10 min on duty, then back: queue drains in order and owner converges ≤60 s; owner offline; lost response through md-faultproxy: no duplicate on the server; server restart mid-sync; duty badge neutral offline | WF-02, PAY-006, MOV-034, MOV-037, MOV-045 |
| S7 Process death and reboot | `am kill` backgrounded off duty; `kill -9` on duty: observe gap flag and how duty resumes; reboot on duty: time-gap event and geofences re-registered | MOV-013, 019, 033, INT-10, WF-24 |
| S8 Background limits | screen off and Doze force-idle on duty: fixes continue, sync waits; standby off duty: WorkManager deferral; background location revoked: find while closed fails as designed; notifications denied: duty still runs, notification visibility recorded; not battery-exempt | MOV-004, 039, 040, FIND-002, LR §2.2 Doze |
| S9 Find and emergency | owner opens find on driver 2: direction and distance, updates ≤5 s, ends at 15 min; driver cannot open one; emergency on duty reaches the owner labelled by driver; not offered off duty | FIND-001..006, WATCH-009, D-46, D-49 |
| S10 Clock skew | driver clock +5 min, then -3 min (root `date`): records order by the monotonic field, ≥120 s drift flagged | INT-08, INT-26, MOV-037 |

- **Pass:** each expected state seen within its timeout on the named device and on the server, and no FATAL or ANR in `cc.mydriver.app`.
- **A step with no rule behind it** is marked OBSERVED.
- **A flaky step** (fails under load, passes alone) is rerun once alone and listed (ORCHESTRATION §8).
- **Expected run time:** about 4 h.

## 7. Cheap phones (P58-run-8)
- **Shape:** AVDs `md-budget-owner` and `md-budget-driver` (2 cores, RAM and heap from P56's budget class, 720×1600 at 320 dpi if P56 gives no screen). Launched with `-cores 2` if run-3 shows the flag exists, else `hw.cpu.ncore=2` in config.ini.
- **Gate:** the run starts only when `.harness\units\P56-phone-requirements.md` ends with a `DONE` line. It takes its bars from there; this plan sets none.
- **Flows:** S1, S2, S4, S6 and S7 on HH2, with owner and one driver on budget AVDs and the second driver simulated.
- **Heavy-household case:** an owner budget emulator with 3 simulated drivers that backfill 90 days of records (8 h duty a day, a fix every 5 s while moving) before the owner's first sync.
- **Measured per device** (method in parentheses):
  - memory: PSS idle, on duty, and on the heaviest page (`dumpsys meminfo`, every 30 s);
  - start time cold and warm (`am start -W`);
  - APK and data size (`du` as root);
  - network bytes per hour (`dumpsys netstats detail`);
  - wakeups, GPS time, CPU time and estimated power (`dumpsys batterystats --charged`), as a proxy;
  - jank counts (`dumpsys gfxinfo`), recorded but not judged on an emulator;
  - low-memory: `am send-trim-memory <pkg> RUNNING_CRITICAL`, then the app must still work; a background kill must recover.
- **Pass:** every P56 bar that an emulator can judge, marked PASS or FAIL; speed and battery bars marked "phone only" and carried to run-9.
- **Expected run time:** about 2 h.

## 8. The real phone (P58-run-9), the drive, and the post-drive check (P58-run-10)

**Before run-9 (the orchestrator arranges with the user):**
- phone plugged in with USB debugging on;
- the PC's RSA key accepted;
- install over USB allowed (some makers need a separate switch);
- the user agrees that the debug app is installed and test settings are changed and restored.

The run checks `adb devices -l` for a non-emulator device, records the model, Android version, RAM and maker, and restores every setting it changes. It never touches other apps' data.

**run-9, in this order:**
1. **Phone as owner.** HH2 with drivers on emulators (2) and one simulated driver. Flows S1, S4, S6, S9 and the owner side of S2. Measure P56's speed bars on the phone: start time, PSS, jank, network.
2. **`pm clear cc.mydriver.app`, then phone as driver.** Owner on an emulator, a second driver on an emulator. Flows:
   - S1;
   - S2 with route playback through the test provider (needs `appops set com.android.shell android:mock_location allow`);
   - S5;
   - S6 using airplane mode;
   - S7 (`am crash` instead of `kill -9`);
   - S8: Doze on the real phone, plus the maker's own settings: record the standby bucket (`am get-standby-bucket`), `dumpsys deviceidle whitelist`, and `dumpsys activity exit-info cc.mydriver.app`.
3. **Leave the phone enrolled as a driver**, synced and off duty, with `logcat -G 16M`, for the drive.

**The drive (the one hands-on step; the user does it, about 30-40 minutes):**
1. Charge the phone above 60 %. Leave the maker's battery settings as they are. During driver onboarding, accept the battery exemption as a driver would.
2. Unplug and tap **Start duty** at home. Put the phone in a pocket or mount with the screen off, and do not open the app until back home.
3. Drive out of the home area. Make one stop of at least 6 minutes, one stop of about 3 minutes, and one stretch of steady driving of at least 10 minutes.
4. Return home, tap **End duty**, and plug the phone in. Note the battery % at start and end.

No tunnel is needed: the phone records offline and syncs when back on USB (D9).

**run-10 (post-drive check, Sonnet, about 30 min):**
- `adb reverse`, then sync.
- Server and owner emulator:
  - trail continuity: gaps over 2× cadence, counted with their durations;
  - fixes per minute while moving, against 1 s requests / ~5 s trail, and stopped cadence against 5 min;
  - the 6-minute stop recorded and the 3-minute stop not;
  - home exit and entry verdicts;
  - the trip record;
  - late-sync pay-window marks.
- Phone:
  - foreground service alive for the whole drive;
  - process exits and their reasons (exit-info);
  - battery % per hour (recorded against DRIVE-005 as a field note, not pass/fail);
  - every record reached the server once.
- **Output:** `.harness\units\P58-run-10.md`.

## 9. Multi-driver checks (the user's concern; asserted where DEFINITION has a rule, otherwise observed)

| Id | Check | Rule | Where |
|---|---|---|---|
| M1 | One invite per driver; each single use; earlier codes stay valid or not | PROF-009, D-48 (single use); several open codes: no rule → observe | run-4, S1, SP7 |
| M2 | Several pending join requests: each accepted or declined on its own | PROF-002; several pending: observe | run-4, S1 |
| M3 | A declined or unaccepted driver cannot start duty | PROF-002 | run-4, S1, SP7 |
| M4 | Two drivers on duty at once; both tracked, owner sees each | no rule → observe | run-4, S2, SP10 |
| M5 | Owner views (Home, Day, live, household) separate drivers | WATCH-008, OA-2, MOV-035 | run-4, S2 |
| M6 | Each driver sees only their own pay, records and notices | PRV-002, RWD-10 | run-4, S4, SP1 |
| M7 | Separate pay books, loans and statements per driver; net equal on the three sides | PAY-035, PAY-038 | run-4, S4, SP2 |
| M8 | A flag or deduction for one driver touches no other | UR-10, PAY-012 | S5, SP6 |
| M9 | Urgent items grouped per driver, never merged across drivers | WATCH-003 | SP6, S9 |
| M10 | Last sync per driver phone; one silent driver flagged, the other not | WATCH-008, D-44 | run-4, SP6 (24 h in simulation) |
| M11 | One driver offline: others unaffected; late records land under the right driver | MOV-045, PAY-006 | run-4, S6, SP3, SP6 |
| M12 | New phone or revoke for one driver leaves the others working | PROF-010, INT-16 | SP5 |
| M13 | Two vehicles, driver assignment; two drivers on one vehicle | FUEL-026; shared vehicle: no rule → observe | SP10, run-4 step 14 if a screen exists |
| M14 | Find and emergency name the right driver | FIND-001, WATCH-009 | S9 |

The household's one posting device (PAY-007) and a second owner device are covered in the simulation only (20 % of households); on emulators they would need a fifth device.

## 10. Order, size, and run table

### 10.1 Order (lanes; kit-queue arbitrates heavy jobs: one slot per emulator, build or simulation process)
- **Now, while P55 runs (no emulator needed):**
  - **run-1**: disk room. It needs the orchestrator's list of what may be deleted (§11 O1).
  - **run-2**: simulation engine build. Its files (md-owner-host) are disjoint from P55's.
- **After P55 DONE:**
  - lane E: **run-3** (capacity, about 45 min) → **run-4** (multi-driver look, about 1.5 h).
  - lane B, in parallel: **run-5** (emulator rig build; edits `E2eTest.kt`, `ops\vm-test\`, Gradle; needs P55's changes landed).
  - lane S: **run-6** (simulation), after run-2 lands. Steps 6.1 and 6.5 can run beside lane E. Steps 6.2-6.4 run on their own server instance, but run when lane E is between runs, so that load does not distort emulator observations.
- **After run-5 lands:**
  1. **run-7** (emulator suite, about 4 h);
  2. **run-8** (cheap phones, about 2 h, gated on P56 DONE);
  3. **run-9** (real phone, about 2 h, gated on the user's prerequisites);
  4. the drive (user, about 40 min);
  5. **run-10** (about 30 min).

  run-7 and run-8 do not overlap: both need up to 4 slots, and run-8 measures.
- **Wall time** after P55 DONE: lane E about 11 h of runs, plus waiting for run-5 (about 3 h, hidden behind run-3 and run-4) and for the user's phone and drive. Lane S finishes within that (run-2 about 3 h, run-6 about 3 h).

### 10.2 Guards for every run
- Disk: stop when C: free < 8 GB.
- RAM: stop when host free RAM < 3 GB.
- Machine:
  - read `MACH` limits at start;
  - set `ANDROID_AVD_HOME=C:\Android\avd`;
  - use full tool paths under `C:\Android\sdk`;
  - shell calls under 240 s, with anything longer in the background with a log in `C:\my-driver-work\logs\`;
  - no sleep and no polling (waits are condition loops in the scripts).
- Cleanup: end every process the run started, delete created AVDs not named for keeping, and drop the databases it created.
- Reporting: memory and CPU used.
- Never commit (C2), never push, and never change `.claude\settings.json`.

### 10.3 Run table

| Run | Brief | What | Kind | Model, effort | Helpers | Limit line |
|---|---|---|---|---|---|---|
| 1 | P58-run-1 | free disk room for the emulator runs | run | Haiku, low | none | token limit 1 M (expected about 0.5 M, basis hc1-0110) |
| 2 | P58-run-2 | simulation engine (§4.1-4.4) + md-faultproxy | build | Sonnet, high | none | token limit 15 M (expected about 8 M, basis t7-0602) |
| 3 | P58-run-3 | how many emulators fit | run (judged) | Sonnet, medium | Haiku `test`, low, ≤2 | token limit 4 M (expected about 2 M, basis hc1-0110) |
| 4 | P58-run-4 | multi-driver look, recorded | run (judged) | Sonnet, high | Haiku `test`, low, ≤2 | token limit 8 M (expected about 4 M, basis hc1-0110) |
| 5 | P58-run-5 | emulator rig (§5) | build | Sonnet, high | none | token limit 15 M (expected about 8 M, basis t7-0602) |
| 6 | P58-run-6 | simulation runs (§4.5) | run (judged) | Sonnet, medium | Haiku `test`, low, ≤2 | token limit 6 M (expected about 3 M, basis hc1-0110) |
| 7 | P58-run-7 | emulator suite S1-S10 | run (judged) | Sonnet, medium | Haiku `test`, low, ≤3 | token limit 10 M (expected about 5 M, basis hc1-0110) |
| 8 | P58-run-8 | cheap-phone shape and P56 bars | run (judged) | Sonnet, medium | Haiku `test`, low, ≤2 | token limit 6 M (expected about 3 M, basis hc1-0110) |
| 9 | P58-run-9 | real phone as owner, then as driver | run (judged) | Sonnet, medium | Haiku `test`, low, ≤2 | token limit 6 M (expected about 3 M, basis hc1-0110) |
| 10 | P58-run-10 | post-drive check | run (judged) | Sonnet, medium | none | token limit 3 M (expected about 1.5 M, basis hc1-0110) |

- **Kinds:** "run (judged)" starts as kind `run` on Sonnet (MACH: tier routes have no separate key). Haiku `test` helpers only extract into a fixed schema, for example a logcat into FATAL/ANR rows or a step log into the trace CSV. Each helper brief carries `token limit 2 M (expected about 0.8 M, basis hc1-0110)`.
- **Totals:** expected sum about 38 M; sum of limits 74 M. The cap is the orchestrator's (P55-STATE: "the usage meter is the limit").
- **Skills:** run-2 loads `.claude\skills\rust-async-concurrency\SKILL.md` (threads in md-modelsim and md-faultproxy) and no other. Every other run loads none: runs write no Rust, and run-5 writes Kotlin, PowerShell and page attributes.

## 11. Open items for the orchestrator (none blocks writing this plan; each blocks the run named)

| Id | Item | Blocks |
|---|---|---|
| O1 | C: had 12.5-13.5 GB free (MACH), not about 39 GB. Emulator runs need ≥ 20 GB free at start: 4 AVDs grow by up to about 4 GB each, plus builds. Candidates, each to be confirmed by its owner or the orchestrator before run-1 deletes it: P54's leftovers `C:\my-driver-work\p54\` (incl. `src`, `src2`), `target-p54`, `target-p54-and` (RUNS §1, "remain"); P55 unit targets `C:\my-driver-work\target-md-x-int-w4-*` once P55 is DONE. | run-1, then run-3 onwards |
| O2 | P56 phone requirements are not on disk yet (PH). run-8 reads its bars when its `DONE` line exists. | run-8 |
| O3 | If P56's budget class names an Android level below 35, testing it on an emulator needs a system-image download (about 1-1.5 GB each) and the user's word. Otherwise API 35 stands in, and the difference is recorded as not shown. | run-8 (partly) |
| O4 | The user must plug in the phone, turn on USB debugging, accept the PC's key and allow USB install, and agree to the debug app and test settings on their phone (restored after). | run-9, drive, run-10 |
| O5 | The user drives for about 40 minutes (§8). | run-10 |
| O6 | WSL distro `mydriver-test` is shared: lane E uses its md-server on 18080, and run-6 uses its own instance on 18180. No other session may restart 18080 during lane E (P54 saw a stop at 02:09:47 by another session). | run-4, run-7..10 |
| O7 | Keep-awake was refused to P55 (RUNS §4). A sleeping PC kills long runs. The orchestrator asks the app or the user before lane E. | run-4, run-6, run-7 |

## 12. Traceability: every DEFINITION group to its layer

Legend:
- Layers: a = crate tests and fixtures; b = simulation property (SPn) or operation; c = emulator scenario (Sn, run-4); d = phone or drive; F = field target, recorded only; L = later or out, not tested.
- Ids that are process rulings (UR-11..13, 16, 17, 29; A11..X3) need no product test.
- P58-run-6 step 6.5 produces the per-id table (`trace.csv`); this section fixes which layer each group must reach.

| Group (DEF section) | Layer and where |
|---|---|
| A1 languages, PRV-004 notices EN/UR | c S1, S2 (screens in English; Urdu toggle observed); a for text tables |
| A7 / UR-1 / MOV-038, 046 / FUEL-018 / FIND-004 / TRAF-001: no third-party host | c and d: capture the hosts the app contacts (logcat network lines plus the emulator's `-tcpdump` on one run of S2) and list every host not ours |
| UR-2, UR-14, UR-18, D-29, D-39, D-41, PAY-032..034, 041..044 | b SP2 and money operations; c S4; run-4 steps 9-11 |
| UR-3, UR-10, PAY-010, 012, 013, WF-33, FUEL-012..014 | b SP2; c S5 |
| UR-4, FACE-12, WF-32 (30-day photo deletion) | b time travel (+31 days) where the media route exists; else NOT-IMPLEMENTED |
| UR-7, PRV-007, 008, MOV-004, 005 | c S2 (no pause control; notification while on duty) |
| UR-15, INT-02, INT-03 | a (server tests x_server_harden); b not needed |
| UR-19, PAY-035..039 | a fixtures (Rs 50,000/6 etc.); b SP2; c S4 |
| UR-20, PROF-001, D-27, FUEL-001, FUEL-002 (camera only) | c S1, S3 (virtual camera; gallery refused) |
| UR-25, FIND-001..006, D-33, D-46 | b find operations; c S9; d run-9 |
| UR-26, PROF-004, D-35 | c S9 (WhatsApp absent on emulator: "not offered" checked) |
| UR-28, PROF-008..010, D-48, INT-01, INT-16 | b SP5, SP7; c S1; run-4 |
| OA-1, PROF-007 | c S1 (driver install refuses owner functions) |
| OA-2, WATCH-008, D-44 | b SP6 with time travel; c run-4 step 12 |
| OA-4, MOV-049 | c S2 (geo: intent present; no maps app on the image → "not offered") |
| OA-5, FIND-006 | b; c S9 |
| OA-8, OA-9, MOV-036, FUEL-017, D-13, D-45 (90-day move) | b time travel +91 days; a store tests |
| OA-10, FACE-01, FACE-21 | c S3 if the selfie screen exists; else NOT-IMPLEMENTED |
| OA-11, MOV-006, MOV-007, DRIVE-002 | c S2 cadence; d drive; a DRIVE-002 vectors |
| OA-12, INT-04, INT-06, INT-07, INT-12, INT-14 | a; b SP5 |
| D-18, MOV-017, MOV-024, MOV-047 (radius 99 refused, 100 accepted) | a; c S2 if the place screen exists |
| D-21, MOV-028, WF-06..13 | a fixtures; b day classes via time travel |
| D-30, DRIVE-001..005, 007 | a vectors; F recall/precision and battery |
| D-32, WATCH-001..005 | b SP6 (grouping); a rules |
| D-34, D-43, TRAF-001..005 | a; b only if the server routes exist, else NOT-IMPLEMENTED |
| D-49, WATCH-009 | b; c S9 |
| MOV-001..016, 019..023, 025, 029, 033..035, 037, 039..041, 045, 048 | a formulas; b SP8, SP3; c S2, S6, S7, S8; d drive |
| MOV-026, 027, 042, 043 (owner machinery) | c S2 owner side; a |
| MOV-012, 013, FUEL-005, 006, 019, 023..025 (distance, gaps, matching) | a fixtures; d drive (gaps) |
| INT-08..11, INT-25..29 (time, drift, mock, gaps) | b SP8; c S5, S7, S10 |
| INT-13, INT-31 | a; c S5 (evidence package reaches driver) |
| INT-15, INT-17 | c (emulator gives soft signals only; observe no hard flag) |
| FUEL-003, 004, 007..011, 015, 016, 026..029, 034, 038 | a fixtures; b fuel operations where routes exist; c S3 fuel step if a screen exists; M13 |
| FACE-02..16 | a; c only if the face screens are wired; F FACE-14, FACE-15 |
| WF-01..05, 14..31, 34, 35, 38, 39 | a; b work operations, SP3, SP4; c S3 |
| PAY-001..009, 011, 014, 015, 017, 019..021, 025..029, 031, G-01..G-25, G-39..G-41, G-45, G-49, G-52 | a; b SP2, SP4 |
| RWD-01..10, 18..22 | a; b reward operations if routes exist (else NOT-IMPLEMENTED) |
| PRV-001, 002, 005, 006, 010..012, 014, 017..019, 021, 024, 025, 027, 029 | b SP1; c S1 (consent order), S2; a |
| PROF-002, 003, D-28 | b; c S1 |
| WATCH-006, FACE-14, FACE-15, DRIVE-001, DRIVE-005 | F |
| Later and out: 49 later + 16 out + non-goals (DEF §5) | L: a check only that nothing of them is reachable in R1 screens (c, by observation) |

## 13. Journal (decisions / ruled out / corrections)
- 03:2x: five Sonnet read helpers. P56 file absent (PH), so cheap-phone bars stay a named placeholder (build-ahead "value" condition, ORCHESTRATION §9).
- Ruled out:
  - Maestro, Appium, Toxiproxy, k6 and Playwright (not installed; no install without the user's word);
  - Espresso-web for new page steps (one device per process; no cross-device waits);
  - a new simulation framework or turmoil (not in the lock);
  - the tunnel for the drive (offline drive tests more and needs nothing).
- Correction to the brief's figure: C: free is 12.5-13.5 GB (MACH), not about 39 GB.

DONE 2026-12-10 03:37 PST
