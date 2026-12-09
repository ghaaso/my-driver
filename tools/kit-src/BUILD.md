# kit-src: source and build of kit-unit and kit-queue

This folder holds the Rust source of the two programs in `.harness\bin\`: `kit-unit.exe` and `kit-queue.exe`, with their shared library crate `kit-core`. Nothing here is needed to run the project; the shipped `.exe` files already work. The source is here so that the repo stands alone (no harness-engineering repository, "HE", is needed to rebuild them).

## What the programs do

**kit-unit** (several writers in one project). Each unit of work gets its own git worktree and branch; units land one at a time, in the order called, through the project's own check, and a landing whose check fails is undone.
- `kit-unit start <name>`: makes branch `u/<name>` from the tip of the landing branch (`build`, made from HEAD on first use) and a copy at `<copies_dir>/<name>`; prints the folder. Called again it prints the same folder.
- `kit-unit land <name> [test file...]`: one landing at a time (`.harness\land.lock`; a second one is refused, exit 64). Re-checks any earlier merge that has no line yet, then `git merge --no-ff` in the landing copy `<copies_dir>\_landing`, then runs the check (`check_all`, or `check_one` per named test file) through the queue. Pass: the merge stays. Fail: the landing branch goes back to the commit before the merge. Nothing is pushed. One line per landing goes to `.harness\landings.jsonl`; the check output is kept in `.harness\landings\`.
- `kit-unit list`, `kit-unit report [--json]`: the units and their state; landed, failed, undone, conflicts and seconds waited and run.
- `--project DIR` selects the project (default: the folder it is called from).
- Exit codes: 0 done or landed; 1 check failed, merge undone; 2 textual conflict, merge aborted; 4 an earlier merge with no line failed its re-check; 5 no result, merge undone; 6 nothing to merge (already landed); 64 usage or set-up, nothing changed; 70 internal error.

**kit-queue** (the queue for heavy commands). `kit-queue [--dir DIR] [--label L] [--heap MB] [--timeout-s N] [--max-timeout-s N] [--wait-s N] -- <program> [args...]` lets only `capacity` commands run at once (slots; `<dir>\capacity.txt`), runs the command at below-normal priority, caps Node heaps, ends the command's whole process tree at its timeout, and logs start and end to `<dir>\log.jsonl`. `kit-queue [--dir DIR] --capacity [N]` reads or sets the slot count. Exit: the command's own code; 124 timeout; 75 no slot free within `--wait-s`; 127 command could not start; 64 bad usage.

Neither program accepts `--help`; with no arguments each prints its usage and exits 64.

## How this project calls them

- `.harness\kit.json` is read by `kit-unit` (and by `.claude\hooks\unit-gate.mjs`): `check_all` / `check_one` run `node tools/landing-check.mjs` (clippy `-D warnings`, then `cargo test`, `--offline --locked`) in the landing copy; `copies_dir` `C:/my-driver-work/units`; `landing_branch` `build`; `unit_prefix` `u/`; `queue_slots` 4.
- `.claude\hooks\unit-gate.mjs` refuses a builder's write outside its copy and a `git commit` on `build`; the landing branch moves only through `kit-unit land`.
- Heavy cargo commands of builders go through the cargo queue: `.harness\bin\kit-queue.exe --dir .harness\lane-cargo --timeout-s 900 -- cargo ...` (at most 4 slots; ORCHESTRATION section 4). This is a written rule; nothing wires it.
- Details: `docs\plan\staged\build-kit\merge-note.md`.

## Provenance

- Source: harness-engineering (HE) `harness-kit\rust\`, commit `131a78c679814c853c2ae2a4255aba7540a021c2`, copied 2026-12-05. Copied unchanged: `crates\kit-core`, `crates\kit-queue`, `crates\kit-unit` (no `target`), `Cargo.lock`, `rust-toolchain.toml` (1.100.0, components clippy and rustfmt).
- Changed: root `Cargo.toml` (members limited to the three crates; header comment rewritten; every lint and profile table unchanged); three source comments that cited HE files now say "HE original, not in this repo" (`kit-core\src\context.rs`, `lib.rs`, `tokens.rs`). No code changed. `Cargo.lock` is HE's file unchanged: it still lists the other HE crates, and `--locked` accepts it (cargo ignores them).
- Shipped programs: `.harness\bin\kit-unit.exe` SHA-256 `03026163c0abf5635037aee021bb1743438085b1555ee8391bdb50158809a83c`; `.harness\bin\kit-queue.exe` `6389f0bbc94957cfc986b8987162de4f21a334728639c11ad4ec298910fd9f78`. They are byte-identical to HE's own `target\release` builds of that commit (checked 2026-12-05).

## Build recipe

1. Toolchain: Rust 1.100.0 through rustup. `rust-toolchain.toml` selects it; rustup installs it when missing (needs the user's OK on a fresh PC).
2. Dependencies: `serde_json` 1 and `regex` 1 and their crates (27 packages in the lock, 12 used). Cargo runs here always with `--offline`. On a fresh PC the cargo cache is empty: run one `cargo fetch --locked` in this folder with the user's OK, then use `--offline` for everything.
3. Build into a folder outside OneDrive and outside the repo:

```
cd tools\kit-src
set CARGO_TARGET_DIR=C:\my-driver-work\target-kit
cargo build --release --offline --locked
```

   Programs: `%CARGO_TARGET_DIR%\release\kit-unit.exe` and `kit-queue.exe`. Tests: `cargo test --offline --locked` (59 pass).
4. The result will not hash like the shipped files (next section). Check it by running both and comparing the usage output.

## Build result (2026-12-05, this PC)

- `cargo build --release --offline --locked` into `C:\my-driver-work\target-kit`: exit 0, 21 s, no download.
- `kit-unit.exe` built `0b8501e2acc9ebcbb63f3ef2896ee6df4fee4643f1209006fec04780e824a53a`; `kit-queue.exe` built `d8095da1a744c19089b77d5e241f129219d58e5e06d81a12e4ad759875c9019c`. Neither equals the shipped hash.
- Cause: the hash depends on the build location. Building HE's own unchanged source with `--target-dir`/`CARGO_TARGET_DIR` set to two different folders gave two different hashes, neither the shipped one; only HE's default `target\release` gave the shipped hash. So a byte-identical rebuild is not expected; the code is the same.
- Usage output of built and shipped programs is identical: `kit-unit` prints `unit: usage: kit-unit start <name> | land <name> [test file...] | list | report   [--project DIR] [--json]`, exit 64; `kit-queue` prints its two-line usage, exit 64.
- Tests: 59 passed, 0 failed (kit-core 44, kit-queue 12, others 3).

## Replace the shipped programs with a rebuild

Only if there is a reason to. Copy the two built `.exe` files over `.harness\bin\kit-unit.exe` and `kit-queue.exe` while no `kit-unit land` or queue command runs. Their hashes then differ from the ones above, so `docs\harness\INSTALL-RECORD.md` (rows for the build kit) must be updated with the new hashes, the source commit and the build date, and `docs\plan\staged\build-kit\merge-note.md` stays as history. Run the programs with no arguments once to confirm the usage output.

## Future root workspace

This folder has its own `[workspace]`. When the app gets a root `Cargo.toml`, list `tools/kit-src` under its `exclude` (`exclude = ["tools/kit-src"]`), or cargo reports two workspace roots.

DONE 21:16

## macOS (Apple silicon), branch `mac-port`

Built 2026-12-06 on macOS 26.5.1 (arm64) from this folder, unchanged source, toolchain 1.100.0, with the cargo cache already holding the 27 locked packages (nothing fetched):

```
cd tools/kit-src
CARGO_TARGET_DIR=~/my-driver-work/target-kit cargo build --release --offline --locked
cp ~/my-driver-work/target-kit/release/kit-unit ~/my-driver-work/target-kit/release/kit-queue ../../.harness/bin/
```

- Programs: `.harness/bin/kit-unit` SHA-256 `dfb9d09475f04462f67cfa5a56f8dab2e0a868bf1d33720c29e6545e0f7c58a6`; `.harness/bin/kit-queue` `0f5946af41fe41a2786e55c463aca7428ac50c8e20875de19672fe6020f70f76`.
- Tests: `cargo test --release --offline --locked`: 59 pass (kit-core 44, kit-queue 12, 3 more).
- Checked by hand: both exit 64 with no arguments; `kit-queue` passes the command's exit code through, ends a timed-out command and its child processes (exit 124, SIGKILL, no processes left), and runs commands through `nice`. A `--timeout-s` under 5 acted as 5.
- The Windows `.exe` files stay beside them for Windows machines.
