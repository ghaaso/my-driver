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


## Wave B (orchestrator message 2026-12-09 03:47; copies cut from build 64b22e9)

Meter before the starts: 5-hour 25 %, weekly all models 86 %, weekly Fable 20 %. Cap in the state file 73 M (15 + 6 + 52). All seven landed through `kit-unit land`, each landing check exit 0, in this order:

| Unit | Agent id | Limit | Tokens at end | Check | Landing merge (tip) |
|---|---|---|---|---|---|
| md-x-int-vm-scripts | a007c58bc79df5049 | 3 M | 51 K | sh -n, --print-plan 0 (rerun in _landing 0) | 4521b65 (a400197) |
| md-x-int-storage | ad4d2ae9331ef08bf | 7 M | 141 K | clippy 0, test 0 (int_storage 001-004) | b66fbb3 (f95c5a6) |
| md-x-int-public | a110144163494375b | 4 M | 154 K | clippy 0, test 0 (001 ran; 002, 003 #[ignore] MD_PG_URL) | bd66de6 (e424934) |
| md-x-int-views-day | ab3f8acbcbfd2a621 | 8 M | 201 K | clippy 0, test 0 | 823b8b4 (0602bcb) |
| md-x-int-views-money | af8779f6841b71e3e | 8 M | 195 K | clippy 0, test 0 | 84ee208 (e542b6c) |
| md-x-int-owner-core | afa9ccbf5e5d4ed6e | 11 M | 280 K | clippy 0, test 0 (int_owner_core 001-005) | 7cc7b93 (8ad53e1) |
| md-x-int-client | a8d734809500ec79e | 11 M | 273 K | clippy 0, test 0, no reqwest/hyper/tokio/rustls | d4028f9 (9c26e39) |

Total of the seven helpers about 1.3 M tokens against 52 M of limits. Target folders deleted for all wave-B units.

Rulings applied (orchestrator): (1) `crates\md-server\tests\it\main.rs` is a shared file of md-x-int-public: append exactly `mod int_public;`; the public helper's first two Edits of it were refused by the permission classifier, the third (after the ruling was quoted to it) succeeded. The same rule holds for any unit whose one check is a new test file under an existing harness. (2) `crates\md-owner\tests\it\int_skel.rs` became a shared file of md-x-int-views-day: only int_skel_001 and 003 changed (001: no longer asserts every view answers notBuilt, now asserts VIEW_IDS equals the 34 ids and query returns an object each; 003: same for the 29 commands, and no longer asserts ctx.writes empty). views-day landed first; views-money, owner-core landed on the merged result without touching it.

Row gaps for the plan owner: skeleton stub assertions needed an owner in wave B; the rows of tests-only units need their `mod <name>;` line named in the row; md-storage test 004 cannot use md-archive's real HttpBackend without md-types as a dev-dependency (Cargo.lock edit; the real-backend version is under `#[cfg(any())]` in int_storage.rs, steps in its HANDBACK); the row's rule "PUT must hash to the id" breaks the real upload path (Archive::put hashes the plaintext, sends sealed bytes under that id), so md-server pointed at md-storage cannot store objects until the hash check is dropped or changed; md-client int_client_005 runs against an in-test fake server, not build_server (md-client has no dev-dependencies for it; the real-server version belongs in md-x-int-host), int_client_001 does not test FileKeyStore (it is in md-owner-host); md-server enrolment checked no origin (public added PasskeyPolicy, optional WebAuthn fields, MD_PASSKEY_RP_ID default mydriver.cc, MD_ANDROID_APK_HASHES; signature must be raw 64-byte r||s); owner-core: V5/V4 needs wages posted before confirm_deduction (insufficient_wages), new Replica fields (a struct literal without ..Default::default() will not compile), the host must write Replica::pending_raises as FlagRaised records, home views answer None while Replica::built is false, flag is soft unless the attested level is Hardware, no proposed-deduction amount rule exists (the user's decision); views-day: no errand list or template in WorkflowBook (errand read by id only, labels "Step N"); views-money: payment method, ref and receipt are null (pay book keeps only id, date, entries), commands push pay_transaction writes the host must apply; client: enrol_owner takes begin_owner_enrolment() nonce first, tree heads and pulled-record device signatures are not verified, no mutation check ran (the classifier refused a temporary edit to break a check). Unused-dependency manifest warnings (serde in md-owner, tower-http in md-storage) are not errors.

Not done: nothing of wave B's seven. Not started: later waves (C: md-x-int-host, md-x-int-ffi-app, md-x-android-lib; D, E) , which need the orchestrator's message. The main checkout (`work`) does not follow `build`; the orchestrator fast-forwards it.


## Wave C so far (orchestrator messages 04:05 and after the section 16 amendments; build = 2b4824b at the start)

Meter before the ffi-app start: 5-hour 44 %, weekly 88 %; before the storage-fix start: 5-hour 47 %, weekly 88 %; after both landed (04:25): 5-hour 92 %, weekly 93 %.

| Unit | Agent id | Limit | Tokens at end | Check | Landing merge (tip) |
|---|---|---|---|---|---|
| md-x-int-storage-fix | a5ebce9873ec3e1dc | 3 M | 110 K | clippy 0, test 0 (int_storage 001-004; 004 now real over md-archive HttpBackend) | 56a8f64 (8969b5c), landing check 78.2 s exit 0 |
| md-x-int-ffi-app | a50eb469e37cff150 | 8 M | 299 K | clippy 0, test 0 (md-ffi 13 passed incl. int_ffi_app 001-004; md-owner, md-client pass) | d695c56 (96ff450), landing check 77 s exit 0 |

Both target folders deleted. Rulings applied: the standing mod-line rule quoted in both briefs; ffi-app told of its amended row (cycle.rs, nonce first, raw 64-byte r||s passkey; shared lines `mod int_ffi_app;`, `pub mod cycle;`). Deviations: storage-fix added md-core as a dev-dependency (workspace path, no download; Archive::new needs md_core::ports::Clock) and leaves unused-dependency manifest warnings for hex and tower-http. ffi-app: md-ffi/Cargo.toml also adds serde_json and base64 (workspace dependencies); its tests use an in-process stand-in server, real-router coverage is int_host_005; `sync` returns notices 0 and does not drain the outbox; DriverApp answers notBuilt/not_built; confirm_deduction with posted wages was not exercised end to end (no pay run exists); the cycle ignores capH and split on save_shift and refuses a text step on save_checklist. The `kit-unit` process the orchestrator saw at 04:08 was not a landing of mine (I had none running then; the landing copy was clean and build stayed 2b4824b until my storage-fix landing).

NOT STARTED: md-x-int-host (row re-read from disk at 04:25: limit 15 M, expected 10 M, skills M, P, S, needs all five landed: they are; owns md-owner-host src and tests int_host/int_loadsim, dev-dependencies md-server and md-storage and the Cargo.lock edit it needs). Reason: the 5-hour meter reads 92 % (weekly 93 %), so a 10-15 M unit would very likely be cut off, and my own context is at 254 K, at my hand-over line. md-x-android-lib stays unstarted (Android tools not installed).

Successor brief (state file .harness\P49-STATE.md has the table): a fresh coordinator (Sonnet, high, brief from the orchestrator) reads ORCHESTRATION in full, this file, and `docs\plan\INTEGRATION-PLAN.md` section 16; reads the usage meter in a message of its own; runs `.harness\bin\kit-unit.exe start md-x-int-host` (build tip d695c56, LF copies); starts one lean-build helper `build: md-x-int-host` (Sonnet, high, 15 M, basis r57-0173, skills by SKILL.md path: rust-error-handling whole, rust-async-concurrency whole, rust-security-audit sections 3, 4, 6), with the row path, section 11 and 16, the Cargo.lock rule (first cargo command --offline without --locked, then --locked; only md-owner-host's entry changes; merge build before landing), kit-queue with CARGO_TARGET_DIR=C:/my-driver-work/target-md-x-int-host, three failing tries then stop; lands it with `kit-unit land`; sets the state-file Cap high enough (the gate counts the session's tokens spent plus limits; it read 66 M at 04:14).

DONE 2026-12-09 04:27
