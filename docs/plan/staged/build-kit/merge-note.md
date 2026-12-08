# Merge note: batch B, the parallel build kit (staged, not placed)

Written 2026-12-05 by the `build-kit-port` session (kind build-invariant, Sonnet, high), on the user's "Yes, all three" of the same day. Deliverable: this file. Nothing was written under `.claude\`, nothing committed (C2), nothing in harness-engineering changed, `kit-unit` and `kit-queue` were run only with no arguments or `--help`/`--version` (neither accepts those: `kit-queue` prints its usage, `kit-unit` says "unknown option"). Basis: `archive\docs\harness\PARALLEL-AUDIT.md` §5 batch B. Not built, not run live: everything below is checked by tests in a scratch mirror of the project's `.claude\hooks\` (the project's own hooks plus these files); the live checks (§9) are for a fresh session after placement.

## 1. Port or new code

| Part | Status | Source |
|---|---|---|
| `fanout-gate.mjs` + test | **PORT** (PROVEN: 1,251 live log lines in HE) | HE `.claude\hooks\fanout-gate.mjs` **committed version** (`git show HEAD:`, HE commit `131a78c6`). The uncommitted working copy (loosened 2026-12-02: a reading counts for every later wave while under 26.25 min) was **not** taken, as decided. Case M3 therefore still refuses "a second wave with no new reading". |
| `unit-gate.mjs` + test | **PORT** (PROVEN: 772 live log lines) | HE working copy; the file is **untracked in HE** (never committed), so no committed version exists. Source SHA-256 `a81bd44f7a6c0d4cb3e3902430f27b04b52d3e4643b522493c7f7ba621ecfd39`. |
| `floor-gate.mjs` + test | **PORT**, `floor-gate.mjs` byte-identical | HE working copy, also untracked in HE |
| `hook-under-test.mjs` | **PORT**, byte-identical (HE tracked) | needed by every test file here, and by the five already-installed tests (`count-gate`, `creep-gate`, `tier-hook`, `window-ceiling` tests import it; audit finding N1: they cannot run without it). Inert unless `KIT_HOOK_BIN_DIR` is set. |
| `lean-build.md`, `lean-run.md` | **PORT**, byte-identical (HE tracked, commit `51bacdfe`) | |
| `kit-unit.exe`, `kit-queue.exe` | **COPY** of HE's already-built programs, not built | the HE repository, `harness-kit\rust\target\release\` (the HE repository is not in this repo; built 2026-11-30 19:15; `kit-unit` = `kit-unit 2,162,176 B`, `kit-queue` 408,064 B) |
| `.claude\hooks\builds.json`, `.harness\kit.json`, `.harness\journal\basis.jsonl` | **NEW data** for this project (C5 allows data files) | formats from HE's `builds.json`, `kit.example.json`, BJ |
| `tools\landing-check.mjs` + test | **NEW CODE, not a port.** It is written for this project; HE's `lander.mjs` was read as a model only. New code under C12 on the user's "Yes, all three" (the brief's item 3). | |
| `build-kit.test.mjs` | **NEW code** (test of the data files with the real gates) | |
| `builds.he-fixture.json` | HE's `builds.json`, byte-identical, kept **only** so HE's two test files run unchanged in substance (they test HE's own build entries) | |

## 2. Staged files, placement and SHA-256

Root `docs\plan\staged\build-kit\` (relative to the project root); placed at the same relative path under the project root.

| # | Staged file | Placed at | Bytes | SHA-256 |
|---|---|---|---|---|
| 1 | `.claude\hooks\hook-under-test.mjs` | `.claude\hooks\` | 2188 | `8C27A9A2350B1E5324EFE72B62EAC0BE5ED2D646C9E155E12D5C987E05BDB20D` |
| 2 | `.claude\hooks\builds.json` | `.claude\hooks\` | 1408 | `834F85C891F5A7C74F0FE0867100C5406834E32933219778B48915C70D1116E0` |
| 3 | `.claude\hooks\builds.he-fixture.json` | `.claude\hooks\` | 2559 | `538461784F9343C76FE5EEAAD42C023F816D0782E9E9946762564368C08DED20` |
| 4 | `.claude\hooks\fanout-gate.mjs` | `.claude\hooks\` | 20688 | `C0C4255A9E77D80AC2EFE1AC6102E101D925A08E47387347959CB8B6C6E67406` |
| 5 | `.claude\hooks\fanout-gate.test.mjs` | `.claude\hooks\` | 22567 | `12D70CA2771E363B7CC5E8ED6B0066DC8B64CFB3584EABDF5CE4C011BAE688E6` |
| 6 | `.claude\hooks\unit-gate.mjs` | `.claude\hooks\` | 46900 | `EC49016B8B16A6AAD1D4CF8D53768F29735E223AA64908C4927FF3694547DCBA` |
| 7 | `.claude\hooks\unit-gate.test.mjs` | `.claude\hooks\` | 39855 | `94160B0BE220386A184B91B58D717B2C5A943C171DF9D693085D4CDA2A5126FF` |
| 8 | `.claude\hooks\floor-gate.mjs` | `.claude\hooks\` | 21598 | `A596CAAA5AF948A9B16A28E8920F63A762FF80F52FA2904B56EF580EC79B32A2` |
| 9 | `.claude\hooks\floor-gate.test.mjs` | `.claude\hooks\` | 22261 | `6CB738E7005C002879322E96ED6FAEF9AE2773DFC5BFE3033266349686305CF2` |
| 10 | `.claude\hooks\build-kit.test.mjs` | `.claude\hooks\` | 10025 | `0DAAC4D6BCD505CF464876FA089D2409932CECD916818A06D0F88A4D14D0ACE2` |
| 11 | `.claude\agents\lean-build.md` | `.claude\agents\` | 418 | `1C4E235F8FAA864C9BD362DE86ADCFA645E2E978F583456CEFEA0CE960A86F9E` |
| 12 | `.claude\agents\lean-run.md` | `.claude\agents\` | 435 | `4CCE2DA4168A5B6959DDFBA31B3347F68EA59C240A065F29843AF1996FB74024` |
| 13 | `.harness\kit.json` | `.harness\kit.json` | 1108 | `AE3C30AE98F42D48453006DB8A9B1E60DD1825D6F24796A7CBF52605F507A675` |
| 14 | `.harness\journal\basis.jsonl` | `.harness\journal\` | 6507 | `247C41AF83F002A80FF76C31397CBC56B2D7A99E39D29C190C319555BE286568` |
| 15 | `.harness\bin\kit-unit.exe` | `.harness\bin\` | 2162176 | `03026163C0ABF5635037AEE021BB1743438085B1555EE8391BDB50158809A83C` |
| 16 | `.harness\bin\kit-queue.exe` | `.harness\bin\` | 408064 | `6389F0BBC94957CFC986B8987162DE4F21A334728639C11AD4EC298910FD9F78` |
| 17 | `tools\landing-check.mjs` | `tools\` | 9096 | `F7371E264D7A6CF529A052B8F9754EA264617F5381AEDD3EB760AFBB33166967` |
| 18 | `tools\landing-check.test.mjs` | `tools\` | 15136 | `56DFB179C7EB1762D39FA8FC61D64B1E3A11FE7CF159394E7C99F982FC44454F` |
| 19 | `settings.proposed.json` | `.claude\settings.json`, byte for byte (C3) | 5650 | `E9F4D42668E72BE79FDFAC9A6A9109735C11ADB462D21E46E37EA4C895ACBD12` |

Source hashes (for the install record), SHA-256 lower case: HE `kit-unit.exe` `03026163c0abf5635037aee021bb1743438085b1555ee8391bdb50158809a83c` and `kit-queue.exe` `6389f0bbc94957cfc986b8987162de4f21a334728639c11ad4ec298910fd9f78` equal the staged copies #15 and #16 (checked on source and copy). `fanout-gate.mjs` (HEAD) `0b1841aaad486fceded5e2c2cfb1e91221420ba5f3616f68de017acb2abe9ec5`; `fanout-gate.test.mjs` (HEAD) `3010048784226006dffd5d53626df012e18abc4ea58581323104b24529046420`; `unit-gate.mjs` `a81bd44f7a6c0d4cb3e3902430f27b04b52d3e4643b522493c7f7ba621ecfd39`; `unit-gate.test.mjs` `ab23a40fa694c648da3fc1ad2c3e52b7998120d1fe40e6cf1a27fb55e142b352`; `floor-gate.mjs` `a596caaa5af948a9b16a28e8920f63a762ff80f52fa2904b56ef580ec79b32a2` (= staged #8); `floor-gate.test.mjs` `58bd7f8d06c2d92697f3a9e9412e5a8b0fee3bc3679c560946d4e42bb2a70334`. #1, #3, #11, #12 are byte-identical to their HE files.

**Settings base**: live `.claude\settings.json` SHA-256 `14892231D746A5AC9948578726AB0AC8169EC636B8C3F98ED73CBFC232C3CC89` (read just before staging). If it has changed since, rebuild #19 from the live file with only the lines in §4 added.

## 3. Placement order (C3, ORCHESTRATION §10)

1. Create folders `.harness\bin\` and `.harness\journal\` if missing. Place #1 to #12 (hooks and agents), #13 to #16 (`.harness\`), #17 and #18 (`tools\`). Check each SHA-256.
2. Run the staged tests once from the project (§7 gives the commands). `floor-gate.test.mjs` needs the project's own `count-gate.mjs` beside it (it is there).
3. Place #19 (`settings.json`) **last**, byte for byte; check its hash; tell the user. Hooks bind from the message after the change; start a new session for the live check (§9).
4. Do **not** create `.harness\BUILD-STATE.md` or `.harness\build-plan\` yet: the unit and floor gates stay dormant until both exist (§6).
5. Let the user decide when `build` is created: `kit-unit` makes the local branch `build` from HEAD on the first `start`; merge commits go only there; nothing is pushed; the user lands `build` on `main` (D3).

## 4. The exact settings lines added (nothing removed or changed)

(Hand-off note, P40: the commands below were staged with the planning PC's absolute path; the live settings and `docs\plan\staged\handoff\settings.proposed.json` now use `$CLAUDE_PROJECT_DIR`, shown here in that form.)

`hooks.PreToolUse`, appended after the existing five entries (the existing `read-gate` first entry is untouched):
```json
      {
        "matcher": "Agent|Task",
        "hooks": [
          { "type": "command", "command": "node \"$CLAUDE_PROJECT_DIR/.claude/hooks/fanout-gate.mjs\"" }
        ]
      },
      {
        "matcher": "Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell",
        "hooks": [
          { "type": "command", "command": "node \"$CLAUDE_PROJECT_DIR/.claude/hooks/unit-gate.mjs\"" }
        ]
      }
