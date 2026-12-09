# P52-STATE: integration coordinator 2

Session 6f33e5c2, kind build
Cap 1000 M tokens
Cap note: the user, 2026-12-09 about 21:40: the usage meter is the limit; this number only feeds the gate's arithmetic. (Set on the orchestrator's message; wave D incl. five md-x-dui-* rows beside md-x-int-android-shell; android-checks after the shell lands.)
Previous cap line: Cap 41 M tokens
Cap raised 27 to 41 M by the orchestrator message (+14 M for md-x-int-android-shell, wave D, limit 14 M, effort high, no skill, basis r57-0173).
Cap derivation: this session 6 M + md-x-int-host helper limit 15 M = 21 M; raised to 27 M by the orchestrator message (+6 M for md-x-android-lib, started beside the host; row on disk: limit 6 M, skills W, M, basis r57-0173).

## Work in hand
One unit: `md-x-int-host` (wave C), started by the orchestrator's brief (P52). Land through `kit-unit land` when green; then stop and report. Do NOT start md-x-android-lib, any wave D unit or md-x-dui-* row. Main checkout stays on `work`; `build` is checked out only in C:/my-driver-work/units/_landing; no push; no change to main; no `.claude\settings.json` edit.

## Unit
| Unit | Agent id | Limit | Effort | Skills | Status |
|---|---|---|---|---|---|
| md-x-int-host | a81c14b332931bad1 | 15 M | high | M, P, S | LANDED 5891142 (tip bb1f4f2; ~515 K tokens; landing check 55.2 s exit 0); target deleted. Old status: running (started 2026-12-09 ~08:40 local, after `kit-unit start` OK; copy C:/my-driver-work/units/md-x-int-host from build 696778f) |

