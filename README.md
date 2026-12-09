# My Driver: start here

This guide is for the teammate who clones this repo onto their own Windows PC and builds R1 (release 1) with Claude Code. The setup travels with the repo: hooks, skills, agents and the build kit. Nobody on the planning side builds. You do.

## What the product is

My Driver is for ordinary households in Pakistan that employ a private driver. The employer uses Android or iPhone. The driver uses their own Android phone. English comes first, Urdu is available.

Two apps share one Rust core. Data lives on the phones. One small server of our own does relay, time anchor and household archive. The driver taps duty on. The phone then records location, presence at named places, trips, checklists, errands, fuel fills, odometer photos and optional face checks. Every record is signed, hash-chained and witnessed. Mock locations, tampering and fuel or odometer gaps become flags with evidence. Only the employer can confirm a pay deduction. The pay book is a double-entry ledger shared by both phones. The app holds no money in R1. Nothing blocks the driver in the field, and the app decides nothing.

Full text: `docs/product/DEFINITION.md` section 2 (and section 1 for the user's rulings, called UR-n).

## Reading order

1. `docs/product/DEFINITION.md`: the product, the user's rulings (UR), scope and acceptance criteria (the 292 R1 rows), non-goals.
2. `docs/product/PRINCIPLES.md`: principles and the testable red lines RL-01..RL-27.
3. `docs/product/design/*.md`: one design paper per domain (location, integrity, fuel, face checks, workflow, pay ledger, rewards, privacy).
4. `docs/architecture/adr/ADR-001..010`: the architecture decisions (client, data, maps, server, notifications, money, keys, telematics, modules, device integrity).
5. `docs/architecture/ARCHITECTURE.md`: how the parts fit; start with sections 1 to 3.
6. `docs/architecture/MODULE-MAP.md`: the 30 crates, what each owns, the R1 id table.
7. `docs/plan/BUILD-PLAN.md`: waves, widths, landing, price and cap, the download list.
8. `.harness/build-plan/md-*.json`: one row per build unit (47 rows).
9. `docs/product/OPEN-RISKS.md`: what is still unsure. Read the top-severity items before you touch their area.
10. How work runs: `docs/orchestration/ORCHESTRATION.md` (read it in full) and `CLAUDE.md`.

## Prerequisites

- Windows or macOS on Apple silicon (macOS support: branch `mac-port`), with Claude Code (the desktop app Code tab, or the CLI).
- Git for Windows; hooks run through Git Bash. On macOS the system git and shell.
- Node.js on PATH. The hooks and the landing check are `.mjs` scripts.
- git.
- rustup with toolchain 1.100.0, with clippy and rustfmt. Needed when the build starts. The repo's `rust-toolchain.toml` will pin it once `md-skeleton` lands.
- Downloads and installs in `docs/plan/BUILD-PLAN.md` section 8 (items D1 to D6) need your own OK before anyone fetches them.
- iOS needs a Mac. It is out of scope here.
- The build kit programs come with the repo: `.harness/bin/kit-unit.exe` and `kit-queue.exe` for Windows, `.harness/bin/kit-unit` and `kit-queue` for macOS (arm64). Their source and the rebuild recipe are in `tools/kit-src/BUILD.md`.
- `.claude/settings.json` has plugin and connector ids tied to another account. They do nothing on yours. Ignore them.
- The previous owner's Claude auto-memory is not in the repo. The rules that matter are in `CLAUDE.md` and `docs/orchestration/ORCHESTRATION.md`.

## Self-contained setup

- Hook commands use `$CLAUDE_PROJECT_DIR`. The staged files are in `docs/plan/staged/handoff/`. They are placed before hand-off.
- The hooks find the project and your `~/.claude` folder themselves. Any user name, any folder works, also outside OneDrive.
- harness-engineering (HE) and EMS are not needed. They are known only through the copies in `docs/orchestration/source/`, `docs/orchestration/RECORD-INDEX.md` and `.harness/journal/basis.jsonl`.

## How to start

1. Open Claude Code in the repo root.
2. The first session is your orchestrator: kind `orchestrate`, Opus, high effort. A session cannot change its own effort, so set it when you start it.
3. The read-gate hook makes every session read `docs/orchestration/ORCHESTRATION.md` in full before it does anything else.
4. The orchestrator never reads or writes files, with two exceptions: it places staged settings files (rule C3) and writes its own hand-over file.
5. It starts one single-task session per job. Each start names the kind (`build: md-skeleton`), passes the model, and sets the effort.
6. Hand-over: the orchestrator writes `.harness/ORCHESTRATOR-STATE.md` from `docs/harness/HANDOVER-TEMPLATE.md`. After `/clear`, the handover-feed hook feeds it back.
7. Every session other than the orchestrator never addresses you (C19). When blocked it ends with a message starting `BLOCKED:`, addressed to the orchestrator.
8. No review or refute sessions (ORCHESTRATION section 1, decision 10). Correctness comes from tests, clippy `-D warnings` and the landing check.
9. All coding runs on Sonnet at medium or high effort (decision 11).
10. Briefs follow `docs/harness/BRIEF-TEMPLATE.md`. Each starts with a `Deliverable:` line and carries a token limit line.

What the hooks do not enforce is listed in `docs/harness/ENFORCEMENT-MATRIX.md`. The hand-over feed is described in `docs/harness/HANDOVER-FEED.md`.

## First step of the build

Place the files in `docs/plan/staged/build/` in this order (`merge-note.md` section 4):

1. Check the 47 rows exist in `.harness/build-plan/`.
2. `builds.json` (into `.claude/hooks/`). Then run `node .claude/hooks/build-kit.test.mjs`. Its `crates` entry makes the gates refuse writing helpers that name `crates`.
3. `WIDTHS.md` (into `.harness/`). It is read at once.
4. `BUILD-STATE.md` (into `.harness/`) last. It needs the coordinator's session id.
5. Start the coordinator as a fresh session, because hooks bind from the next session.
6. Get your OK for download D1: one `cargo generate-lockfile` and one `cargo fetch`. It must come before `md-skeleton` lands. After that, every cargo command is `--offline --locked`.

The cap is yours to agree before the first wave. `docs/plan/BUILD-PLAN.md` section 6 proposes 350 M tokens, with a checkpoint after the contract units.

## The parallel split

| Step | Units | Notes |
|---|---|---|
| Contracts | 4: `md-skeleton`, then `md-c-records`, then `md-c-ports` in parallel with `md-c-wire` | Serial first; checkpoint and full suite after |
| Wave 3 | 33 in parallel: 25 domain, 8 adapter | Each needs only the contracts (adapters also `md-c-wire`) |
| Wave 4 (core) | 3: `md-core-driver`, `md-core-employer`, `md-core-session` | Need the domain crates they orchestrate |
| Wave 5 (top) | 2: `md-ffi`, `md-server-api` | Then the full suite |
| End | `md-suite` | Full suite on the merged tip |
| Held | 4 Android and operations rows | Wait for your install OK (D3, D4) |

- Widths: at most 20 helpers at once. `WIDTHS.md` proposes 8 builders and 2 server units. Cargo runs through `kit-queue` with 4 slots.
- One writer per module set. Each module file has one owner unit. Shared files follow the rules in BUILD-PLAN section 3.
- Build targets live outside OneDrive, for example `C:\my-driver-work\target-<unit>`.

## Settled and open

Settled: `docs/product/DEFINITION.md`, the ADRs, `ARCHITECTURE.md`, `MODULE-MAP.md`.

Open:
- `docs/product/OPEN-RISKS.md`.
- ORCHESTRATION section 16, the open decisions.
- Ignored fixture tests and the evidence rows (device and field measurements). They are counted and listed, never silent.
- On-device AI (reading receipts and similar documents on the phone): in progress. The learning record `docs/learning/P39-learning-record.md` is done. The solutions paper `docs/architecture/EDGE-AI-SOLUTIONS.md` is being drafted (session P41). The final architecture for it comes later, so treat this area as open until an ADR settles it.
- `md-traffic` is at risk. Build the default path only.

## Repo map

- `.claude/`: hooks, agents (`lean-*`), skills, settings.
- `.harness/`: build kit programs (`bin/`), unit rows (`build-plan/`), state files, briefs, helper results (`units/`), journal.
- `CLAUDE.md`: project rules every session reads.
- `docs/product/`: definition, principles, risks, design papers.
- `docs/architecture/`: ARCHITECTURE, MODULE-MAP, ADRs.
- `docs/plan/`: BUILD-PLAN, timelines, staged files waiting to be placed.
- `docs/orchestration/`: ORCHESTRATION and the source copies (never edit them).
- `docs/harness/`: install record, enforcement matrix, templates, live checks.
- `docs/learning/`, `docs/research/`, `docs/scout/`: background studies.
- `docs/handoff/`: the hand-off record.
- `tools/`: landing check, token count, kit source (`kit-src/`).
- `archive/`: process history.

## Archive rule

Process history moves to `archive/` and keeps its path. If a cited path is not found in place, look at `archive/<same path>`.
