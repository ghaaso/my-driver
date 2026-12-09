# P53-STATE: integration coordinator 3

Session 9a4506b0, kind build
Cap 1000 M tokens (the user, 2026-12-09 about 21:40: the usage meter is the limit)

## Work in hand
Close coordinator 2's six open wiring items (end of `.harness\units\P52-coordinator.md`). build = cb02b88 at the start (checked out in C:/my-driver-work/units/_landing). Three units, disjoint files, common brief `.harness\briefs\P53-common.md`; rows `.harness\build-plan\md-x-int-w3-{driver,owner,shell}.json`. Land each on build through `kit-unit land`; then once in _landing: cargo test --workspace --offline --locked, ops\android\build-lib.ps1, android\gradlew.bat assembleDebug testDebugUnitTest. Deliverable `.harness\units\P53-coordinator.md`, DONE line last.

## Units
| Unit | Agent id | Limit | Items | Status |
|---|---|---|---|---|
| md-x-int-w3-driver | a46e56b771700bfe5 | 8 M | 1 fold_duty tag 100; 5 traffic upload | LANDED 057d409 (tip b5232ac; first landing failed on xtask owner header, fixed, second pass 50.1 s) |
| md-x-int-w3-owner | a67405ee034378804 | 6 M | 2 COMMAND_NAMES; 4 find ownPoint/driverPoint | LANDED 68bcbe4 (tip 4d47101, check pass 24.7 s; find view keeps old keys when no find session) |
| md-x-int-w3-shell | a70bbeebf1144507d | 9 M | 3 fix, packTile/Search/Reverse + MapPacks.fetch, ACCESS_BACKGROUND_LOCATION; 6 MD_PACK_DIR hosting | LANDED 75511df (tip 14801bc, gradle testDebugUnitTest exit 0 in its copy) |

## Meter
Own reading before the starts (2026-12-10 ~01:58 local clock, usage tool): 5-hour 23 %, weekly all models 6 %, weekly Fable 3 %. build = cb02b88.

## Next step
Read the meter in an own message; kit-unit start the three; start three lean-build Sonnet helpers.
build = 057d409 (all three landed). Final run started: logs C:/my-driver-work/logs/p53-final-{suite,lib,gradle}.log (look for suite EXIT, lib EXIT, gradle EXIT).
- FINAL: all three landed (build 057d409); suite/lib/gradle green; deliverable written.
