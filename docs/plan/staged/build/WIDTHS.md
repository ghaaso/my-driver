# My Driver Rust build: widths (STAGED, not placed)

Staged form of `.harness\WIDTHS.md`. count-gate reads the live file at once, so this is placed only when the build starts (merge note in this folder). Source: P09 decisions P9-12 and P9-13; ORCHESTRATION section 4 (L103-104). Only lines that start at their first column with `width "` or `hold "` are declarations; this prose and the indented examples are ignored, and the file must not gain a prose line starting that way.

A start's description is `<kind>: Rust <unit>`, for example `build: Rust md-fuel`; patterns match the whole description, `*` is any text.

width "build*: Rust md-*" 8: 8 unit copies x about 5 GB targets = about 40 GB of target folders at once; measure the free space of the build drive first and hold new starts under 40 GB free; raise after wave 3 measures target size
width "*: Rust md-server*" 2: two server units at once, heavy tokio and axum targets; 2 gated builders ran at once in HE (PARALLEL-AUDIT.md:124)

Rules that no hook enforces (written here for the coordinator; ENFORCEMENT-MATRIX section 4.4 row stays "builders' cargo runs stay a written rule"):

- Cargo through the queue: every cargo command of a builder runs as `.harness/bin/kit-queue --dir .harness/lane-cargo --timeout-s 900 -- cargo <args> --offline --locked` (on Windows the program is `.harness\bin\kit-queue.exe`). At most 4 run at once, so 8 writers share 4 compile slots (ORCHESTRATION section 4 L104; `kit.json` `queue_slots` 4).
- Target folders: each unit builds into `~/my-driver-work/target-<unit>` (on Windows `C:\my-driver-work\target-<unit>`) (outside the repository and any synced folder; default folder of this repo's kit.json, change with `copies_dir` and `LANDING_TARGET` on a machine with another work folder). The coordinator deletes that folder after the unit lands.
- Disk floor: the coordinator holds new unit starts while the disk holding `~/my-driver-work` has under 40 GB free, and records the free space it read in BUILD-STATE.md.
- Raise the 8 only from a measurement: after wave 3 starts, the coordinator reads the largest target folder size and reports it; the width changes only on the orchestrator's word.
