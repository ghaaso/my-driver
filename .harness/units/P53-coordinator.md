# P53-coordinator: wiring items of coordinator 2 closed, three units landed on build

Deliverable: this file. build = cb02b88 -> 057d409. Meter before the starts (own message): 5-hour 23 %, weekly 6 %, Fable 3 %. Cap line in P53-STATE.md: 1000 M (the user: the meter is the limit). Helpers (Sonnet lean-build): about 0.44 M tokens in all (owner 66 K, shell 173 K, driver 191 K).

## Units (rows in .harness/build-plan/md-x-int-w3-*.json, common brief .harness/briefs/P53-common.md)
| Unit | Items | Merge | Tip | Landing check |
|---|---|---|---|---|
| md-x-int-w3-owner | 2 (approve_reward, propose_goal, send_statement, send_thanks reach `handle` by name: added to EXTRA_COMMAND_NAMES, the pin of 29 stays); 4 (find view returns ownPoint and driverPoint as {lat,lng}) | 68bcbe4 | 4d47101 | pass 24.7 s |
| md-x-int-w3-shell | 3 (fix on duty_start/duty_end/emergency/parking_photo was already attached by shell-duty in the form md-driver reads; MDNative packTile/packSearch/packReverse; MapPacks.fetch() once after a signed-in sync; ACCESS_BACKGROUND_LOCATION as a second request; TrafficFixSender sends traffic_fix while on duty); 6 (MD_PACK_DIR in HOME-HOSTING.md section 2.5 and rebuild.sh env template) | 75511df | 14801bc | pass (nothing to run for non-Rust diff) |
| md-x-int-w3-driver | 1 (fold_duty accepts an owner-authored TermsAccepted tag 100 as profile accepted); 5 (driver command traffic_fix; DriverApp summarises with md-traffic over the phone's road pack and sync posts to /v1/households/{h}/traffic-speeds with Idempotency-Key; a failed post is kept for the next sync) | 057d409 | b5232ac | first landing failed on xtask (owner header of x_driver_cycle.rs named two things); fixed, undone merge, second landing pass 50.1 s |

## Final checks, once, on 057d409 in _landing
- `cargo test --workspace --offline --locked`: exit 0, 110 `test result: ok`, 0 failed (log C:/my-driver-work/logs/p53-final-suite.log).
- `ops\android\build-lib.ps1`: exit 0 (p53-final-lib.log).
- `android\gradlew.bat --no-daemon assembleDebug testDebugUnitTest`: BUILD SUCCESSFUL, exit 0 (p53-final-gradle3.log). The first two attempts of this step did not run Gradle (cmd /c from Git Bash, then Start-Process could not find gradlew.bat); nothing had failed, only the invocation; the third ran it.
- Ignored tests (PostgreSQL, WSL, device) did not run; no emulator ran.

## Things the end-to-end tester should know
- Pack: md-mapbuild is a library without a command-line program; HOME-HOSTING.md section 2.5 builds the pack with a throwaway cargo example and needs an OSM PBF extract of the city. Until that is done /v1/packs answers 404 and phones use sketch maps; traffic summaries need the road pack on the phone.
- find view keeps its old key set when there is no find session at all (int_own_home2_001 pins it); with a session the points are {lat,lng} or null.
- x_ops_scripts tests are cfg(unix): they ran 0 tests on this PC; the template line was checked by hand against the leak scanner.
- Driver unit gaps: the car's usual speed per edge is in memory only; the city comes from the pack's nearest place or "unknown"; a fix is not matched to a road whose first point is in the neighbouring tile.
- Still open from coordinator 2 (not in this task): decision view for expense claims, open_find using the household id as the car id, typed-code lockout in memory, null view fields, PostgreSQL-only tests.

DONE 2026-12-10 02:12