```
`hooks.PostToolUse`, appended after the existing `Write|Edit` entry:
```json
      {
        "matcher": "Agent|Task",
        "hooks": [
          { "type": "command", "command": "node \"$CLAUDE_PROJECT_DIR/.claude/hooks/unit-gate.mjs\"" }
        ]
      }
```
New key `hooks.Stop`:
```json
    "Stop": [
      {
        "hooks": [
          { "type": "command", "command": "node \"$CLAUDE_PROJECT_DIR/.claude/hooks/floor-gate.mjs\"", "timeout": 30 }
        ]
      }
    ]
```
Matchers and the 30 s timeout are HE's. Checked by script: the file parses; with these entries removed it equals the live file; `diff` against the live file shows only added lines. No agent file needs a settings line.

## 5. Every changed line of ported code (before → after)

Line numbers are those of the staged file. Each ported hook also has the added comment lines named "added".

**`fanout-gate.mjs`** (from HE HEAD): lines 1-3 added (comments: "My Driver port ... path constants only"; the HE comments below them still say research-tree/build and library/journal).
- L94 before `... : [resolve(ROOT, p), resolve(ROOT, 'research-tree', 'build', p)];` after `... : [resolve(ROOT, p), resolve(ROOT, '.harness', p)];` (bare brief names)
- L124 before `walk(resolve(ROOT, 'library', 'journal'));` after `walk(resolve(ROOT, '.harness', 'journal'));` (record book)
- L131 before `const dir = resolve(ROOT, 'research-tree', 'build');` after `const dir = resolve(ROOT, '.harness');` (state files)
- L299 refusal text: `is not in library/journal;` → `is not in .harness/journal;`

**`fanout-gate.test.mjs`**: line 1 added (comment). L23, 24, 25, 31: fake-root folders `library/journal` → `.harness/journal`, `research-tree/build/briefs` → `.harness/briefs`, `research-tree/build/TOPX-STATE.md` → `.harness/TOPX-STATE.md`. L77 expected text `'not in library/journal'` → `'not in .harness/journal'`. L80, 81, 85, 90, 91, 94, 95: brief and note paths `research-tree/build/...` → `.harness/...` (prompts and file writes). 13 lines, paths only.

**`unit-gate.mjs`** (from the HE working copy): lines 1-3 added (comments).
- L99 before `const DEFAULT_COPIES = 'C:/rust-work/units'; ...` after `const DEFAULT_COPIES = 'C:/my-driver-work/units'; ...` (used only when kit.json names no `copies_dir`; ours does)
- L114-115 `SKILL` table: R `/rust-best-practices/i` → `/rust-ownership/i`; M `/rust-guidelines|pragmatic rust/i` → `/rust-error-handling/i`; P `/tauri-knowledge-patch/i` → `/rust-async-concurrency/i`; C `/tauri-commands(?!-)/i` → `/rust-type-design/i`; S `/tauri-security-capabilities-authoring/i` → `/rust-security-audit/i`; W `/tauri-bundling-windows-signing/i` → `/rust-unsafe-ffi/i`; N `/wasm-note/i` left. (Only the six project skill names; a unit row's `skills` letters R M P C S W stand for them, in the order of the table in CLAUDE.md.)
- **Deliberately not changed:** the Rust-move constants (`research-tree/build/rust-plan`, `RUST-TOP-STATE.md`, `rust-handback`, `docs/program/monitor/round9/rust`) and the `research-tree/build/briefs` and `worker-skills` defaults. They name folders that do not exist here, so that mode never starts. This project's build is the entry of `builds.json`.

**`unit-gate.test.mjs`**: line 1 added. L39 `resolve(here, 'builds.json')` → `resolve(here, 'builds.he-fixture.json')`; L87, 159, 160, 165, 288: skill names in prompts (`rust-best-practices`, `rust-guidelines`, `tauri-knowledge-patch`, the vendor paths) → `rust-ownership`, `rust-error-handling`, `rust-async-concurrency`, `.claude/skills/...`. 6 lines.

**`floor-gate.mjs`**: no change (byte-identical to HE's working copy).
**`floor-gate.test.mjs`**: line 1 added. L35 `copyFileSync(join(here, 'builds.json'), ...)` → `join(here, 'builds.he-fixture.json')`; L44 `writeFileSync(join(b, 'WIDTHS.md'), widths);` → `mkdirSync(join(repo, '.harness'), { recursive: true }); writeFileSync(join(repo, '.harness', 'WIDTHS.md'), widths);` (this project's `count-gate.mjs` reads `.harness\WIDTHS.md`; HE's read `research-tree/build/`).

**Logic changes: none.** Every component works here with the above (the audit's §2.1 claim for fanout-gate held).

## 6. What each gate refuses from the moment it is wired

**fan-out gate (every `Agent`/`Task` start, in every session and helper, from the message after placement).** Refuses a start when any of these holds:
1. Its caller's own transcript has no `get_usage` result (`mcp__ccd_session_mgmt__get_usage`) read in an **earlier** message (one request must have gone out since), or the reading is older than 26.25 min, or an earlier wave of starts came after the last reading (a second wave needs a fresh reading). This applies even when the start states no limit.
2. The prompt (or the first `briefs\` file it names) has a line with "limit N M": it must also give "expected E M" with N above E, and cite at least one **record id** (`[a-z][a-z0-9]*-NNNN`, e.g. `r57-0173`) that is in `.harness\journal\*.jsonl` with status measured or observed. A document path as basis (`archive\docs\harness\PARALLEL-AUDIT.md`) cites no record and is **refused**. The 18 records of BJ are in `basis.jsonl`; the form is the template's `token limit <N> M (expected about <E> M, basis <record id>)`. A start with no limit line passes this rule.
3. The caller's state file (a top-level `.harness\*.md` naming `Session <its 8 characters>`; if several, the newest) has a `Cap` line and the sum "spent by every session that file names + the unused rest of running helpers' limits + this limit" passes it; under a cap a start with no limit line is refused.
- **State-file form the gate expects**: a line beginning `Cap` (leading spaces, `>`, `*`, `-` allowed) holding `<n> M tokens`; the **last** such line wins and the **first** `N M tokens` on it. Spent tokens are counted over every `Session <8 hex>` named anywhere in the file, those sessions' own transcripts and helpers (not child sessions started with `start_session`). Optional lines `Meter line <n> %` and `Fable meter line <n> %` refuse every start once the reading reaches them.
- The orchestrator's current `.harness\ORCHESTRATOR-STATE.md` reads as cap **150 M** (its `Cap:` line starts with "setup job 150 M tokens; product phase 120 M"), counting only the orchestrator's own transcripts and helpers. The job cap in practice stays with the S1 counter (C20). Edit the line only if the user wants the gate to carry a different number.
- It never matches `start_session` (it never sees the orchestrator's session starts); an error inside it is logged and the start passes.
- **Already-running sessions that would be refused**: yes, any session that starts a helper without having read the meter first in an earlier message, and any whose limit line cites a document instead of a record id. The wave-1 learners (`p21`-`p36`) each start one `lean-read` helper in their step 3 and `p01-ledger`, `p06-gap-scan`, `p08` start helpers; their briefs follow the old template form. For them the refusal is a retry with a meter reading and a record id in the limit line; it costs a few calls, not a lock-out. HE logged 382 refusals in 1,251 starts. **Recommendation: place #19 only once those sessions are past their helper starts or have been told**; the orchestrator decides. If a limit line must cite something, `r57-0173` (Opus builder unit) or `r58-0104` (Sonnet small-script builder) fit builds; `hc1-0110` fits reading helpers.

**unit-gate (PreToolUse on `Agent|Task|SendMessage|Write|Edit|MultiEdit|NotebookEdit|Bash|PowerShell`; PostToolUse `Agent|Task`).** From placement it refuses **nothing**: it acts only on a session named on a `Session <8 characters>` line of `.harness\BUILD-STATE.md` while the folder `.harness\build-plan\` exists. Neither exists, and no session is named, so every call passes (tested: `build-kit.test.mjs` cases 2-3). Once the orchestrator makes them, for the named sessions and their helpers:
- U1, a start `<kind>: Rust <unit>` (or any description naming a word that begins `md-`): refused with no row `.harness\build-plan\<unit>.json`; kind or model differing from the row; a need that has not landed (`.harness\landings.jsonl`, exit 0 or 6) or has no hand-back in `.harness\build-handback\`; a second helper for the unit; for a phase "B" row a prompt with no `Deliverable:` line naming `C:/my-driver-work/units/<unit>`, with skill files (`rust-ownership` ... `rust-unsafe-ffi`) other than the row's `skills` letters, or with no line giving "limit" and the row's `limit_M`.
- U2: a start that is not a unit, of a writing kind, whose prompt names `C:/my-driver-work/units` (the `code` list: `{copies}` only). The Rust workspace folder in the main checkout is **not** listed yet: add it to `builds.json` `code` when ARCHITECTURE.md fixes it (a data edit; until then nothing stops a non-unit helper naming it).
- U3: a phase B unit's helper may write only in `C:/my-driver-work/units/<unit>/`, `C:/my-driver-work/target-<unit>/`, its `_ready` marker and `.harness\build-handback\<unit>.md`.
- U4: a `git commit/merge/reset/rebase/cherry-pick/revert/pull/am` in a checkout on branch `build`, and any command that moves `build` by name.
- U6: a finished helper is not revived (`SendMessage` or `resume`).
- If `builds.json` is missing, unreadable or lacks a field, **every session counts as held** and every `Agent` start is refused naming the fault (HE's repair). The shipped file is checked by `build-kit.test.mjs` case 1; do not edit it by hand without running that test.

**floor-gate (Stop).** Also dormant until `BUILD-STATE.md` and `build-plan\` exist. Then the **last** `Session` line's session cannot end its turn while a unit row is ready (needs landed or handed back, no helper started, no `Hold <unit or all>: <reason with a number>` line) and a slot is free (count-gate's limit of 20 and `.harness\WIDTHS.md` lane widths); at most 8 blocks in a row, then it lets the stop through. A wrong row keeps that session working: a Hold line frees it.
- **Which session to name**: the build coordinator. If it is the orchestrator, it is bound by both gates (its unit starts must have rows, its stops can be blocked). The state-file choice interacts with fanout-gate: both files would name the same session and fanout-gate takes the newest file's `Cap` line; copy the `Cap` line into `BUILD-STATE.md` or use a separate coordinator session.

**Row format** (data the orchestrator writes per unit, `.harness\build-plan\md-<name>.json`, from HE's rows): `{ "unit": "md-core", "phase": "B", "kind": "build", "model": "sonnet", "needs": [], "expected_M": 1, "limit_M": 1.3, "skills": ["M"], "lane": "core" }`; `phase` "A" rows are not copy-checked; `"on_finding": true` rows are never demanded by the floor.

**lean-build / lean-run**: refuse nothing. Their frontmatter pins Sonnet; the tier hook still needs `build:` / `run:` and an explicit `model` (routes allow Sonnet for both).

## 7. Tests

Run in a scratch mirror (the project's `.claude\hooks\` files plus these), 2026-12-05:

| File | Result |
|---|---|
| `fanout-gate.test.mjs` | **37 ok, 0 failed** (kit-mode block of 12 skipped: Rust program only) |
| `unit-gate.test.mjs` | **32 passed, 0 failed** |
| `floor-gate.test.mjs` | **33 passed, 0 failed** |
| `tools\landing-check.test.mjs` | **17 passed, 0 failed** (15 first; 2 added in the repair round: a root crate) |
| `build-kit.test.mjs` | **8 passed, 0 failed** |

Not run: the five already-installed hooks' tests (unchanged), HE's Rust (`KIT_HOOK_BIN_DIR`) mode.
**New refusing tests shown failing once (§8):** `landing-check.test.mjs` against a copy where a failing step no longer stops or fails the check: 4 failed (runSteps case; failing clippy; failing cargo test; unstartable cargo). `build-kit.test.mjs` against three broken copies: U3 write check bypassed → "unit-gate U3" failed; fan-out gate reading `library/journal` → the basis.jsonl case failed; floor-gate `MAX_BLOCKS = 0` → the floor case failed. (The ported HE tests are HE's existing ones; they were run once, passing, against the staged copies.)
Commands after placement (from the project root; each under 240 s):
```powershell
node .claude\hooks\fanout-gate.test.mjs
node --test .claude\hooks\unit-gate.test.mjs
node --test .claude\hooks\floor-gate.test.mjs
node --test .claude\hooks\build-kit.test.mjs
node --test tools\landing-check.test.mjs
```

## 8. The landing check (NEW CODE, not a port) and the kit configuration

`tools\landing-check.mjs` is **new code written for this project**. It is `check_all` of `.harness\kit.json`, which `kit-unit land` runs in the landing copy (`C:/my-driver-work/units/_landing`) after `git merge --no-ff`, through its queue (4 slots). It runs, for the crates the merge touched (`git diff --name-only HEAD^1 HEAD`; a changed root `Cargo.toml`/`Cargo.lock`/`rust-toolchain`/`.cargo`/clippy config, or an unreadable diff, means the whole workspace; `--all` forces it): `cargo clippy ... --all-targets --offline --locked -- -D warnings`, then `cargo test ... --offline --locked`; `CARGO_TARGET_DIR` = `LANDING_TARGET` (default `C:/my-driver-work/target-landing`, refused if inside OneDrive or the copy), `CARGO_NET_OFFLINE=true`, 4 jobs. A failing step fails the check (kit-unit then undoes the merge) and stops the next. No `Cargo.toml` in the workspace folder fails the check. A merge touching no crate passes with "nothing to check". This project has no Rust code, so it **never ran against cargo**; the tests use a fake `cargo` and show it failing on a failing command and passing on a passing one. Open: `--workspace` defaults to the copy's top; if ARCHITECTURE.md puts the workspace in a subfolder, add `"--workspace", "<folder>"` to `check_all` and `check_one` in `.harness\kit.json` (data edit). Clippy and test run on the touched crates only (§8: no full suite at every landing); the full suite runs through `--all` before work starts on a landed dependency and at the end. A builder's own heavy commands go through `kit-queue` (`.harness\bin\kit-queue.exe --dir .harness\lane-cargo --timeout-s 900 -- cargo ...`, at most 4 slots, ORCHESTRATION §4); that is a written rule, nothing wires it.

`.harness\kit.json`: `copies_dir` `C:/my-driver-work/units` (outside OneDrive; `target-<unit>` folders go beside it in `C:/my-driver-work\`); `landing_branch` `build`; `unit_prefix` `u/`; `queue_slots` 4 (this PC has 24 processors; §4 caps at 4); `check_*_timeout_s` 1800; `test_files` `**/tests/*.rs` and `check_one` run the same check (Rust has no per-file run). Path of `tools\landing-check.mjs` (staged as an absolute path of the planning PC; since the hand-off preparation (P40) it is `tools/landing-check.mjs`, relative to the project root, in `check_one` and `check_all`). Known costs from HE's Rust move: one target folder reached 16 GB; no `kit-unit` verb removes landed copies (lc1-0501); at most 2 gated cargo builders ran at once against 7 planned; coordination cost about as much as the building.

## 9. Live checks a fresh session runs after placement (kind run (judged), Sonnet)

New session, started after #19 is placed. Each hook-binding check shows a refusal live first.
1. **fanout-gate, no meter**: start any helper (`read: x`, `lean-read`, explicit model) with no earlier `get_usage`: refused "read the meter". Read the meter in one message, start in the next: passes.
2. **fanout-gate, basis**: a start with `token limit 3 M (expected about 1 M, basis archive\docs\harness\PARALLEL-AUDIT.md)`: refused "cites no record"; with `basis r58-0104`: passes; with `basis r57-9999`: refused "not in .harness/journal". In the same message as the reading: refused.
3. **unit-gate, dormant**: with no `BUILD-STATE.md`, an unrelated helper start and a Write pass (the gate must refuse nothing from this session).
4. **Throwaway build** (the audit's live check; needs the Rust workspace or a scratch repo, so it is for the first Rust build wave, not now): make `.harness\build-plan\md-t1.json`, `md-t2.json`, `BUILD-STATE.md` naming the checking session; `kit-unit start md-t1` and `md-t2` on different files; both land in order with `kit-unit land`; a unit whose landing check fails is undone and the `build` tip is unchanged (exit 1); two units on the same lines: the second exits 2; a second `land` while one runs is refused (64). A builder's write outside its copy is refused (U3); a `git commit` on `build` is refused (U4); a stop with a ready unit and a free slot is blocked once (floor-gate).
5. **landing-check on real cargo**: first Rust units only. Plant a clippy lint and show the check failing on it before trusting it (§8).
6. **lean-build / lean-run**: start one `build:` helper as `lean-build` with an explicit model `sonnet`: the tier hook passes it; first-call size noted.
7. Confirm `node --test` runs of §7 are green in place, and that `.claude\logs\fanout-gate.jsonl`, `unit-gate.jsonl` and `builds-last-good.json` appear after the first calls.

## 10. Proposed rows (text only; the files were not edited)

`docs\harness\ENFORCEMENT-MATRIX.md`:
| Id | Rule | Type | Enforcement | What it cannot see / gap |
|---|---|---|---|---|
| §5.1 (token limit line) | every helper brief carries `token limit N M (expected about E M, basis <record id>)`, N above E | H | `fanout-gate.mjs` (PreToolUse `Agent|Task`): refuses a line with no expected figure, no record id, an id not in `.harness\journal`, or no measured/observed id | a start with no limit line passes unless a `Cap` is in the state file; whether the record fits similar work; sessions started with `start_session` (not matched) |
| §5.2 (cap, meter) | cap with spent + unused limits + new limit; meter read in an earlier message, ≤ 26 min | H | `fanout-gate.mjs` cap and meter rules | counts only the sessions named `Session <8 hex>` in the state file and their helpers; the S1 counter still serves the job cap (C20) |
| §9.1 (parallel writers) | one helper per unit, right kind and model, needs landed, writes inside the unit's copy | H (dormant until the build state file and rows folder exist) | `unit-gate.mjs` U1-U3, U6 | writes through the shell; the Rust workspace folder in the main checkout until `code` lists it |
| §9.1 (landing) | the landing branch moves only through `kit-unit land`, which undoes a failing landing | H + program | `unit-gate.mjs` U4; `kit-unit.exe` with `tools\landing-check.mjs` | a script that hides its git call; `kit-unit` is a PROVEN program but the landing check is new code never run on cargo |
| §4.4 (queue ≤ 4 slots) | heavy commands through a queue | U → partly P | `kit-queue.exe` and `kit.json` `queue_slots` 4 for the landing check; builders' own cargo runs stay a written rule | nothing wires a builder's commands through the queue |
| §4.1 (keep slots full) | start together all work that can run together | H (dormant) | `floor-gate.mjs` Stop | a wrong row keeps a session working |
| §3 (lean helpers) | use the lean type of the kind | C → A | `lean-build.md`, `lean-run.md` installed (C14 interim rule applies to the other six) | nothing forces their use |

`docs\harness\INSTALL-RECORD.md` (new section "Batch B, the build kit"): one row per file of §2 with "source = copy" hashes where byte-identical (#1, #3, #8, #11, #12, #15, #16), "port, edited, listed in the merge note §5" for #4-#7 and #9, "new" for #2, #10, #13, #14, #17, #18, and the staged hash; source sha for `kit-unit.exe` and `kit-queue.exe` and their path; "unit-gate and floor-gate: HE working copy, untracked in HE; fanout-gate: HE HEAD `131a78c6`, not the working copy"; inventory/audit rows: `PARALLEL-AUDIT.md` §1a (fanout-gate, unit-gate, floor-gate), §1b (kit-unit, kit-queue), §1c (lean-build, lean-run); the audit's §2.3 correction for ORCHESTRATION §9 L200 stands (not edited here). Not copied, for the record: `kit-check`, `kit-tokens`, `kit-setup`, `kit-start`, `plan-gate`, the Rust hook ports, every other hook.

## 11. Open points for the orchestrator

- Whether to place #19 before wave-1 sessions have started their helpers (§6, fan-out gate).
- HE's `unit-gate.mjs` and `floor-gate.mjs` are untracked in HE, so the port is of uncommitted files that ran live (772 and 435 log lines).
- `ORCHESTRATION.md` §9 L200 still says `kit-unit` is "on trial, run only in its tests" (audit §2.3); not edited here.
- No build was run, as ordered: the `.exe` copies are hash-identical to HE's built files and `kit-queue` ran only for its usage text.
- Rust workspace folder and `--workspace` default depend on ARCHITECTURE.md.
- Reminders: C2 (commits) — `kit-unit` merges onto a local `build` branch only after the user starts a build; the user lands `build` on `main`.
Repair round (review fault: a root crate's own files ran nothing): `touchedPackages` in `tools\landing-check.mjs` now falls back to the root manifest's `[package]` name when no nearer crate manifest is found (a workspace-only root owns no file; an unreadable root means the whole workspace). Two tests added in `landing-check.test.mjs` (unit and whole-program), shown failing without the fallback and passing with it. #17 and #18 re-hashed above.
DONE 2026-12-05 16:36 PST
