# P59-read-wave1 (read; no verdicts)
Sources: L = docs\architecture\LOCAL-AI-PLAN.md; MM = docs\architecture\MODULE-MAP.md; AR = docs\architecture\ARCHITECTURE.md.

## 1. LOCAL-AI-PLAN
### §6 (L:251-255)
- L:251 "## 6. One question for the user (yes/no on the recommended answers)"
- L:253 "Move all AI to the PC and keep phones model-free: OCR readers for fuel and odometer photos, payout receipts and NIC/licence, plus the face check, run on the 5070. They run first in shadow mode, then as drafts the user confirms. That reopens "no model on the server" and "no OCR in R1". Voice stays out, and the LLM digest waits for wave 2. **Yes or no?**"
- L:255 "If no: the phones keep EDGE-AI-SOLUTIONS' on-device readers and face check (held rows as they were), and the PC runs only P4 later."
- L:5 "Status: a plan. Nothing is built." L:226 "**Wave 1 (build now if the user says yes; all on the PC; phones lose their model plans):**"
- Rulings reopened L:14-15: D-32 / EDGE D5 "no model on our small server"; DEFINITION §5 "no OCR" (:704), FUEL-020 and PAY-045 "later".

### Wave 1 rows (L:228-234, table Row | What | Kind)
- `md-ai-svc` — L:230 "C++ `md-ai` service: ORT CUDA, PP-OCRv5 server det + rec, `/live`, `/ready`, `/v1/ocr`; CMake build for sm_120; smoke test on a fixed image" | build (Sonnet)
- `md-ai-jobs` — L:231 "Rust: `ai_jobs` table and migration, worker pool, priorities, deadlines, circuit breaker, a fake `md-ai` for tests (recorded responses, R01/C-25)" | build (Sonnet)
- `md-readers-rules` — L:232 "Rust parsers and rules for P1 fuel/odometer, P2 payout receipts (including `md-docread` PDF/QR), P3 NIC/licence; shadow-mode logging of proposal vs typed value; owner verify flag for P1" | build (Sonnet)
- `md-face-svc` — L:233 "P5: face routes in `md-ai` plus phone capture and upload of signed bursts; enrolment template on the server; UR-4 deletion kept" | build (Sonnet), "only if the user agrees to move face"
- `md-ai-bench` — L:234 "PC-side bench that replaces `md-x-readers`: per-field pass rate, coverage, latency p50/p95, VRAM peak, on the shadow-labelled set; switches a field to pre-fill only at the bar" | run (judged)
- L:236 "`md-x-size` is kept, re-pointed at "no ML runtime in the APK"." L:237 "Each row is priced at its briefing... EDGE's `md-litert` was expected at 6 M."
- L:139-143 held rows: "`md-litert` is not built. `md-x-readers` becomes a PC-side bench... `md-x-size` is kept".
- Wave 2 L:239-242: llama-server + 4B VLM fallback (Gemma 4 E4B or Qwen3-VL-4B, bench decides), P2 field tagger, P4 nightly English digest. Wave 3 L:244-247: QLoRA, 8B distillation, Urdu digest.
- Not in wave 1 per L: VLM fallback P1b (L:51), P4 digest (L:95 "wave 2"), llama-server (L:167 "from wave 2").

### Pipelines in wave 1
- P1 fuel/odometer L:37-71: photos upload via existing `POST /v1/households/{id}/media` (L:45); md-server content hash + duplicate refusal "(D-41, existing)" then "enqueues an `ai_job`" (L:46); "C++ `md-ai`: ... PaddleOCR **PP-OCRv5 server det + rec** (Apache-2.0), exported to ONNX and run on **ONNX Runtime C++ with the CUDA EP**" (L:47); Rust rules L:49-50 "Digits-only parse per photo kind (pump display: litres, price, amount; odometer: integer km)"; checks "litres × price ≈ amount within rounding; litres ≤ tank capacity (:311); odometer ≥ last reading (FUEL-003)... plausible; receipt amount = pump amount"; phone keeps photo-quality gate (L:45).
- Modes L:53-55: driver pre-fill; owner verify "mismatch between typed values and photos raises one flag to the owner... runs from day one in shadow".
- Latency L:57-60: "upload response waits at most 3 s for the OCR result"; past 3 s "arrives with the next sync poll. The form is never locked." OCR est. 0.1-0.5 s.
- Quality bar L:61-66: "At most 0.5 % wrong among pre-filled money and odometer fields"; "Pre-fill per field only at coverage ≥ 50 %"; "at least 300 labelled photos per kind; 1,000 for confidence thresholds"; labels = typed values + "hand-checked 10 % sample"; report pass rate per field and fallback rate.
- P2 L:73-86: Rust `md-docread` "PDF text layer via `lopdf` and QR via `rxing`" (planned E:87-88); PP-OCRv5 on screenshots; "Rust template parsers per wallet or bank app"; rules: "amount matches the pay-run line or advance, the date falls in the period, the reference is unique, and the hash is not a duplicate"; owner confirms then driver handshake (PAY-032 :455); L:86 "OCR text is not logged beyond the job's lifetime". Field tagger = wave 2 (L:80).
- P3 L:88-93: PP-OCRv5 on four photos; rules "NIC format 5-7-1 digits; NIC on licence matches NIC card; expiry valid future date (feeds :585)"; "OCR text is discarded after the proposal".
- P5 face L:108-120: phone burst signed with device key (OA-12), "C++ `md-ai` on ONNX Runtime CUDA: face detection and landmarks, a check that the action was performed, a passive presentation-attack model, then the embedding and a 1:1 match against the enrolment template"; "same model families chosen in FACE-04/05... same weights and licence. A larger server model only after a licence check, because popular face weights are non-commercial" (L:114). Targets "FMR ≤ 1:10,000 and FRR ≤ 5 %" (L:116); est. <0.5 s; burst ~5 frames, 30-60 KB each at 480 px (L:153); offline checks marked weaker (L:119). Face model name/licence: NOT named in plan; L:262 "The face-weights licence must be confirmed for server use."

