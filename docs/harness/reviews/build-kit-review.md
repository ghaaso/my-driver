# Review: batch B, the parallel build kit (staged)

FAIL: 1 breaking fault

One blind review (kind refute, Opus, high) of `docs\plan\staged\build-kit\` against the requirements in its brief. The builder's transcript and closing message were not read. The pass started again from the beginning after the app restart (about 15:44). Every result below comes from a check re-run after that restart.

## Hashes read (SHA-256, 2026-12-05 16:28 PST, after the restart)

All 19 staged files equal the merge note §2 table, and none changed during the review.

| Staged file | SHA-256 | Source and match |
|---|---|---|
| `.claude\hooks\hook-under-test.mjs` | 8c27a9a2350b1e5324efe72b62eac0be5ed2d646c9e155e12d5c987e05bdb20d | = HE HEAD = HE working copy |
| `.claude\hooks\builds.json` | 834f85c891f5a7c74f0fe0867100c5406834e32933219778b48915c70d1116e0 | new data |
| `.claude\hooks\builds.he-fixture.json` | 538461784f9343c76fe5eeaad42c023f816d0782e9e9946762564368c08ded20 | = HE working copy (untracked in HE) |
| `.claude\hooks\fanout-gate.mjs` | c0c4255a9e77d80ac2efe1ac6102e101d925a08e47387347959cb8b6c6e67406 | from HE HEAD `0b1841aa…` (the working copy `f925184f…` was not taken) |
| `.claude\hooks\fanout-gate.test.mjs` | 12d70ca2771e363b7cc5e8ed6b0066dc8b64cfb3584eabdf5ce4c011bae688e6 | from HE HEAD `30100487…` |
| `.claude\hooks\unit-gate.mjs` | ec49016b8b16a6aad1d4cf8d53768f29735e223aa64908c4927ff3694547dcba | from HE working copy `a81bd44f…` (untracked, no HEAD version) |
| `.claude\hooks\unit-gate.test.mjs` | 94160b0be220386a184b91b58d717b2c5a943c171df9d693085d4cda2a5126ff | from HE working copy `ab23a40f…` |
| `.claude\hooks\floor-gate.mjs` | a596caaa5af948a9b16a28e8920f63a762ff80f52fa2904b56ef580ec79b32a2 | = HE working copy (untracked) |
| `.claude\hooks\floor-gate.test.mjs` | 6cb738e7005c002879322e96ed6faef9ae2773dfc5bfe3033266349686305cf2 | from HE working copy `58bd7f8d…` |
| `.claude\hooks\build-kit.test.mjs` | 0daac4d6bcd505cf464876fa089d2409932cecd916818a06d0f88a4d14d0ace2 | new |
| `.claude\agents\lean-build.md` | 1c4e235f8faa864c9bd362de86adcfa645e2e978f583456cefea0ce960a86f9e | = HE HEAD = working copy |
| `.claude\agents\lean-run.md` | 4cce2da4168a5b6959ddfba31b3347f68ea59c240a065f29843af1996fb74024 | = HE HEAD = working copy |
| `.harness\kit.json` | ae3c30ae98f42d48453006db8a9b1e60dd1825d6f24796a7cbf52605f507a675 | new data |
| `.harness\journal\basis.jsonl` | 247c41af83f002a80ff76c31397cbc56b2d7a99e39d29c190c319555be286568 | new data (18 BJ records) |
| `.harness\bin\kit-unit.exe` | 03026163c0abf5635037aee021bb1743438085b1555ee8391bdb50158809a83c | = HE `harness-kit\rust\target\release\kit-unit.exe` (untracked build output) |
| `.harness\bin\kit-queue.exe` | 6389f0bbc94957cfc986b8987162de4f21a334728639c11ad4ec298910fd9f78 | = HE `…\release\kit-queue.exe` |
| `tools\landing-check.mjs` | a21ac7c9d06a30f7fd6e83fd519802a086412fcfd1f98f06160d94b83c3fe3aa | new code |
| `tools\landing-check.test.mjs` | b36094ea57aee2165c790c723858a64f6e545da55e2570198a8417b938d58981 | new code |
| `settings.proposed.json` | e9f4d42668e72be79fdfac9a6a9109735c11adb462d21e46e37ea4c895acbd12 | live `.claude\settings.json` `14892231…` plus the batch's wiring |
| `merge-note.md` | 70cbd9a38270a2220981621cd87660c73bd32b13f355ed4caccbe6c2b0c9149e | |

## Requirements

| # | Requirement | Verdict | Evidence |
|---|---|---|---|
| 1 | Ported code changes only paths, names and data, each one listed | holds | `diff` of each port against its HE source (HEAD for fanout-gate, working copy for the rest) gives exactly the lines in note §5. No logic line changed. |
| 2 | The `.exe` files are byte-identical | holds | The hashes above equal HE's built files. |
| 3 | The landing check fails when clippy or test fails | **FAIL** | Fault 1 |
| 4 | The settings add only this batch's wiring | holds | `diff` shows only added lines. The proposed file parses. With the two PreToolUse entries, the PostToolUse entry and `Stop` removed, its JSON equals the live file's. |
| 5 | The note is truthful about what each gate refuses and about sessions already running | holds | The runs below match note §6. The ambiguities are under "Remarks". |
| 6 | The ported tests run against the staged copies, and the new refusing tests fail when the code is broken | holds | 37/32/33/8/15 pass. With a mutant landing-check (a failing step no longer stops the check), 4 of 15 tests fail. |

## Fault 1: the landing check passes a merge that changes the root crate without running cargo (CONFIRMED)

- **Input.** A scratch git repository whose root `Cargo.toml` has a `[package]` (a single-crate app, or a workspace whose root is also a package). Branch `build` gets a `--no-ff` merge of a unit that changes only `src/lib.rs`. A fake cargo always exits 1: `LANDING_CHECK_CARGO=["node","failcargo.js"]`.
- **What happened.** `node tools\landing-check.mjs` printed `# landing check: no Rust crate touched` and `# landing check: pass (nothing to check)` and exited 0. Neither clippy nor test ran. The same merge run with `--all` called the failing cargo and correctly gave `FAIL`, exit 1. So in this layout a merge with code that fails clippy or test lands. kit-unit undoes a landing only on a non-zero exit, so this one stays.
- **What the requirement says.** Requirement 3: "it fails when either command fails". Note §8 says the default workspace is the top of the copy (no `--workspace` in `kit.json` `check_all`), so a root `Cargo.toml` is the default layout this check expects.
- **Code path.** `tools\landing-check.mjs:53-63` — `// the nearest Cargo.toml above the file, from its folder up to (not including) the workspace root` … `while (dir) { if (exists(pre + dir + '/Cargo.toml')) …`. For `src/lib.rs`, `dir` goes `src` → `''` and the loop ends before the root manifest is checked. Then `:65` returns `packages: []` with `why: 'no Rust crate touched'`. Next, `:70` `if (!all && !packages.length) return [];` and `:127` `if (!steps.length) { console.log('# landing check: pass (nothing to check)'); return 0; }`. A root-level `build.rs` takes the same path. `tools\landing-check.test.mjs:35-45` has no case for a root package.
- **Smallest repair.** In `touchedPackages`, when the walk finds no crate manifest for a file inside the workspace, read the workspace's own `Cargo.toml`. If it has a `[package]` name, add that name. If it cannot be read, return `all: true`. Add one test with a root package, and show it failing on the current code before trusting it.
- **Scope.** The hooks do not depend on this file. The fault matters only from the first `kit-unit land` of a Rust unit.

