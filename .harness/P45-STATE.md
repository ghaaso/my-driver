Session eb20e782, kind analyse (P45, integration plan; started by the orchestrator 2026-12-08 22:25 +05:00)

Cap 18.6 M tokens

Deliverable: docs\plan\INTEGRATION-PLAN.md

## Work in hand
Step 1 learn (four Sonnet lean-read helpers), step 2 judge and write the plan, step 3 rows under .harness\build-plan\ and kit-unit on each.
Note: .harness\briefs\P45-check.md ... P45-shell.md are an earlier wave's briefs (P42b's UI build); this session's files are named P45-int-*.

## Units
| Unit | Source | Output | Agent id | Limit | Result |
|---|---|---|---|---|---|
| int-server | md-server, md-wire, md-relay, md-sync, md-push | .harness\units\P45-int-server.md | afb79ba854199332f | 3 M (exp 1.8 M, hc1-0110) | DONE 22:28, 151 K tokens; one md-server bin, no TLS, MD_* env, 37 routes JSON+b64 CBOR, bearer 15 min + refresh, no CORS/static/HTML, PG + RLS, no test runs the binary |
| int-core | md-ffi, md-core, md-store-sqlite, owner domain hops | .harness\units\P45-int-core.md | ae80d4ff81369f7e4 | 3 M (exp 1.8 M, hc1-0110) | running (22:28) |
| int-ui | prototype\owner-ui, showcase, driver UI search | .harness\units\P45-int-ui.md | a7a45383680d89fbb | 3 M (exp 1.8 M, hc1-0110) | DONE 22:28; 43 pages, 34 view ids, 29 commands via MD_FFI.query/handle only; 5 commands not in stub; no driver UI; showcase self-contained |
| int-adr | ADR-001/002/004/007 (+005, 009 search), ARCHITECTURE §1-3 | .harness\units\P45-int-adr.md | aab767421a0b88c3c | 3 M (exp 1.8 M, hc1-0110) | DONE 22:27:57, 134 K tokens; no web target (ADR-001:145 no WebView), native shells over UniFFI, hardware keys, /v1 HTTPS+JSON + CBOR records, no E2E (server may read), server never authors content |

| int-rows | write 8 md-x-int-* rows + kit-unit scratch check | .harness\units\P45-int-rows.md | aa7e1cfab449e7090 | 2.6 M (exp 1.2 M, r58-0104) | DONE 22:39, 85 K tokens; 8 rows md-x-int-*; kit-unit start 8/8 exit 0 in scratch; hooks' readers 85 rows, 0 bad; lanes chosen by helper (skel contract; ui-bridge, vm-scripts, client adapter; owner-core, views domain; host top) |

## Outputs
docs\plan\INTEGRATION-PLAN.md written 22:46 (sections 1-7), DONE line after the rows helper returns. target-p45 deleted; p45-clippy.log kept (cited in plan §1).

## Results
Readers: all four DONE (adr 134 K, ui 102 K, server 151 K, core 200 K tokens by notification). Plan §1-§7 written from them; no DONE line (builders start at DONE, and the plan is incomplete under the rulings below).