### Service shape (L:159-208)
- L:161 "Two separate processes, never a library linked into md-server."
- `md-ai` L:162-166: C++17, ONNX Runtime C++ CUDA EP; "small HTTP server on `127.0.0.1` only"; routes "`GET /live` (process up, never touches the GPU); `GET /ready` (models loaded and a test inference under its timeout); `POST /v1/ocr`, `POST /v1/face/verify`, `POST /v1/face/enrol`"; "stateless. Requests carry the image bytes (or a content id it reads from md-storage read-only) and a deadline header"; reply "JSON with per-field confidence and the model version". Exact JSON field names: not specified.
- llama-server L:167-171 (wave 2): `127.0.0.1`, `--api-key --metrics --jinja`, `-np 2`, `-c 8192`, f16 KV, `--sleep-idle-seconds`; `/health`; `/slots?fail_on_no_slot=1`.
- Boundary L:173 "md-server (Rust) owns everything else... The C++ side never sees user ids beyond an opaque job id, and never writes to PostgreSQL."
- Queue L:175-183: "durable `ai_jobs` table in PostgreSQL holds the job id, kind, content hash (idempotency key), priority, deadline, state and attempts" (only columns named; no types/DDL); "Rust worker pool takes jobs with `SELECT ... FOR UPDATE SKIP LOCKED`"; "Priorities: interactive pre-fill > verify > enrolment > nightly digest. The lowest are shed first."; "tokio `Semaphore`: OCR 4 in flight, face 2, LLM 2"; "A job past its deadline is dropped on dequeue"; "One retry, at the worker layer only, with jittered backoff, and only for idempotent reads"; "circuit breaker opens after 5 consecutive failures for 60 s; jobs then complete as "no proposal""; "Dead-letter after 3 attempts". Job kinds named only implicitly (OCR for fuel/odometer/receipt/NIC-licence, face verify, face enrol, digest); no kind strings given.
- Deadlines L:204 "OCR 2 s, face 2 s, VLM 15 s, digest 60 s". Stop switch L:197 "a config flag... sends every job to "no proposal" with no restart".
- Start/supervise L:201-206: "md-server starts and serves without AI. It polls `/ready` and enqueues only when ready; otherwise jobs complete as "no proposal"."; "A supervisor restarts `md-ai` and `llama-server`... backoff... systemd `Restart=on-failure` in WSL2, or the Windows Service Control Manager natively; to be fixed by the builder to match how md-server runs"; "Restarts are capped to avoid crash loops (R30)".
- Metrics L:205 "queue depth, time in queue, per-kind latency, fallback rate, proposals accepted / edited / rejected". L:206 "The degraded path ("no proposal") is exercised in tests (R30)."
- Build/platform L:208: "CUDA 12.8+ or 13.x builds with an sm_120 ... target or PTX; ORT GPU package with cuDNN 9; llama.cpp built with `-DGGML_CUDA=ON`. Both run on Windows and in WSL2". L:230 "CMake build for sm_120". vcpkg: not mentioned. Cargo for Rust rows: not stated in plan (existing kit-unit/cargo flow).
- Model files L:222 "Model files are fetched once from the publishers' official repositories, checked by hash, and kept in one `models\` folder outside OneDrive." (no deeper file names). Disk L:210-221: ORT+CUDA/cuDNN 1.5-3 GB; PP-OCRv5 + face ONNX 0.2-0.4 GB; total 6-9 GB; C: ~39 GB free. VRAM wave 1 L:189-190: OCR 0.5-1.0 GB, face 0.3-0.5 GB; host RAM md-ai 1-1.5 GB (L:199).
- Test/bench L:230 smoke test on fixed image; L:231 fake md-ai; L:234 md-ai-bench; L:260 "Every *est.* figure must be measured on the 5070 by `md-ai-bench`."
- Shadow principle L:29 "Off → shadow → pre-fill"; L:27-30 "AI never blocks a user".