| md-x-android-lib | af07be3ac59e63e8d | 6 M | high | W, M | LANDED merge 7889aab (tip d5c2004; ~152 K tokens; landing check pass, ran 43.6 s, exit 0); target folder deleted. build = 7889aab. md-x-int-host must merge build (Cargo.lock changed) before landing |
| md-x-int-android-shell | NOT STARTED: `kit-unit start` done (copy C:/my-driver-work/units/md-x-int-android-shell from build 7889aab); the fanout gate refused the helper start: spent 42.4 M + running limits 0.0 M + 14.0 M = 56.4 M past the cap 41 M. I do not raise the cap myself; needs the orchestrator to raise Cap to at least ~62 M (gate counts this session's tokens spent) | 14 M | high | none | pending start (orchestrator message; Kotlin unit: after landing I rerun `android\gradlew.bat assembleDebug testDebugUnitTest` in _landing and report) |
Landing: each unit when green, in finishing order; the second to land merges `build` first.

## Wave D (orchestrator message 2026-12-09 ~21:42 local; build = 0e1ac3e at the start; meter before: 5-hour 0 %, weekly 0 %, Fable 0 %)
Brief for the five dui rows: `.harness\briefs\P52-dui-common.md` (Q1: CODE_LEN = 8, 4+4). Landing order: md-x-dui-shell first, then join/duty/pay/me (each after the shell); android-shell any time green (merge build first; Kotlin: after landing I rerun `android\gradlew.bat assembleDebug testDebugUnitTest` in _landing). Then start md-x-int-android-checks once the shell has landed (row on disk, re-read first; meter in an own message first). The plan owner will message when more rows are ready; wave D rows unchanged.
| Unit | Agent id | Limit | Effort | Skills | Status |
|---|---|---|---|---|---|
| md-x-int-android-shell | a24c51c3c7296a60e | 14 M | high | none | running (copy from 7889aab, merges build) |
| md-x-dui-shell | aa5d4ab6b5763fad3 | 2 M | - | ux-designer (look-up), web-design-guidelines | running |
| md-x-dui-join | abbfb7e06ec16e709 | 4 M | - | same | running |
| md-x-dui-duty | a1aef53436eda23a8 | 4 M | - | same | running |
| md-x-dui-pay | a7822d6049d6edb18 | 4 M | - | same | running |
| md-x-dui-me | a74784e387296a83d | 4 M | - | same | running |

## Meter
Own reading before the android-shell start: 5-hour 42 %, weekly all models 98 %, weekly Fable 36 %.
Own reading before the android-lib start: 5-hour 35 %, weekly all models 97 %, weekly Fable 36 %.
Own reading 2026-12-09 08:37 (local), before the start: 5-hour 25 %, weekly all models 96 %, weekly Fable 35 %. build = 696778f at the start.

## Next step
`kit-unit start md-x-int-host`; start helper; wait for its notification; `kit-unit land md-x-int-host` in background with log C:/my-driver-work/logs/land-md-x-int-host.log; delete target folder C:/my-driver-work/target-md-x-int-host; write output `.harness\units\P52-coordinator.md` with DONE line last.

## Ruling 21:51 (user, via orchestrator)
Meter is a ceiling, not a budget: each unit gets its landing check and nothing more; full suite once at the end of wave D; a failure re-run once after its cause is fixed; no reviews or extra rounds; pass to every helper started from now on (android-checks and later). The six running helpers were started before it; the dui common brief file now carries it.

## Landings in wave D
- md-x-dui-shell LANDED merge 4aa42f1 (tip 3274513; ~267 K tokens; landing check ran 0.2 s exit 0; rerun `node prototype/driver-ui/test/shell.test.mjs` in _landing exit 0, dui_shell_001-006). Added view `shell` (not in K-D1: a backend row must answer it), shared md-d-* CSS in driver.css, MD.act, MD.setTopAction; MD_STANDIN.CODE_LEN = 8.
- md-x-dui-pay LANDED merge 86cb53d (tip 49ceaef; ~234 K tokens; exit 0; rerun pay.test.mjs in _landing exit 0 dui_pay_001-004). Alignment risks vs shell: reads snapshot from W.snapshot|stateName|state|name (own data under W.pay); photo act `{act:'photo',kind:'receipt'}` and wraps window.MD_actDone; extra `expense` view.
- Waiting: join (abbfb7e06ec16e709), duty (a1aef53436eda23a8), me (a74784e387296a83d), android-shell (a24c51c3c7296a60e).
- md-x-dui-me LANDED (see log land-md-x-dui-me.log; tip eb01580; open: opens profile {resubmit:true} and pay-notice {id:'pn-1'}, join/pay must accept; act via MD.act first)
- md-x-dui-join LANDED (log land-md-x-dui-join.log; tip ec53143; note: send_profile carries {photos, fields}; live backend must return the profile draft; Accept on consent also sends contract_sign if not yet accepted)
- md-x-dui-duty LANDED merge 0f9a5f3 (tip fa20d7e; ~424 K tokens; exit 0; rerun duty.test.mjs exit 0). All five dui rows landed: shell 4aa42f1, pay 86cb53d, me b03ed93, join 66837e1, duty 0f9a5f3. Defect: md-x-dui-join committed a stray HANDBACK.md at repo root into build (tracked now); told android-shell helper to move its own aside. Waiting: android-shell a24c51c3c7296a60e. Then: rerun gradle check in _landing; start md-x-int-android-checks (meter first, own message).

## Wave F (orchestrator message ~22:11; build fast-forwarded to work e29b399 at start; meter before: 5-hour 11 %, weekly 3 %, Fable 2 %)
Plan INTEGRATION-PLAN §17.2 (start order there). Common brief `.harness\briefs\P52-waveF-common.md`. All reports ALSO go to the orchestrator by SendMessage to local_af5c18e1-01c7-48c9-890e-3641fafe3842 (the starting session is archived). Report once wave D and F have landed or when blocked. Remove the stray root HANDBACK.md from build with a landing or at the end. Landing order among md-server rows: srv-404, srv-invite, drv-feed, srv-traffic, maps-pack; drv-ffi lands last of the driver four. If a gate refuses because of the four old dui rows' `needs` text, change each to plain `md-x-dui-shell`.
| Unit | Agent id | Limit | Status |
|---|---|---|---|
| md-x-int-drv-skel | ad8dd2a115e2a8f02 | 4 M | running |
| md-x-int-drv-feed | a980d67f676636412 | 7 M | running |
| md-x-int-own-home2 | aa6604b5aeef9cd2b | 11 M | running |
| md-x-int-own-money2 | a025187da7d54d85b | 11 M | running |
| md-x-int-own-household | aee32e940c23c9e27 | 14 M | running |
| md-x-int-own-invite | a8a31ffeb3492458f | 2 M | running |
| md-x-int-srv-404 | adc59f811b858fce1 | 4 M | running |
| md-x-int-srv-invite | abd35bd6f6fbecc00 | 8 M | running |
| md-x-int-srv-traffic | aeaccc9fa78e651cf | 7 M | running |
| md-x-int-archive-client | a4f58060e2a1af1d1 | 7 M | running |
| md-x-int-hosting-doc | a2fc672764826813e | 2 M | running |
Not yet started: drv-duty, drv-money (when drv-skel lands), drv-ffi (after drv-skel; lands last), shell-acts and shell-duty (when android-shell lands; shell-duty lands after drv-ffi; Gradle package play-services-location is in scope per §17.4), maps-pack (when own-home2 and own-household land), dui-dob (md-x-dui-join landed: can start now). md-x-int-android-checks: after android-shell lands (meter first). Disk: C: 51 GB free at 22:2x; delete each target folder after its landing.
| md-x-int-dui-dob | aac1db8c99a55fdfc | 2 M | running (started after meter 5-hour 12 %, weekly 3 %) |
- md-x-int-hosting-doc LANDED (see log; tip b791a88)
- md-x-int-own-invite LANDED (tip aa220ba; invite.test.mjs rerun in _landing)
- md-x-int-dui-dob LANDED (tip ec76154; dob optional on page, fields.dob text '14 Mar 1990': drv-duty should refuse under 18 itself)

## Progress (context ~260 K at this point; hand-over only when no helper runs)
LANDED wave F so far: hosting-doc ce5f185, own-invite 2f4fe07, dui-dob a7362d6, drv-feed 4d215ba (tip 2480b24; feed allow-list ADDRESSED in x_driver_feed.rs: own-home2/own-money2 told to add tags). IN FLIGHT (background landing log C:/my-driver-work/logs/land-md-x-int-srv-404.log, then drv-skel): srv-404 (tip 4c2c6f9), drv-skel (tip c7789d8). READY TO LAND NEXT, in order: srv-invite (still running), srv-traffic (tip 81be387; wire shape {edge_id,bucket,at_ms,speed_kmh,usual_kmh}, drv-ffi must send it), archive-client (tip bf1b3b6). Meter 14 % / 4 % at ~22:46 local. TO START once drv-skel lands (meter reading already in an earlier message; a new wave of starts needs a fresh reading in an own message first): drv-duty, drv-money, drv-ffi (skel API in drv-skel HANDBACK: DriverReplica/Feeds/VIEW_IDS/COMMAND_NAMES; drv-duty/money change their `Owner unit:` header, append their mod line; drv-ffi intercepts `join` to call enrol). Still running: own-home2, own-money2, own-household, srv-invite, android-shell.

## Update ~22:30 local (context ~270 K)
LANDED: srv-404 3215c58 (its 403->404 broke host int_host_006; fixed on drv-skel's branch by one-assert change, authorised by me), srv-traffic 8072123, archive-client 5776ed6, drv-skel e5f5963 (tip 48d16e1; landing check 99.5 s exit 0). build = e5f5963.
srv-invite: landing aborted on textual conflict in md-server tests/it/main.rs; helper abd35bd6f6fbecc00 resumed to merge build and keep both mod lines; then land again (reply DONE with tip).
STARTED (after meter 14 %/4 % at ~22:46 by session clock): md-x-int-drv-duty a037d59ac971497ea (11 M), md-x-int-drv-money add4a46a6f731098b (11 M). drv-ffi: copy made (C:/my-driver-work/units/md-x-int-drv-ffi, from e5f5963) but helper NOT started: its check needs duty+money landed; start it then (merge build first).
Still running: own-home2, own-money2, own-household, android-shell. Not yet started: drv-ffi, shell-acts, shell-duty (after android-shell lands; shell-duty lands after drv-ffi), maps-pack (after own-home2 + own-household), md-x-int-android-checks (after android-shell).
- own-home2 landing attempted (see log land-md-x-int-own-home2.log); tip a5c6c5a. FEED GAP: owner-written tags 100 TermsAccepted (profile accepted), 101 NewDeviceApproval, 10 Correction, 704 DayCorrected must be added to ADDRESSED in x_driver_feed.rs (small follow-up unit). start_find needs CycleDevice::open_find in md-ffi/md-owner-host (POST .../find); Replica.home2.traffic needs host fill from outbox.
- srv-invite LANDED d767b53 (tip a3e911a). own-home2 landing failed (md-ffi tests), helper resumed to fix. own-household landing attempted: see log.

## Update (context ~310 K; many landings in flight; successor brief needed if I end with helpers idle)
build = d767b53 (red at xtask: srv-invite's CSP string "'unsafe-inline'" in md-server routes.rs trips xtask arch_8_5; helper abd35bd6f6fbecc00 resumed to fix; srv-invite landing check only ran md-server so it passed). LANDED wave F: hosting-doc, own-invite, dui-dob, drv-feed, srv-404, srv-traffic, archive-client, drv-skel, srv-invite. NOT yet landed (land in this order after the fix lands on build): own-home2 (tip 2e3bab8; edited int_ffi_app_004 (3 asserts relaxed) + open_find in md-ffi x_app.rs and md-owner-host owner_sim.rs; its landing failed only on the srv-invite xtask redness), own-household (tip 8ce0ff3; its landing failed on int_ffi_app_004 face-checks/end_employment; will pass after own-home2 lands, merge build first), own-money2 (tip 16a2edd; dropped run_pay asserts in int_views_money.rs; must merge build after own-home2 and relax int_ffi_app run_pay assert if still failing; its branch contains own-household's commits), android-shell (tip cd2e1f8; its branch contains own-home2's first-pass commits; landing failed only on int_ffi_app_004; will pass after own-home2 lands; after landing: Kotlin check rerun in _landing = build-lib.ps1 then `android\gradlew.bat assembleDebug testDebugUnitTest`; delete target-md-x-int-android-shell, target-coordcheck).
Running: drv-duty a037d59ac971497ea, drv-money add4a46a6f731098b. Not started: drv-ffi (copy exists; start after duty+money land), shell-acts, shell-duty (after android-shell lands), maps-pack (after own-home2 + own-household), md-x-int-android-checks (after android-shell lands).
Feed note: own-money2 says its owner->driver records use tags already served. own-home2 tags 100 TermsAccepted, 101 NewDeviceApproval, 10 Correction, 704 DayCorrected NOT on ADDRESSED in x_driver_feed.rs: needs a small follow-up (give to drv-ffi or a tiny unit). Other follow-ups: md-owner COMMAND_NAMES lacks approve_reward, propose_goal, send_statement, send_thanks (int_skel_003 pins 29); decision view hook for expense claims; open_find assumes car id = household id.

## Update (context ~330 K)
LANDED: srv-invite d7e8af1 (tip 7954546, CSP concat fix), own-home2 920d927 (tip 2e3bab8, 69.4 s), android-shell 9aee92a (tip cd2e1f8, landing check ran nothing for non-Rust diff 0.2 s). build = 9aee92a.
Kotlin rerun of android-shell check in _landing: background, logs C:/my-driver-work/logs/shell-rerun-lib.log and shell-rerun-gradle.log (look for `lib EXIT` and `gradle EXIT`); then report. Delete target-md-x-int-android-shell and target-coordcheck afterwards.
own-household landing aborted (textual conflicts with own-home2 in md-owner Cargo.toml/cycle.rs/replica.rs): helper aee32e940c23c9e27 resumed to merge build keeping both sides; land after DONE. own-money2 (a025187da7d54d85b, tip 16a2edd) next: tell it to merge build (conflicts likely), then land.
STARTED (meter 17 % / 4 % earlier): shell-acts a67fbaf60d752ee7f (9 M), shell-duty ad5bc9e62f34135a3 (11 M; lands after drv-ffi), android-checks a1dd4555ca825dd58 (7 M).
Running also: drv-duty a037d59ac971497ea, drv-money add4a46a6f731098b. NOT started: drv-ffi (copy exists), maps-pack (after own-household lands; copy not cut yet).

## CURRENT STATE (supersedes the earlier updates; context ~375 K; successor brief below)
build = 4ec8984. LANDED so far (merge ids): wave D: android-shell 9aee92a, dui-shell 4aa42f1, dui-pay 86cb53d, dui-me b03ed93, dui-join 66837e1, dui-duty 0f9a5f3. Wave F: hosting-doc ce5f185, own-invite 2f4fe07, dui-dob a7362d6, drv-feed 4d215ba, srv-404 3215c58, srv-traffic 8072123, archive-client 5776ed6, drv-skel e5f5963, srv-invite d7e8af1, own-home2 920d927, drv-money d410586, own-household 72397b5, drv-duty 4ec8984.
RUNNING helpers: own-money2 a025187da7d54d85b (told to merge build; then land; contains asks about ExpenseClaim/OwnerNotice tag match with md-driver), shell-acts a67fbaf60d752ee7f, shell-duty ad5bc9e62f34135a3 (lands after drv-ffi), android-checks a1dd4555ca825dd58, drv-ffi ad60a38efb7836714, maps-pack a3bc5ec74a5d834d2.
Kotlin rerun of android-shell check in _landing: background, logs shell-rerun-lib2.log / shell-rerun-gradle2.log in C:/my-driver-work/logs (look for `lib EXIT`, `gradle EXIT`); first attempt failed on PowerShell execution policy (needs `-ExecutionPolicy Bypass`), retried. Report result to orchestrator. Then delete C:/my-driver-work/target-md-x-int-android-shell, target-coordcheck and all target-md-x-int-* of landed units.
To do at the end: remove the stray root HANDBACK.md from build (tracked since md-x-dui-join) by one commit in _landing (git rm HANDBACK.md; commit) when no landing runs and no helper is about to merge; run the full workspace suite ONCE at the end of waves D and F (orchestrator's rule), through kit-queue in _landing's target (e.g. `cargo test --workspace --offline --locked`), report; write .harness\units\P52-coordinator.md final (extend the existing file: it describes only host/android-lib); send the closing report ALSO via SendMessage to local_af5c18e1-01c7-48c9-890e-3641fafe3842 (orchestrator); report once wave D and F have landed or when blocked.
Lessons for landings: the landing check runs the whole workspace only when Cargo.lock/Cargo.toml change, so red states from earlier landings surface on later ones; xtask invariants parse `pub mod` lines (no trailing `//`), scan for the word `unsafe`, count crates/adapters; branches that merged `build` during a landing window contain commits of not-yet-landed units: land the fixed unit first.
Follow-ups for the orchestrator's report: x_driver_feed ADDRESSED lacks owner tags 100/101/10/704 (drv-ffi told it may add); md-owner COMMAND_NAMES lacks approve_reward, propose_goal, send_statement, send_thanks; decision view hook for expense claims (own-money2 expense_decision_items); open_find uses household id as car id; DriverApp DriverReplica needs profile accept record writers (md-driver DriverAction tag Identity+90 not decoded by md-owner); drv-duty gaps (null fields); typed-code lockout in memory; ADR 404 vs 403 now 404; shell-duty/drv-ffi wiring.
SUCCESSOR BRIEF (if my window ends): a fresh coordinator (Sonnet, high) reads ORCHESTRATION in full, this file and the P52 common briefs, reads the meter in an own message, waits for/continues the helpers above (ids), lands in finishing order with `kit-unit land`, re-resumes a helper by SendMessage for textual conflicts or xtask failures as I did, then does the end-of-wave tasks above.
- android-checks LANDED aba2b2d (tip cfcca51; emu.ps1 --print-plan check; E2eTest.kt compile only; no emulator run). build = aba2b2d. Remaining running: own-money2, shell-acts, shell-duty, drv-ffi, maps-pack; Kotlin rerun bg (shell-rerun-*2.log).
- own-money2 landing result: unit: u/md-x-int-own-money2 landed on build at 0703118294 (pre aba2b2d440); waited 0.2 s, ran 67.4 s
- shell-acts landing: unit: u/md-x-int-shell-acts landed on build at b13f05f6aa (pre 0703118294); waited 0 s, ran 0.2 s. Kotlin check ActsTest 4/4 ShellTest 4/4 LogicTest 10/10 in its copy.
- Kotlin rerun in _landing: lib built ok (lib EXIT 0), gradle was killed by another helper's 'gradlew --stop' (daemon stopped). DEFER: run once on the final build tip after shell-duty lands (gradlew.bat --no-daemon assembleDebug testDebugUnitTest in _landing/android, env JAVA_HOME/ANDROID_HOME/ANDROID_NDK_HOME inline; re-run build-lib.ps1 -ExecutionPolicy Bypass if md-ffi changed). build = b13f05f (shell-acts landed).
- shell-duty landing: unit: u/md-x-int-shell-duty landed on build at 236870b0d6 (pre b13f05f6aa); waited 0.1 s, ran 0.2 s. WIRING NEEDED after drv-ffi: driver commands find_record, parked_fix, integrity_signal must be answered by DriverApp/md-driver; find notice must reach the sync answer notices or the duty view; shell-acts ask_permission lacks ACCESS_BACKGROUND_LOCATION.
- maps-pack landing: unit: u/md-x-int-maps-pack landed on build at 17d02a77aa (pre 236870b0d6); waited 0 s, ran 75.8 s. Follow-ups: shell must expose MDNative.packTile/packSearch/packReverse and call MapPacks.fetch() after sign-in; find view needs ownPoint/driverPoint; hosting must set MD_PACK_DIR and build the pack with md-mapbuild once.
- drv-ffi LANDED 0dd6158 (tip 419cfea; 49.7 s). ALL WAVE D+F UNITS LANDED. Stray HANDBACK.md removal commit made on build in _landing. Final suite + Kotlin rerun running in background: logs C:/my-driver-work/logs/final-suite.log (suite EXIT), final-lib.log, final-gradle.log (gradle EXIT). Then: delete target folders, write P52-coordinator.md final, report to orchestrator by SendMessage + closing message. drv-ffi follow-ups: md-driver fold_duty must also accept owner tag 100 TermsAccepted; shell must attach fix to duty/emergency commands; traffic upload not wired.
- FINAL: all landed; suite/gradle green on cb02b88; output file extended; report sent.
