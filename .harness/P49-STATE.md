# P49-STATE: integration coordinator

Session 4b5ede7a, kind build
Cap 87 M tokens
Cap raised 73 to 87 M by the orchestrator message of 04:05 (my own 6 M more + md-x-int-ffi-app 8 M limit = +14 M; the gate had counted 66.1 M spent). Earlier derivation (orchestrator message 2026-12-09 03:47): wave 1's 15 M (my 6 M plus three builders 9 M) + my 6 M more for wave B (expected about 3 M, basis r57-0173) + wave B units at full limits 52 M (11+8+8+11+7+4+3) = 73 M. The fanout gate counts the session's tokens spent so far (12.4 M at the first wave-B start attempt) plus limits against this cap.

## Work in hand
Wave B of docs\plan\INTEGRATION-PLAN.md section 10 (orchestrator message 2026-12-09 03:47): seven build units, all Sonnet lean-build, started together; land in finishing order through `kit-unit land`. work = build = 64b22e9 at the start. Main checkout stays on `work`, never switch it.

## Wave 1 (done, DONE line in .harness\units\P45b-coordinator.md)
wingate fb33fc5, skel bd41dbc, ui-bridge 6dc2a58 on build.

## Wave B units
| Unit | Agent id | Limit | Effort | Skills | Status |
|---|---|---|---|---|---|
| md-x-int-owner-core | afa9ccbf5e5d4ed6e | 11 M | high | C, M | LANDED 7cc7b93 (tip 8ad53e1; ~280 K tokens) |
| md-x-int-views-day | ab3f8acbcbfd2a621 | 8 M | medium | M | LANDED 823b8b4 (tip 0602bcb; ~201 K tokens; also edited int_skel_001 and 003 per orchestrator ruling) |
| md-x-int-views-money | af8779f6841b71e3e | 8 M | medium | M | LANDED 84ee208 (tip e542b6c; ~195 K tokens) |
| md-x-int-client | a8d734809500ec79e | 11 M | high | M, P, S | LANDED d4028f9 (tip 9c26e39; ~273 K tokens) |
| md-x-int-storage | ad4d2ae9331ef08bf | 7 M | high | M, P, S | LANDED b66fbb3 (tip f95c5a6; ~141 K tokens; findings: 004 does not use real HttpBackend (md-types dev-dep needs Cargo.lock); row hash rule breaks real Archive::put (plaintext hash vs sealed bytes)) |
| md-x-int-public | a110144163494375b | 4 M | high | M, S | LANDED bd66de6 (tip e424934; ~154 K tokens; ruling: mod int_public line is in scope; 002, 003 ignored for MD_PG_URL) |
| md-x-int-vm-scripts | a007c58bc79df5049 | 3 M | medium | none | LANDED 4521b65 (51 K tokens; sh -n and --print-plan rerun in _landing) |

## Rules from the orchestrator
Weekly meter (85 %) is the real limit. Stop and report a unit that loops on a failing check more than three tries or nears its limit. After a usage-limit cut-off: re-check each unit's copy and branch first; never re-issue a half-run landing. Cargo only through kit-queue (4 slots).

## Meter
Orchestrator 03:47: 5-hour 23 %, weekly 85 %. Own reading 2026-12-09 before the wave-B starts: 5-hour 25 %, weekly all models 86 %, weekly Fable 20 %.

## Next step
Wait for notifications (no polling). Land in finishing order via kit-unit land (background, log in C:/my-driver-work/logs/land-<unit>.log); delete each target folder after its landing. Stop a unit that loops on a failing check more than 3 tries.

## Wave C, one unit (orchestrator 04:05)
| md-x-int-ffi-app | a50eb469e37cff150 | 8 M | high | M, P, W | running (started 2026-12-09; meter before: 5-hour 44 %, weekly 88 %) |
Do NOT start md-x-int-host or md-x-android-lib until the orchestrator messages (rows being amended; re-read a row from disk before starting). Standing rule: a unit whose check is a new test file under an existing tests/it/ harness may append its single `mod <name>;` line to that main.rs, nothing else; quote it in the brief.

## Update 04:15 (orchestrator message after section 16 amendments; build = work = 2b4824b)
| md-x-int-ffi-app | a50eb469e37cff150 | 8 M | high | M, P, W | running; row amended (cycle.rs, nonce, raw r||s passkey, shared lines `mod int_ffi_app;` and `pub mod cycle;` in md-owner lib.rs); helper told, merges build |
| md-x-int-storage-fix | a5ebce9873ec3e1dc | 3 M | high | M, S | running (started after meter 5-hour 47 %, weekly 88 %) |
Order: land ffi-app and storage-fix (one at a time; each merges the current build; both edit Cargo.lock), THEN start md-x-int-host (amended row, 15 M, real-server tests int_host_005/006, Cargo.lock dev-dependencies in scope, no download; re-read the row from disk; read meter in an own message first) and land it when green. md-x-android-lib stays unstarted (Android tools not installed). Quote the standing mod-line rule in each brief. If my context passes ~270 K: write a successor brief and end with BLOCKED: only when no helper runs.
Context at 04:14: 244 K.

## Update 04:18
md-x-int-storage-fix LANDED 56a8f64 (tip 8969b5c; ~110 K tokens; landing check 78.2 s exit 0; extra dev-dependency md-core, workspace path, no download). Build now 56a8f64. ffi-app still running; it must merge build (Cargo.lock changed) before landing. Then start md-x-int-host.

## Update 04:25
md-x-int-ffi-app LANDED d695c56 (tip 96ff450; ~299 K tokens; landing check 77 s exit 0). Next: start md-x-int-host (row from disk, 15 M).

## Update 04:27, hand-over
No helper running. build = d695c56. Landed this session: wave 1 (3), wave B (7), storage-fix, ffi-app. Not started: md-x-int-host (meter 5-hour 92 %, weekly 93 %; my context 254 K), md-x-android-lib. Successor brief is in .harness\units\P45b-coordinator.md (end). Output has DONE.
