# My Driver Rust build: coordinator state (STAGED, not placed)

Staged form of `.harness\BUILD-STATE.md`. Source: P09 decisions P9-12, P9-13; `docs\plan\staged\build-kit\merge-note.md` section 6 (L126, L139-140). Place it only when the build starts (merge note in this folder). Before placing, replace `<coordinator-8-hex>` with the first 8 characters of the build coordinator's session id and delete this header block (everything above the first `Session` line). The coordinator's `Session` line must be the LAST `Session` line in the file (floor-gate binds the last one). Builders are helpers of the coordinator, so no other `Session` line is needed; never write a `Session` line with a real hex id for a session that is not meant to be held.

Session <coordinator-8-hex>, kind orchestrate

- Cap 350 M tokens
- Meter line 95 %

Work in hand: the My Driver Rust build, 43 host units (4 contract, 33 wave-3, 3 core, 2 top, 1 suite) and 4 gated rows. Plan: `docs\plan\BUILD-PLAN.md`; modules: `docs\architecture\MODULE-MAP.md`; rows: `.harness\build-plan\md-*.json`; widths: `.harness\WIDTHS.md`.

Checkpoint: after wave 2 (`md-skeleton`, `md-c-records`, `md-c-ports`, `md-c-wire` landed) the coordinator re-prices wave 3 from the measured cost of those four units (ORCHESTRATION section 5) and reports to the orchestrator before starting wave 3.

Hold md-x-android-lib, md-face-litert, md-x-size, md-x-load: android and operations rows wait for the user's install OK (download list item D3), 4 rows

## Units

One row per unit, written when the unit starts, updated at each landing. The agent id goes in the same call that starts the unit (ORCHESTRATION section 4). `landed exit` is `kit-unit land`'s exit code (0 or 6 count as landed); `target GB` is the size of `C:\my-driver-work\target-<unit>` at its last check, and the folder is deleted after the landing.

| unit | agent id | started | landed exit | target GB |
|---|---|---|---|---|
| (none yet) | | | | |

## Disk and widths

- Start hold: no new unit starts while `C:` has under 40 GB free (the coordinator reads the free space before each start; WIDTHS.md carries the matching rule and its numbers).
- After each landing the coordinator deletes `C:\my-driver-work\target-<unit>` for that unit and records the freed size.
- Widths: 8 units at once, 2 for server units (`.harness\WIDTHS.md`); builders' cargo commands go through `kit-queue --dir .harness\lane-cargo` (4 slots).

## Results

(none yet)

## Next step

Start wave 0: `md-skeleton` (kind build-invariant) after the user's OK for download item D1 (`cargo generate-lockfile` and `cargo fetch`, once).
