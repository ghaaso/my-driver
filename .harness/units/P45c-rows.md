# P45c wave-F row files: check results

Plan cited: docs/plan/INTEGRATION-PLAN.md section 17 (P45c, 2026-12-09), the version at line 403.

## Row files written (18, in .harness/build-plan/)

md-x-int-drv-skel, -drv-duty, -drv-money, -drv-feed, -drv-ffi, -own-home2, -own-money2, -own-household, -own-invite, -srv-invite, -srv-404, -srv-traffic, -shell-acts, -shell-duty, -maps-pack, -archive-client, -dui-dob, -hosting-doc (each `md-x-int-<name>.json`). No other row file was edited.

## Deviations from the brief (hooks' readers explain why)

1. `phase` is "B", not "F". unit-gate.mjs `phaseB()` (line 269) applies the copy rules (U1 prompt checks, U3 write confinement) to phase "B" rows only; all 91 existing rows incl. the wave-C `md-x-int-*` rows are "B" or "driver-ui". "F" would be read but would leave the new builders unconfined.
2. `needs` hold plain row ids, not the dui-join style text ("md-x-dui-shell (code: ...)"). floor-gate.mjs `decide()` and unit-gate.mjs U1 compare each needs entry whole against landings/hand-backs, so an entry with trailing text never matches and the unit never becomes ready. The "(code)" condition is stated as a sentence in each row's `owns`. Existing rows md-x-dui-duty, -join, -me, -pay carry that text style and fail check 2 (below); not edited.
3. Lane "ui" (own-invite, dui-dob) and "docs" (hosting-doc) are new strings; readers accept any string (lane is only a WIDTHS key).

## Checks

| Command | Exit | One output line |
|---|---|---|
| scratch repo C:\my-driver-work\p45c-rowcheck (copy of .harness\build-plan, kit.json with copies_dir C:/my-driver-work/p45c-rowcheck-copies, one commit); `kit-unit.exe --project <scratch> start md-x-int-<u>` for the 18 | 18 of 18 exit 0 | `md-x-int-srv-traffic rc=0 C:\my-driver-work\p45c-rowcheck-copies\md-x-int-srv-traffic` |
| `kit-unit.exe --project <scratch> list` | 0 | 18 lines, `md-x-int-srv-traffic landed u/md-x-int-srv-traffic ...` (the list is of the 18 started rows) |
| node script with the text of floor-gate `readRows()` and unit-gate `rowOf()`, on .harness\build-plan, plus expected_M < limit_M, basis id, each need has a row | 1 | `rows loaded 115; bad 4` |

Check 2 detail: the 4 bad are the pre-existing md-x-dui-duty, -join, -me, -pay (needs entry `md-x-dui-shell (code: ...)` has no row of that exact name). All 18 new rows load with 0 bad (111 of 115 clean, the 4 not mine).

Cleanup: the scratch repo, its copies folder and my script folder (C:\my-driver-work\p45c-rowcheck-script) were deleted; nothing else in C:\my-driver-work was touched. Nothing was run in this repo's .harness state.

DONE 2026-12-09 22:10 +0500
