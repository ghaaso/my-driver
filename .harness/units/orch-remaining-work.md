# orch-remaining-work: what is left before My Driver is done

Facts only. Sources: P = `docs\plan\INTEGRATION-PLAN.md`; D = `docs\design\DRIVER-UI.md`; S = `.harness\P52-STATE.md`; C = `.harness\units\P52-coordinator.md`; B = `.harness\units\P45b-coordinator.md`; R = `.harness\build-plan\<unit>.json`; O = `.harness\ORCHESTRATOR-STATE.md`. Clock when written: 2026-12-09 (shell date output 21:39 PST; git times are +0500). Build tip: `5891142` (C:11, git log); `0e1ac3e` is the latest commit on `build`.

## 1. Remaining units and steps

| Id | Wave | What it does | Depends on | Expected / limit (as stated) | Needs the user |
|---|---|---|---|---|---|
| `md-x-int-android-shell` | D | The one Android app (Gradle project `android\`, WebView over the owner and driver pages, MDNative bridge to UniFFI, Keystore, transport, passkey, QR entry, WorkManager sync, release signing, share sheet). R: `md-x-int-android-shell.json` owns. P:313. | `md-x-android-lib` (landed); P:320 says its landing waits for `FLOW-P48` (pairing texts); S:17 says the gate refused its start | 9 M / 14 M, basis r57-0173 (P:313, R) | Yes: the cap. S:17 and C:25: spent 42.4 M + 14 M past Cap 41 M, needs Cap of about 62 M or more; O:60 shows the cap question to the user open. Also D7 release key (P:386) and D4 Gradle downloads (P:357, P:383) |
| `md-x-dui-shell` | D | Driver pages' shell: tabs duty, pay, me; stand-in data; `node prototype/driver-ui/test/shell.test.mjs`. D:126 | none (R `needs: []`) | 1 / 2 M, r58-0104 (D:126) | Yes: "No builder starts until the user has seen this design and said go" (D:132); Q1 code length 8 or 4 digits, rows build with `CODE_LEN` but do not land before Q1 is answered (D:116); O:38 and O:60 show go and Q1 still open |
| `md-x-dui-join` | D | Pages join, profile, status, allow, consent, contract, face-enrol. D:127 | `md-x-dui-shell` (code: lands after it; R) | 2 / 4 M, r57-0173 (D:127) | same go and Q1 as above |
| `md-x-dui-duty` | D | Pages duty, trip, errand, fuel, checklist, face-check, emergency. D:128 | `md-x-dui-shell` | 2 / 4 M, r57-0173 (D:128) | same |
| `md-x-dui-pay` | D | Pages pay, pay-notice, payment, statement, advance, expense, pay-book. D:129 | `md-x-dui-shell` | 2 / 4 M, r57-0173 (D:129) | same |
| `md-x-dui-me` | D | Pages me, goal, progress, rewards, leave, driving, records, details. D:130 | `md-x-dui-shell` | 2 / 4 M, r57-0173 (D:130) | same |
| (dui total) | D | Five rows total expected 9 M, limits 18 M (D:132). P:314 had reserved 11 M (7 expected) before the design | | 9 / 18 M (D:132) | |
| `md-x-int-android-checks` | D | `ops\vm-test\emu.ps1` and `E2eTest.kt`: checks E1-E4 (two AVDs, install, owner sign-up, pairing, duty and checklist reach owner Day). P:315, P:333-336, R | `md-x-int-android-shell` (R, P:315) | 4 / 7 M, r57-0173 (R; P:315 row) | No |
| run: VM checks, emulator checks, simulation | E | C1, V1-V4, E1-E4, SIM PASS lines (P:316, P:324-344). The full 20 x 10 min and 100 x 5 min runs were not run by the host helper (C:19) | all above landed (P:316); `md-x-int-host` (landed) | 2.5 / 5 M, hc1-0110 (P:316) | No for the run. After E4 and SIM pass the user receives the release APK link and reviews on own phone (P:346) |
| `md-x-size` | E | Measures base install, LiteRT runtime and model; fails above 40 MB. R: `md-x-size.json` | `md-x-android-lib` (landed), `md-face-litert` (R) | 4 / 10 M in R; P:317 states 1.4 / 2.6 M (hc1-0110) for `md-x-size` and `md-suite` | Needs a release APK (P:317); inherits D5 via `md-face-litert` |
| `md-suite` | E | Runs the full suite, kind run. R: `md-suite.json` (needs md-ffi, md-server-api) | all units (P:317) | 1.4 / 2.6 M, hc1-0110 (R, P:317) | No |
| `md-face-litert` | E | LiteRT FFI adapter, tests `litert_inv_001-004`. R | `md-face`, `md-c-ports` (R); P:318 says D5 decided and I3 installed | 7 / 11 M in P:318; 4 / 10 M in R (the two files differ) | Yes: D5, which face model and its licence (P:384), I3 install (P:359). Default if not decided: face checks off, pairing goes on (P:384) |
| Coordinator, after wave 1 | all | Continues through the waves, new session at hand-over line | | about 6 M more (P:320); 3 / 6 M in the price table (P:371) | No |

Wave counts (plan rows, as P:299-318 groups them): wave D 3 plan rows (shell; driver UI rows; android-checks), 7 units counting the five `md-x-dui-*` rows separately; wave E 4 plan rows (runs; size and suite as one; face-litert), 5 units counting `md-x-size` and `md-suite` separately. Waves B and C: 0 remaining (all landed, section 2).

Other facts for the remaining work:
- Cap: 150 M by the user (P:363); shortfall about 12 M expected, and "A cap of 180 M covers waves B-E at full limits"; wave D "is the first start the present cap may refuse" (P:374). The current coordinator cap is 41 M (S:4-5).
- D-wave Gradle installs, D4 (P:357, P:383); D6 APK download at `mydriver.cc/app` recommended (P:385); D7 signing key (P:386); D8 FCM push, default polling (P:387).
- Android build outputs (`jniLibs\*\libmd_ffi.so`, `uniffi\md_ffi\md_ffi.kt`) are untracked; the shell must run `ops\android\build-lib.ps1` in its own copy first and needs JNA (C:14).
- Landing check does not run Kotlin/Gradle; the coordinator reruns `android\gradlew.bat assembleDebug testDebugUnitTest` on the landed tip (P:297, S:17).
- Wave E also states P46's through-the-tunnel checks stay P46's (P:346); the hosting runbook gates real data on R37 reboot test, R27 backup drill and O1 storage service (`docs\ops\HOME-HOSTING.md:286`).

## 1b. Not yet planned (no row exists)

| Item | Where it is mentioned | Notes |
|---|---|---|
| Driver views and commands in the backend (`DriverApp` over `md-client::Device`; K-D1 23 views, K-D2 commands) | D:19 (item 7: "No driver backend surface exists yet"); D:109 (section 6 item 1: "today none exist"); O:38 | C:`md-x-int-ffi-app`: `DriverApp` answers `notBuilt/not_built` (B:52 text: "DriverApp answers notBuilt/not_built"). Until built the driver pages run on stand-in data (D:19) |
| Shell features for the driver pages: K-D3 acts (scan_qr, in-app camera photo, face frames, permissions, open_maps, call_owner, whatsapp_owner, share_file, battery page), duty foreground location service with persistent notification, invite link `https://mydriver.cc/join/<code>` with App Links | D:110 (section 6 item 2), D:127-131 context of K-D3 at the contracts section; O:38 | `md-x-int-android-shell` row text (R) covers role choice, QR scan for the driver and share sheet; it does not list camera photo, maps, dialer, WhatsApp, foreground service or App Links |
| Server lookup of a typed invite code across households (bare code, per-invite tries limit plus per-device limit) | D:111 (item 3); O:38 | Length per Q1 (D:116) |
| Defect: owner `setup-invite` page makes up its own 6 digits instead of showing the server's code (`setup.js:131-136`) | D:112 (item 4: "defect report to its owner"); O:38 | Owner UI not the design session's to change |
| md-server answers 403, not 404, on another household's paths | C:18 (deviation 3: "the server owner decides which side changes"); P:340 (property 1 says 404, ADR-007 D6) | Host's isolation check accepts 403 or 404; `--strict-404` demands 404 |
| `docs\ops\HOME-HOSTING.md` additions: route `mydriver.cc` to md-server, md-storage as a service, reboot survival | `docs\ops\HOME-HOSTING.md:217` (DNS record shown as `api.<domain>`, not `mydriver.cc`); `:286` (no real data until reboot test R37, restore drill R27, storage service O1); `:402` (O1: no storage-host service exists); `:403` (O2: whether WSL2 starts at boot without sign-in; fallback Hyper-V, `:28`) | I did not find a row for these. P:293 says md-storage binds loopback on port 9000 in production; `md-x-int-storage` (landed) built the binary |
| Also found: wave E `md-face-litert` row sizes differ between P:318 (7 / 11 M) and R (4 / 10 M); `md-x-size` P:317 (1.4 / 2.6 M) and R (4 / 10 M) | P:317-318; R files | Stated so the orchestrator can reconcile |

## 2. Landed units

Land commit and time from `git log build` (all +0500). Tokens from helper notifications as recorded in the coordinator files; "start" is stated only where a file states it.

| Id | Land commit (tip) | Landed | Start | Tokens (file) |
|---|---|---|---|---|
| `md-x-int-wingate` | fb33fc5 (8fc684e) | 2026-12-09 03:40:05 | wave 1 setup commit 43cfbde 03:34:15 (git); not stated in a file | 62.8 K (B:9) |
| `md-x-int-skel` | bd41dbc (2d20655) | 03:42:53 | not stated | 153.9 K (B:10) |
| `md-x-int-ui-bridge` | 6dc2a58 (cd1c8f9) | 03:46:24 | not stated | 92.5 K (B:11) |
| `md-x-int-vm-scripts` | 4521b65 (a400197) | 03:51:17 | wave B message 2026-12-09 03:47 (B:22) | 51 K (B:28) |
| `md-x-int-storage` | b66fbb3 (f95c5a6) | 03:58:00 | 03:47 (B:22) | 141 K (B:29) |
| `md-x-int-public` | bd66de6 (e424934) | 03:58:53 | 03:47 (B:22) | 154 K (B:30) |
| `md-x-int-views-day` | 823b8b4 (0602bcb) | 04:01:43 | 03:47 (B:22) | 201 K (B:31) |
| `md-x-int-views-money` | 84ee208 (e542b6c) | 04:02:34 | 03:47 (B:22) | 195 K (B:32) |
| `md-x-int-owner-core` | 7cc7b93 (8ad53e1) | 04:03:55 | 03:47 (B:22) | 280 K (B:33) |
| `md-x-int-client` | d4028f9 (9c26e39) | 04:04:19 | 03:47 (B:22) | 273 K (B:34) |
| `md-x-int-storage-fix` | 56a8f64 (8969b5c) | 04:13:33 | wave C messages 04:05 and after (B:45) | 110 K (B:51) |
| `md-x-int-ffi-app` | d695c56 (c5295a1) | 04:20:07 | wave C 04:05 (B:45) | 299 K (B:52) |
| `md-x-android-lib` | 7889aab (d5c2004) | 2026-12-09 09:01:43 | not stated (S:14 says host started ~08:40; android-lib started beside it) | about 152 K (S:16, C:7) |
| `md-x-int-host` | 5891142 (bb1f4f2) | 09:20:33 | about 08:40 local (S:14) | about 515 K (S:14, C:8) |

Other landing facts: wave B seven helpers about 1.3 M tokens against 52 M of limits (B:36); host plus android-lib 667 K against 21 M of limits (C:22). Coordinator 2's own session read 42.4 M tokens spent at the gate (C:22). Landing-check times: host 55.2 s, android-lib 43.6 s, ffi-app 77 s, storage-fix 78.2 s (C:7-8, B:51-52). Android environment record landed in commit 696778f/0e1ac3e (git log); run I2 recorded DONE (O:54).

## 3. Critical path

Longest chain of dependent remaining units, from the rows' `needs` and the plan:

1. `md-x-int-android-shell` (needs `md-x-android-lib`, landed; gated by the cap, S:17; landing waits for `FLOW-P48`, P:320). The plan's own wave-D shell row does not include the driver features of section 1b; if those are routed into it, the chain starts earlier with the unplanned driver backend views/commands and typed-code lookup (D:109-111).
2. `md-x-int-android-checks` (needs the shell; R, P:315).
3. run: VM, emulator and simulation checks (needs all above landed; P:316).
4. Then the user's own phone test via the release APK link (P:346).

Side chain, off the critical path in the plan but needed before the release: `md-x-dui-shell` -> `md-x-dui-join/duty/pay/me` (parallel, D:122, D:132) -> loaded as pages by the shell; blocked on the user's go and Q1 (D:116, D:132, O:60). Tail chain for wave E: `md-face-litert` (D5) -> `md-x-size`; `md-suite` after all units (P:317-318, R).

DONE 2026-12-09 21:40
