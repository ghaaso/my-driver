# Brief P58-run-2: simulation engine and fault proxy

Start line for the orchestrator: kind `build`, model **Sonnet**, effort **high**. Title: `build: P58-run-2 simulation engine and fault proxy`.

Deliverable: .harness/units/P58-run-2.md (HANDBACK), plus the committed change on branch u/md-p58-sim

token limit 15 M (expected about 8 M, basis t7-0602)

Read first: `docs/orchestration/ORCHESTRATION.md` in full, then `.harness/briefs/P58-run-common.md` (the user's words, settled decisions, rules, guards, closing message; they hold for this run), then the PLAN sections below. The user's words outrank this brief. You never address the user; if blocked, end with `BLOCKED:` to the orchestrator.

## Goal
Build the simulation of PLAN §4.1-4.4 and md-faultproxy (PLAN D11, §5) inside `crates/md-owner-host`, so that P58-run-6 can run PLAN §4.5. Done returns: the engine landed on `build`, its own tests passing, one short seeded run shown.

## Scope (owns)
- `crates/md-owner-host/src/modelsim.rs` (+ submodules under `src/modelsim/` if needed), `src/bin/md-modelsim.rs`, `src/bin/md-faultproxy.rs`, `tests/it/int_modelsim.rs` (+ its one `mod` line in `tests/it/main.rs`), `seeds/regressions.txt`, md-owner-host `Cargo.toml` only for `[[bin]]` entries or a workspace path dependency if the in-process server with a fake clock needs it (no new external crate; if the lock must change for a path dependency, run one `cargo build --offline` without `--locked`, then `--offline --locked` everywhere and say so).
- Nothing else. A needed change elsewhere (server or client code) is not made: list it with file:line and stop that part.

## How
- Unit flow as P55 units (`.harness/briefs/P55-common.md` §Rules is the pattern): write a row `.harness/build-plan/md-p58-sim.json` in the same form as `md-x-int-w4-tests.json` (owns = the list above; tests = int_modelsim ids; basis t7-0602; limit_M 15), then `kit-unit start md-p58-sim`, work only in `C:/my-driver-work/units/md-p58-sim`, target `C:/my-driver-work/target-md-p58-sim`, cargo through kit-queue, `-p md-owner-host` only, clippy `-D warnings`, `kit-unit land md-p58-sim crates/md-owner-host/tests/it/int_modelsim.rs`.
- Reuse: md-loadsim's devices, transport wrapper and checks (`loadsim.rs`, `checks.rs`), the shared-clock server set-up at `tests/it/int_host.rs:591`, md-core `FakeClock`, md-client `next_idempotency_key`. SplitMix64 in-house for the seed.
- Every property SP1-SP10 of PLAN §4.4 is a named check; every operation of §4.2 an enum variant with its precondition; every fault of §4.3 a transport or harness action with its rate in the report. An operation whose server route or writer does not exist is reported NOT-IMPLEMENTED by the engine, not faked.
- Report JSON: seed, commit, sizes, per-property PASS/FAIL/OBSERVED with evidence, per-DEFINITION-id status, latency p50/p95/max, fault counts, shrunk sequence on failure.
- md-faultproxy: listen 18090 → forward 127.0.0.1:18080; control on 18091 with modes pass / lost-response (forward request, drop reply, close) / delay <ms> / reset / blackhole, with an optional probability.

## Checks
1. `cargo test -p md-owner-host --offline --locked -- int_modelsim` with MD_PG_URL in the distro pattern: seeds 1..20, 100 operations; shown failing once by a deliberately broken property (restored).
2. One wall run: `md-modelsim --server http://127.0.0.1:18080 --seed 1 --households 5 --minutes 2` exit 0.
3. md-faultproxy: one request through it in lost-response mode, the client's retry with the same key leaves one record on the server.
Loop limit: same check failing after three fix attempts → `BLOCKED:` with the output tail.

## Skills
Load `.claude/skills/rust-async-concurrency/SKILL.md` (threads in md-modelsim and md-faultproxy). Load no other.

## Done criteria
HANDBACK at the Deliverable: files, commands with exit codes, check 1 shown failing once, landing commit, what is NOT-IMPLEMENTED, run time of 20 seeds (for run-6 sizing). `DONE <clock time>` last.