## What the orchestrator must do or avoid when placing

1. **Order.** Follow note §3: place #1-#18 first, check each hash, run the five test commands of note §7 from the project, and place `settings.json` (#19) last. This order matters. If the settings land before `.claude\hooks\builds.json`, unit-gate and floor-gate treat every session as held (`unit-gate.mjs:144-152`, `floor-gate.mjs:91-101`). Every helper start is then refused, and every session's Stop is blocked up to 8 times in a row.
2. **Settings base.** The live `settings.json` still hashes `14892231…`, the note's base. If it changes before placement, rebuild #19 from the new live file.
3. **Sessions already running.** From the message after #19 is placed, any running session that starts a helper without a `get_usage` reading in an earlier message is refused once. It can recover alone: a helper session can call `mcp__ccd_session_mgmt__get_usage` itself (this session did, with no prompt) and start the helper in its next message. Of the current briefs' limit lines, only `P06-ems-gap-scan.md:3` would be refused (it cites no record id). Every other `P*.md` line passes against `basis.jsonl`. To spare running sessions a refused call, place #19 between waves or tell them first. Nothing locks a session out.
4. **Timing for `landing-check.mjs`.** Repair it (Fault 1) before the first Rust landing. Do not run `kit-unit land` with the staged version.
5. **State-file form (`ORCHESTRATOR-STATE.md`).**
   - Keep exactly one line of the form `Session <8 hex>` in the file. The gate reads every `session <8 hex>` it finds anywhere in a top-level `.harness\*.md`, in prose too (`fanout-gate.mjs:133`, `:145`). It puts each of those sessions under that file's cap and adds their tokens to "spent".
   - Write other sessions as `local_…` ids, which never match.
   - The gate takes the first `N M tokens` on the last line that starts with `Cap`. Today that is **150 M**, the setup cap, not the product cap of 120 M. It counts only session 6602ff4f's own transcripts and helpers: 22.36 M at 16:3x by the gate's own count. It will refuse the orchestrator's own helper starts once those transcripts pass 150 M.
