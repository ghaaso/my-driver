# P45b-coordinator: wave 1 result

Session 4b5ede7a. All three wave-1 units landed on `build`. Windows build route (W1) held; no WSL fallback needed.

Setup commit 43cfbde on `build` (2026-12-09): `.gitattributes`, `.harness\kit.json` (`copies_dir` C:/my-driver-work/units), `md-x-android-lib.json`, the 14 `md-x-int-*` rows, `docs\plan\INTEGRATION-PLAN.md`. Meter before the starts: 5-hour 15 %, weekly all models 85 %, weekly Fable 19 %. Copies checked `w/lf`. The first `kit-unit land` was refused (exit 64: `build` checked out in the main checkout); the orchestrator moved the main checkout to branch `work`, then the landings ran.

| Unit | Agent id | Limit | Tokens at end (notification) | Check | Landing |
|---|---|---|---|---|---|
| md-x-int-wingate | a01b645005ef6583b | 3 M | 62.8 K | clippy exit 0, test exit 0 (91 `test result: ok`, no FAILED) | exit 0, merge fb33fc5, tip 8fc684e, ran 139.9 s |
| md-x-int-skel | a99e8bd5a3388cc71 | 4 M | 153.9 K | clippy (5 packages, -D warnings) 0, test 0, `cargo tree` md-client shows no reqwest/hyper/tokio/rustls | exit 0, merge bd41dbc, tip 2d20655, ran 198 s |
| md-x-int-ui-bridge | af705ef1c02be1480 | 2 M | 92.5 K | `bridge.test.mjs` 0 (ids 001-005) | exit 0, merge 6dc2a58, tip cd1c8f9, landing check ran 0.2 s (non-Rust diff) |

Rerun after landing, in C:/my-driver-work/units/_landing at 6dc2a58: `node prototype/owner-ui/test/bridge.test.mjs` exit 0, all of int_ui_bridge_001-005 ok.

Target folders deleted: target-md-x-int-wingate, target-md-x-int-skel (ui-bridge had none).

Skel deviations (all landed, listed so the plan owner can amend): it edited `crates\xtask\tests\it\invariants.rs` (not in its row: crate count 30 to 34, ADAPTERS length 10 to 14, lib.rs-declares-modules test skips `src/bin/*.rs`); it added four path entries to the root `Cargo.toml` `[workspace.dependencies]`; it pre-declared workspace dependencies in the four new crate `Cargo.toml` files (cargo prints "unused dependency" manifest warnings, not denied); md-owner declares its modules inline in lib.rs. Wingate: clippy printed "unused dependency" manifest warnings, left alone.

Not done: nothing in wave 1. Not started (no message for it): later waves. The main checkout is on `work`, not following `build`; the orchestrator fast-forwards `work`.

DONE 2026-12-09 03:46
