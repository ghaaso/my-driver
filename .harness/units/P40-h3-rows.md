# P40 H3: rows with no R1 ids, acceptance, plan cleanup

## 1. New test fields of the 12 rows (all other fields kept)

`tests.ids_source` of each: section 5 "Invariant tests of units with no R1 ids" of `docs/architecture/MODULE-MAP.md` (66 tests in one table: unit, file, name, what it checks, source).

| Row | tests.crate | tests.file | tests.ids |
|---|---|---|---|
| md-c-ports | md-core | crates/md-core/tests/it/c_ports.rs | ports_inv_001..007 |
| md-c-wire | md-wire | crates/md-wire/tests/it/c_wire.rs | wire_inv_001..007 |
| md-core-session | md-core | crates/md-core/tests/it/core_session.rs | session_inv_001..006 |
| md-face-litert | md-face-litert | crates/md-face-litert/tests/it/face_litert.rs | litert_inv_001..004 |
| md-ffi | md-ffi | crates/md-ffi/tests/it/ffi.rs | ffi_inv_001..006 |
| md-mapbuild | md-mapbuild | crates/md-mapbuild/tests/it/mapbuild.rs | mapbuild_inv_001..006 |
| md-push | md-push | crates/md-push/tests/it/push.rs | push_inv_001..005 |
| md-store-sqlite | md-store-sqlite | crates/md-store-sqlite/tests/it/store_sqlite.rs | sqlite_inv_001..007 |
| md-wire-codec | md-wire | crates/md-wire/tests/it/wire_codec.rs | codec_inv_001..006 |
| md-x-android-lib | md-ffi | crates/md-ffi/tests/it/x_android_lib.rs | ndk_inv_001..004 (gated MD_ANDROID=1) |
| md-x-load | md-server (was md-x-load) | crates/md-server/tests/it/x_load.rs | load_inv_001..004 (gated MD_SLOW, MD_PG_URL) |
| md-x-size | xtask (was md-x-size) | crates/xtask/tests/it/x_size.rs | size_inv_001..004 |

Checked again after P40's note (another helper ran my scratch `gen.mjs` three times at about 21:13): the 12 rows hold exactly the content above, MODULE-MAP section 5 exists once with 66 table rows (7+7+6+4+6+6+5+7+6+4+4+4). The script is deleted; my scripts are now `p40-h3-*` in the scratchpad.

## 2. Acceptance

Finding: `kit-unit` reads no row fields at all (main.rs: verbs start/land/list/report; it only checks the unit name, `unit_name_ok`, and `kit.json`). The row readers are the hooks: `floor-gate.mjs` `readRows()` (needs a JSON object; `unit` or file name; prefix `md-`; `needs` array, `lane` string) and `unit-gate.mjs` `rowOf()` plus its checks (`kind`, `model` family, `needs`, `skills` array, `limit_M`). `tests` is read by neither.

| Command | Exit | Tail |
|---|---|---|
| scratch repo `C:\my-driver-work\rowcheck` (git init, copy of `.harness\build-plan`, `kit.json` with `copies_dir` = scratch folder), then for each of the 47 rows `.harness\bin\kit-unit.exe --project <scratch> start <unit>` | 47 of 47 exit 0 (first try failed 47x with exit 64 "check_one must hold {file}": my kit.json, fixed) | `start md-x-size rc=0` |
| `kit-unit.exe --project <scratch> list` | 0 | 47 lines, `md-x-size  landed  u/md-x-size  <scratch copies>/md-x-size` |
| `node p40-h3-rowload.mjs .claude\hooks .harness\build-plan` (runs the hooks' own `readRows` and `rowOf` text, extracted from floor-gate.mjs and unit-gate.mjs, plus the field checks above and that every `needs` has a row) | 0 | `rows loaded 47; bad 0` (run before and after the 21:13 rewrite and again at the end) |
| negative control in the scratch copy: `md-push` without `limit_M` and with a need `md-nope` | 1 | `BAD md-push limit_M/expected_M; need without row md-nope` |

No rows needed fixing beyond task 1. Scratch repo, its worktrees and copies folder deleted (`C:\my-driver-work` now holds only what was there before, except `target-he` and `target-he2`, which were gone when I listed it after the run; I deleted only `rowcheck`, `rowcheck-copies` and two log files I made). Nothing was run in this repo's `.harness` (no `.harness\BUILD-STATE.md` or `WIDTHS.md` created).

## 3. BUILD-PLAN and staged files

- `docs/plan/BUILD-PLAN.md`: row-fields section lists the 12 units and points to MODULE-MAP section 5; section 5 "Tests" mentions the invariant tests; new section 11 "First step of the build" (placement by the teammate's orchestrator at build start in merge note section 4 order, with the three reasons: BUILD-STATE needs the coordinator's id, WIDTHS read at once by count-gate, `crates` in builds.json refuses writing helpers naming `crates`; plus measure free space and processors on the build machine and set `kit.json` and `LANDING_TARGET`). PC facts replaced: "199 GB free" (now measure, hold under 40 GB free), the meter readings of 2026-12-05, "this PC", "outside OneDrive" (now outside the repository and any synced folder, default folder named).
- `docs/architecture/MODULE-MAP.md`: new section 5 (66 tests), coverage line points to it.
- `docs/plan/staged/build/WIDTHS.md`: "199 GB" and "outside OneDrive" reworded. `merge-note.md`: the "199 GB" sentence reworded; hashes table updated: WIDTHS.md now `94d5c09bc1d3683a17a8abb7c6cdc24a780b0f7f2bf65cc455602909e6b50500` (recomputed); `builds.json` (`0a1e386e...0be7`) and `BUILD-STATE.md` (`f90109b4...4749`) unchanged and re-verified. `builds.json` and `BUILD-STATE.md` needed no change.

## 4. Search

`grep -rn -E "Users[\\/]User\b|OneDrive|harness-engineering[\\/]|EMS_workshop"` over BUILD-PLAN.md, `docs/plan/staged/build`, MODULE-MAP.md, `.harness/build-plan`: no output, exit 1 (zero hits). Also zero for "199 GB", "24 processors".

## 5. Open points

1. `tests.crate` of md-x-size (xtask) and md-x-load (md-server) changed from names that are not crates; md-x-android-lib tests md-ffi's build. P40 may prefer other homes.
2. `.harness/kit.json` (not in my file list) still holds this PC's facts: absolute `C:/Users/User/OneDrive/.../tools/landing-check.mjs` in `check_one`/`check_all`, "24 processors" in its note, `copies_dir` `C:/my-driver-work/units`. The teammate must rewrite it (BUILD-PLAN section 11 says so). `tools/landing-check.mjs` also names OneDrive in comments and messages.
3. `md-c-ports` tests span several crates' fakes from a file in md-core; where the contract-test suites live (md-core testkit or each crate) is not settled by P9.
4. `md-mapbuild`: the road-pack format is owned by `md-maps-pack` (parallel unit); mapbuild_inv_001 uses golden counts, not the reader.
5. `md-push` push_inv_004 (gone token gives typed error) and `md-face-litert` litert_inv_001 (stub C API on host) are inferences, marked in the table source column.
6. Meter, widths (8) and queue slots (4) remain proposals until measured on the teammate's machine.

DONE 2026-12-05 21:16