6. **Do not create** `.harness\BUILD-STATE.md` or `.harness\build-plan\` until a Rust build starts. If `BUILD-STATE.md` later names the orchestrator, it becomes the newest matching file and fanout-gate takes it as the state file (`fanout-gate.mjs:136`). If it has no `Cap` line, the cap check is skipped for the orchestrator.

## Checks run

- I hashed all staged files and their HE sources (HEAD and working copy) and diffed every port against its source.
- I ran the five test files in a scratch mirror (live `.claude\hooks\*` plus the staged files): fanout-gate 37 ok, 0 failed; unit-gate 32/32; floor-gate 33/33; build-kit 8/8; landing-check 15/15.
- **Mutation.** With `runSteps` changed so a failing step no longer stops the check, the landing-check tests gave 4 failed and 11 passed. The original was restored afterwards.
- **Fan-out gate against real transcripts** (read-only, with `FANOUT_GATE_ROOT` in the scratchpad and logs there):
  - Orchestrator 6602ff4f with a valid limit line: allow, cap 150 M, spent 22.36 M.
  - This session (transcript across the app restart, meter read in an earlier message): a valid line is allowed; no limit line is allowed; a document path as basis is refused with "cites no record".
  - The same input with the clock moved 40 min ahead: refused with "42 min old".
  - A session that never read the meter (004c1e76): refused with "read the meter".
- **Transcript and tool formats.** Conversation lines start `{"parentUuid"`. `api-request` lines are present. The real `get_usage` JSON has `plan.windows[].label` "Weekly · all models", which the gate's `/all models/i` matches. Only the orchestrator's transcripts have called `get_usage` so far.
- **HE log** (`fanout-gate.jsonl`, 1,251 lines): 61 "previous wave" refusals, none with an allowed start of the same session in the 5 s before. So a second start in the same message is not refused by the wave rule (REFUTED as a lock-out).
- **unit-gate**, no `BUILD-STATE.md`: Write, Bash (`git commit`) and an Agent start named `build: Rust md-core` all exit 0. **floor-gate** Stop with no state file, and with `BUILD-STATE.md` but no `build-plan\`: both exit 0 with no block.
- I ran the limit-line rule (the gate's regexes against `basis.jsonl`) on every `docs\plan\briefs\P*.md`.
- **Root-crate demo** for Fault 1, as above.
- I did not run `kit-unit` or `kit-queue` at all. No process I started is still running. Nothing was placed or edited under `.claude\`, in the staged folder or in harness-engineering.

## Remarks (non-breaking)

- The landing check runs clippy and test on touched crates only (`-p`). A change to a library crate's public API that breaks a crate depending on it lands green. Note §8 says so, and ORCHESTRATION §8 allows the full suite only at dependency landings and at the end.
- The limit-line rule only applies when a line is present. Outside a cap, a start with no limit line passes (note §6 says so).
- `LANDING_CHECK_CARGO` in kit-unit's environment replaces `cargo`. It is a test hook that any environment carrying it would inherit.
- One shared `target-landing` folder is fine only because landings run one at a time (kit-unit refuses a second `land`).
- The `unit-gate.mjs` header comment (`:8-10`, `:99`) still describes HE's paths. It is harmless but misleading.

## Open risks (UNVERIFIABLE here) and what settles each

- **`get_usage` returning `"status":"unavailable"`.** It has no `windows`, so every helper start of every session is refused until a reading succeeds (`fanout-gate.mjs:203-205`). Settled by the live check (note §9 item 1) plus watching `fanout-gate.jsonl` for repeated "read the meter" refusals.
- **A session in a permission mode that prompts for `get_usage`.** Under C19 it cannot wait on the user. This session's call ran with no prompt (auto mode). Settled by the live check in a fresh session of the usual mode.
- **OneDrive making `.claude\hooks\builds.json` unreadable for a moment.** With no `builds-last-good.json` yet, every session counts as held. Settled by the first calls after placement creating `.claude\logs\builds-last-good.json` (note §9 item 7).

DONE 2026-12-05 16:33 PST

## Re-read of repair (Fault 1 only, at the orchestrator's request; no new findings round)

Verdict: **CLOSED**.

- **Files and hashes.** The repaired staged files hash `landing-check.mjs` f7371e264d7a6cf529a052b8f9754ea264617f5381aedd3eb760afbb33166967 and `landing-check.test.mjs` 56dfb179c7eb1762d39fa8fc61d64b1e3a11fe7cf159394e7c99f982fc44454f. Both equal `merge-note.md` rows #17 and #18 (note hash 7d32dedf…).
- **What changed.** A `diff` against the copy I reviewed shows only `touchedPackages` changed: `let found = false;` and `found = true;` are added. After the walk, `tools\landing-check.mjs:65-71` reads `if (!found && exists(pre + 'Cargo.toml')) { … try { name = packageName(read(pre + 'Cargo.toml')); } catch { return { all: true, … 'the root Cargo.toml cannot be read' }; } if (name) pkgs.add(name);`.
- **Probe re-run** (`--no-ff` merge touching only `src/lib.rs`, root `[package]` "mydriver"):
  - with the failing stand-in cargo, the output is `crates touched by the merge: mydriver`, `clippy … -> 1`, `# landing check: FAIL`, exit 1;
  - with a passing stand-in cargo, clippy and test run and it passes, exit 0;
  - a merge adding only a root `build.rs`, with the failing cargo, gives FAIL, exit 1.
- **Tests.** `node --test tools\landing-check.test.mjs` on the repaired copy: 17 tests, 17 passed. I did not re-run the builder's "2 fail with the fallback disabled" claim.
- **Scope.** The remark that crates depending on a changed crate are not checked is unchanged and is not part of this verdict.

DONE 2026-12-05 16:37 PST