## 2. Existing code wave 1 meets (no unit owns AI today: grep ai_job/md-ai/docread in MM, AR, crates/*.rs: no hits)
- Media upload: `md-x-server-media` owns "`POST /v1/households/{household_id}/media`" with kinds "`ObjectKind::Selfie`, `Document`, `FuelPhoto` and `FaceCheckPhoto`", sealed via md-archive, content-id naming (so same file once), size limit, 422 for other kinds; migration in md-archive range; daily deletion job for face photos 30 days after flag close (UR-4) — .harness\build-plan\md-x-server-media.json owns[0..4]; needs ["md-x-server-flags"]. Landed (code in crates/md-server/src/routes.rs, md-wire ROUTES).
- Migrations: crates\md-wire\src\pg_migrations.rs:26-49 ranges: md-store-pg 1000-1999 used 19; md-server-edge 2000-2999 used 5; md-relay 3000-3999 used 0; md-push 4000-4999 used 0; md-archive 5000-5999 used 1 (line 55 area). "A new migration raises `used` by one (edit by the owning area)" (:4). No range exists for an AI area (rest of file not read beyond line 55).
- Jobs: crates\md-server\src\jobs.rs:2 "the jobs table and the in-process runner of ADR-004 D6 and SRV-15" (`JOBS_DDL` :23, `register(kind, handler)` :115); owner unit `md-server-edge` ("jobs table", MM:149; md-server-edge.json owns "axum edge stack","auth","RLS tenant setting","jobs table"; needs md-c-ports, md-c-wire). `ai_jobs` is a separate table in L; no overlap noted in files.
- md-server crate files: auth, edge, feeds, jobs, lib, main, metrics, public, routes, signing, tenant, x_consent, x_driver_feed, x_fuel, x_location, x_packs, x_pay, x_traffic, x_workflow (.rs under crates\md-server\src). No crates\md-server\migrations folder.
- Unit ownership rows (owns/needs from .harness\build-plan):
  - md-server-api: owns "route handlers"; needs md-core-employer, md-store-pg, md-server-edge, md-relay, md-push, md-archive. MM:149 "md-server-api (wave 5: route handlers, tree-head signing)"; MM:234 INT-09.
  - md-x-server-main: public fn building served app from config + `md-server` binary reading env vars (crates/md-server/src/main.rs) — where an AI-stop flag / md-ai URL config would sit.
  - md-x-server-pg: moves routes.rs `State_` to PostgreSQL, `Directory` trait impl, md-store-pg additions.
  - md-x-server-idem: Idempotency-Key replay table "in md-server-edge's range"; md-wire ROUTES additions.
  - md-x-server-metrics: GET /metrics, structured logs (AI metrics in L:205 would add here).
  - md-x-server-feeds (fuel-price job, traffic job), -flags (flag pass; md-flags functions), -evidence/-evidence-2 (EvidenceReader, restart seeding), -relay, -archive (chunks, push), -harden (md_devices RLS), -rls, -signin (4 sign-in routes), -witness (seen_head): all edit crates/md-server/src/routes.rs (shared file).
  - md-face: owns "face-check flow","FaceMatcher port use"; needs md-c-ports. md-face-litert: "LiteRT FFI adapter"; needs md-face, md-c-ports (MM:22 "built only in the Android rows"; L:140 not built if wave 1 accepted).
- Domain crates: md-fuel (MM:73-74 owner unit md-fuel: fuel events, odometer intervals, price check; FUEL-001..038 rows mostly md-fuel/fuel.rs); md-ledger-book / md-ledger-pay (PAY-001..013, MM:89; PAY-032 not seen in grep range); md-face (FACE-01..21, tests crates/md-face/tests/it/face.rs; FACE-04/05/14 secondary md-face-litert); md-flags-engine (FUEL-013, FACE-21); md-archive (FUEL-017, 5 R1 rows; MM:161); md-identity (FACE-03). Existing server glue files crates/md-server/src/x_fuel.rs, x_pay.rs exist (owner unit not looked up).
- MM:22 "No LiteRT, ONNX Runtime or other native ML code in the host b[uild]" (line truncated in my read: crates/MM decision row for md-face-litert; contradicts L:47 as written, not judged).
- AR:77 "`md-server` | axum and tokio binary; edge stack, jobs, auth, RLS tenant set per transaction | ADR-004 D1, D5, D6, D12"; AR:97 media row: "selfies, face-check photos, NIC, licence, receipts stored conte[nt-addressed]" server-side.
- `md-docread`: no crate in crates\ (listing has no md-docread); L:77 says planned in E:87-88.