## Rulings received after the plan was drafted (orchestrator messages, 2026-12-08 ~22:50)
R1 (user): "my teammate wont be doing shit we'll have to handle everything thats left work accordingly i approve". Orchestrator: the four unlanded rows (md-face-litert, md-suite, md-x-android-lib, md-x-size) are ours; one Sonnet lean-read helper establishes per row what it asks, what exists in crates\ and branch history, why not landed, what it needs on this Windows PC (path:line); new section "Everything that is left" (four rows, owner-UI wiring, server-side gaps, driver client + UI (teammate's PR says "no phone UI"), VM checks, hosting by reference to P46), each with: does the hosted owner UI need it, size from a basis record, depends on; order so the shortest path to "owner UI working against the real backend, hosted on this PC" starts first and never waits on phone-side work; every install/download listed exactly; a driver UI is a separate design line under the user's UI method, sized, not designed. Local `build` is pushed: origin/build = local build = 1716d85.
R2 (P46 DONE): Linux env = one WSL2 Ubuntu 24.04 distro (systemd, PostgreSQL 17, md-server, cloudflared); test copy `mydriver-test` on ports 15432, 18080, 19000, 19464 (HOME-HOSTING §3: make/reset/delete). Open point O1: MD_ARCHIVE_URL names an HTTP storage service that does not exist in the repo (client and test stubs only; wire contract crates/md-archive/src/objects.rs:250-253); without it the server starts but media upload and chunk archive answer 503 -> add a build unit for it, say whether the hosted owner UI needs it on day one. Mention only HOME-HOSTING O2-O15 points our units/checks depend on.
R3 (user): "start the builders as soon as the plan is done, also the devoops testing and running vms to simulate and run multiple users to catch if the app misbehaves". Orchestrator: section "First wave" near the top (row file, owned files, kind, model, effort, token limit line with basis, skills by SKILL.md path and section, the one check), then later waves and what each waits on; copies_dir on this PC; installs/downloads wave by wave; multi-user simulation as build units plus a run: (a) simulator built from repo client crates (real wire), (b) flows and how many users at once, (c) properties asserted during and after (household isolation, money balances, convergence after sync, no failed or hung request under concurrency, server survives restart mid-run), (d) exact commands and pass conditions; more than one VM only where a property needs it; otherwise only checks that change what is done next; if over the 80 M cap (29 M reserved for P45+P46), order waves so the first fit and state total and shortfall.

## Hand-over (P45 -> P45b): why
P45 used 13.0 M of its 18.6 M cap by creep-gate's count when the rows helper started (before 22:39), and its window was at about 225 K (line about 261 K); the added scope does not fit. Successor brief: .harness\briefs\P45-successor.md (Opus high, limit 12 M).

## Work left for P45b (in order)
1. Read the rows helper's result `.harness\units\P45-int-rows.md` (8 rows md-x-int-* for plan §4). If it is missing or not DONE, its agent was aa7e1cfab449e7090 (P45's helper; P45 waits for it before ending).
2. Start (meter first, in an earlier message) one Sonnet lean-read helper on the four unlanded rows (R1), output `.harness\units\P45b-rows4.md`; limit 3 M (exp 1.8 M, hc1-0110). In parallel, if wanted, one on HOME-HOSTING O1-O15 + §3 for the facts the checks need, and one on `crates\md-archive\src\objects.rs` (contract of the storage service) plus `crates\md-server\tests\it\x_load.rs` (existing load-test pattern to reuse for the simulator).
3. Amend docs\plan\INTEGRATION-PLAN.md:
   a. New "First wave" section near the top, startable as written (R3). Wave A as plan §4 (skel, ui-bridge, vm-scripts) plus the storage-service unit (new crate, e.g. md-storage: the HTTP object store md-archive's HttpBackend expects, disk-backed; P45's view: not needed for the 15-view slice on day one (no media or archive in the slice), needed before the hosted product handles photos and closed pay periods; it has no dependency, so it starts in wave A). Wave B as §4. Skills: Rust units load `.claude\skills\rust-error-handling\SKILL.md`; client, host, storage, simulator also `rust-async-concurrency\SKILL.md` and `rust-security-audit\SKILL.md` sections 3, 4, 6; non-Rust units none. Effort: high for skel, client, host, storage, simulator; medium for views and scripts. copies_dir `C:/my-driver-work/units` (C:\my-driver-work exists, outside OneDrive; 76 GB free at 22:33).
   b. New "Everything that is left" section (R1): the four rows (from step 2), the wiring units (§4), storage service, server-side gaps found (md-server main.rs:36 unix-only signal -> skel; App-Version header unread, S§3; md-wire ROUTES list missing 7 routes, S§2; Problem detail/instance not sent, S§3 - none needed for the owner UI), multi-user simulator, driver client + driver UI (separate design line under the user's UI method: an Opus design lead that learns first, sized from P42/P42b's records; then a build; a real driver phone needs the Android shell over md-ffi = md-x-android-lib + a Kotlin app, phone-side, runs beside or after the owner path), VM checks (§5), hosting (P46's HOME-HOSTING.md by reference).
   c. Multi-user simulation (R3): build unit `md-x-int-loadsim` (needs skel, client, owner-core; lands after client): a bin in md-client (or crate md-loadsim) running H households x (1 owner + 2 drivers) as tokio tasks, owners as md-owner Replica + md-client Device, drivers as md-client Device playing K5 scenarios; reuse x_load.rs pattern. Suggested run: H = 20 households (60 devices) for 10 minutes, then H = 100 for 5 minutes. Properties: (1) isolation: no pull, pay-book, workflow or outbox of household A ever holds a record or id of B, and A's token on B's paths gets 403/404 on every route; (2) money: every household's pay book balances, and owner replica and driver pay-book list the same transaction ids after final sync; (3) convergence: after a quiet final sync each owner replica's record count equals the server tree-head size for its household; (4) no request answers 5xx or takes over 15 s (edge timeout), no task hangs (per-task deadline); (5) restart: `systemctl restart md-server` in mydriver-test at minute 5; clients retry with the same Idempotency-Key; afterwards no record lost or duplicated (per-device seq contiguous on server, counts equal to what each client sent). One extra distro `mydriver-sim` for the clients only for property 5 (clients must outlive the server restart; all WSL distros share one VM, HOME-HOSTING §3, so it is not a separate machine). Output: one JSON summary + PASS/FAIL per property; exit non-zero on any FAIL. Price it from r57-0173 (builder) and hc1-0110 (run).
   d. §5 V-checks: point at mydriver-test ports (PostgreSQL 15432, md-server 18080, storage 19000, metrics 19464, per R2); add the simulation run as V8 after V7.
   e. Installs/downloads wave by wave: wave A on Windows: D1 `cargo fetch --locked` (crates.io; P45's 22:33 check: offline resolution fails on aes-gcm). VM phase: P46's U13 list (Ubuntu 24.04 image, PostgreSQL 17 apt packages, rustup + toolchain 1.100.0, cargo fetch inside the distro, cloudflared). Phone-side waves: whatever step 2 finds (expected: Android SDK command-line tools + NDK, cargo-ndk, rustup targets aarch64-linux-android / armv7-linux-androideabi / x86_64-linux-android, a JDK for Gradle, the LiteRT runtime library and the face model file) - list exactly.
   f. §6 price: add storage, loadsim, the four rows, the driver design + build lines; total vs the 80 M cap (P45 closes at about 14-15 M of its 18.6 M; P46's actual from the orchestrator); order waves so the owner path fits first and state any shortfall.
   g. §7: keep D1, D2; D1 now also covers the Linux-side downloads only if P46's U13 is not already given; add a decision only if an install for phone-side work needs the user's word (it does: README item D3/D4 style).
4. Run kit-unit's scratch check (as in .harness\briefs\P45-int-rows.md "Check") on every new or changed row.
5. Write the DONE line last (it starts the builders, R3).

## Facts P45 established (do not re-derive)
- Windows build: `cargo clippy --workspace --all-targets --offline --locked` fails at resolution ("no matching package named `aes-gcm`", md-archive), log C:\my-driver-work\p45-clippy.log; md-server main.rs:36 `tokio::signal::unix` ungated (read). C: 76 GB free.
- xtask layer lists: crates\xtask\src\workspace.rs DOMAIN[17], ADAPTERS[10], UNSAFE_ALLOWED[3]; new crates go into ADAPTERS (skel owns the edit).
- FlagRaised records are written by the OWNER (md-core x_records.rs:201-212, refuse_unless(a,false)); the owner side must run flag raising; server flag sweep only sends outbox notices.
- Driver cannot pull the household log (owner only, routes.rs:935); driver reads pay-book, workflow, fuel-stations, outbox.
- Landing check runs nothing for a non-Rust diff (tools\landing-check.mjs header) -> the coordinator reruns those units' checks on the landed tip.
- kit-unit reads no row fields; the hooks floor-gate/unit-gate read them (archive\.harness\units\P40-h3-rows.md:26).

## Meter
2026-12-08 22:27 +05:00 (before wave 1): 5-hour 87 %, weekly all models 78 %, Fable 15 %; lead context 102 K.
2026-12-08, between 22:33 and 22:39 +05:00 (clock not copied at the reading; before wave 2, rows helper): 5-hour 16 %, weekly all models 73 %, Fable 3 %; lead context 213 K.
Lead check 22:33: Windows clippy --offline --locked fails at resolution (aes-gcm missing from cargo cache), log C:\my-driver-work\p45-clippy.log; target-p45 created (empty of builds) - to delete.

## Next step
All P45 helpers ended (rows helper DONE 22:39). P45 ends with a BLOCKED: closing message asking the orchestrator to start P45b from .harness\briefs\P45-successor.md. Step 1 of "Work left for P45b" is done (rows result in .harness\units\P45-int-rows.md). P45 is kept until P45b's DONE (keep-or-destroy rule).
