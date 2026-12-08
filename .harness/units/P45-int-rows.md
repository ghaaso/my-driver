# P45-int-rows: result

Cited plan: `docs\plan\INTEGRATION-PLAN.md` §3.1, §4, §5 (P45, 2026-12-08).

## Row files written (`.harness\build-plan\`)

| File | kind/model | needs | expected/limit M | basis | skills | lane | tests.file |
|---|---|---|---|---|---|---|---|
| md-x-int-skel.json | build/sonnet | [] | 1.5 / 3 | r58-0104 | C,M | contract | crates/md-owner/tests/it/int_skel.rs (4 ids) |
| md-x-int-ui-bridge.json | build/sonnet | [] | 1 / 2 | r58-0104 | none | adapter | prototype/owner-ui/test/bridge.test.mjs, crate none (4 ids) |
| md-x-int-vm-scripts.json | build/sonnet | [] | 1.5 / 3 | r58-0104 | none | adapter | ops/vm-test/e2e.sh, crate none (4 ids) |
| md-x-int-owner-core.json | build/sonnet | skel | 7 / 11 | r57-0173 | C,M | domain | crates/md-owner/tests/it/int_owner_core.rs (5 ids) |
| md-x-int-views-day.json | build/sonnet | skel | 5 / 8 | r57-0173 | M | domain | crates/md-owner/tests/it/int_views_day.rs (5 ids) |
| md-x-int-views-money.json | build/sonnet | skel | 5 / 8 | r57-0173 | M | domain | crates/md-owner/tests/it/int_views_money.rs (5 ids) |
| md-x-int-client.json | build/sonnet | skel | 7 / 11 | r57-0173 | M,P,S | adapter | crates/md-client/tests/it/int_client.rs (5 ids) |
| md-x-int-host.json | build/sonnet | skel, client, owner-core | 7 / 11 | r57-0173 | M,P,S | top | crates/md-owner-host/tests/it/int_host.rs (6 ids) |

Notes: skills letters per BUILD-PLAN (M error-handling, P async, C type-design, S security-audit); the two non-Rust rows carry `[]`. Phase `B` on all. Lane is my choice from BUILD-PLAN's lane list (contract/domain/adapter/top); the plan names none. Owns carry the §4 files, the K-ids produced or consumed, the "Every Rust unit" rule and the "Dependency rule".

## Checks

| Command | Exit | One output line |
|---|---|---|
| scratch repo `C:\my-driver-work\p45-rowcheck` (git init, copy of `.harness\build-plan`, `.harness\kit.json` with `copies_dir` = `C:/my-driver-work/p45-rowcheck-copies`, `check_one` with `{file}`); `.harness\bin\kit-unit.exe --project <scratch> start md-x-int-<unit>` for each of the 8 | 8 of 8 exit 0 (first try 8x exit 64: I put kit.json at the repo root instead of `.harness\`; fixed, not a row fault) | `start md-x-int-host rc=0 C:\my-driver-work\p45-rowcheck-copies\md-x-int-host` |
| `kit-unit.exe --project <scratch> list` | 0 | 8 `md-x-int-*` lines, e.g. `md-x-int-vm-scripts  landed  u/md-x-int-vm-scripts  C:/my-driver-work/p45-rowcheck-copies/md-x-int-vm-scripts` |
| node script in my scratch folder: the text of `readRows()` (floor-gate.mjs) and `rowOf()` (unit-gate.mjs) run on `.harness\build-plan`, plus kind, model, skills array, limit_M > expected_M and every `needs` has a row | 0 | `rows loaded 85; bad 0` |

Scratch repo, its copies folder and my script deleted; `C:\my-driver-work` holds `build.log`, `p45-clippy.log`, `target-kit` as before. Nothing else touched; no commit, no `.harness` state created.

DONE 2026-12-08 22:39