## 3. Files P55 / P58 own (avoid)
- BUILD-PLAN.md: `git status --short docs/plan` shows only `?? docs/plan/TEST-PLAN-FULL.md`; docs/plan/BUILD-PLAN.md has no uncommitted edits (last commit 89a2490). P55-STATE.md and P55-common.md do not mention BUILD-PLAN.md. Untracked in .harness/build-plan: md-p58-sim.json, md-x-int-w4-{signup,tests,vmsetup}.json.
- P55 (P55-STATE.md:7; briefs\P55-common.md:16 "`owns` is your whole write scope"; :23 shared files "edit only your own block"; :24 may append one `mod` line to a tests\it main.rs):
  - md-x-int-w4-signup: android/app/src/main/java/cc/mydriver/app/duty/Attestation.kt (class ServerNonce); android/app/src/test/java/cc/mydriver/app/duty/DutyTest.kt; crates/md-ffi/tests/it/int_ffi_app.rs (int_ffi_app_001); crates/md-ffi/src/x_app.rs conditionally.
  - md-x-int-w4-tests: crates/md-server/tests/it/x_ops_scripts.rs, x_server_metrics.rs, x_load.rs (tests only).
  - md-x-int-w4-vmsetup: ops/vm-test/lib.sh, e2e.sh, emu.ps1, README.md; docs/ops/WSL-ENV-RECORD.md and docs/ops/HOME-HOSTING.md (MD_PG_URL and port 19000 lines only).
  - P55 coordinator final step runs cargo test --workspace, android builds on build 3454d6d in C:/my-driver-work/units/_landing.
- P58 (briefs\P58-run-*.md; only run-2 and run-5 are code units):
  - md-p58-sim (md-p58-sim.json owns): crates/md-owner-host/src/modelsim.rs (+ modelsim/), src/bin/md-modelsim.rs, src/bin/md-faultproxy.rs, tests/it/int_modelsim.rs (+ one mod line in tests/it/main.rs), seeds/regressions.txt, Cargo.toml [[bin]] only, src/lib.rs one `pub mod modelsim;` line.
  - md-p58-emu (P58-run-5.md:14-18; row md-p58-emu.json not yet on disk): ops/vm-test/emu-scenario.ps1, cdp.ps1, scenarios/emu/*.json, ops/vm-test/routes/, android/app/src/androidTest/.../E2eTest.kt and E2eSupport.kt, android/app/build.gradle.kts (-PmdBaseUrl), android/app/src/debug/res/xml/network_security_config.xml, `data-test` attributes in prototype (line cut at 500 chars; remainder not read).
  - P58 runs 1,3,4,10: deliverable files only (.harness/units/P58-run-N.md); runs 6-9 not inspected for owns.
- Overlap noted: P55 vmsetup and P58 emu both touch ops/vm-test/*; neither touches crates/md-server/src, crates/md-wire, crates/md-fuel, crates/md-face, md-store-pg.

## 4. Plan's open items and risks (verbatim short)
- L:257-264 "P56 phone figures (the file was not on disk at writing)." / "Every *est.* figure must be measured on the 5070 by `md-ai-bench`." / "Urdu quality is unknown for every model (record gap 1)." / "The face-weights licence must be confirmed for server use." / "Whether md-server runs natively on Windows or in WSL2 decides the supervisor and the CUDA package." / "No labelled Pakistani pump, odometer or receipt photos exist yet: shadow mode collects them from the first real users and the emulation runs cannot."
- Risks L:67-71: "A wrong amount accepted on trust"; "A doctored photo"; "Prompt injection via receipt text: only in the VLM tail"; privacy "OCR adds no new data". P2 L:86 third-party names in receipts. P3 L:93 NIC personal data. P5 L:118-120 biometric data on PC; replay; "Late verdicts when offline."
- L:185 VRAM figures "est., to be measured"; L:196 ORT `gpu_mem_limit` "caps only the arena".
- L:5 "Every latency and VRAM figure marked *est.* is an estimate... must be measured on the 5070 before a pipeline leaves shadow mode."
- L:3 floor-phone figures are EDGE's own until P56 lands.
- Not specified in plan (gaps, no verdict): ai_jobs column types/names beyond L:176 list; job kind strings; /v1/ocr request/response field names; face model name; model file names/hashes; the md-ai install path beyond "`models\` folder outside OneDrive"; C++ toolchain/package manager.

DONE
Thu Dec 10 04:41:04 PST 2026
