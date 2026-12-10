# P59 local AI: learning record (Opus analyse session)

Session started 2026-12-10 by the orchestrator. Turn 1 is learning only (learn-first rule); the task arrives by message afterwards.
Read first, in full: `CLAUDE.md`, `README.md`, `docs\orchestration\ORCHESTRATION.md` (all 358 lines).

## Journal (decisions / ruled out / corrections)
- Project context read through two Sonnet `lean-read` helpers; their full extracts: `.harness\units\P59-read-aiplan.md` (LOCAL-AI-PLAN + P57, ~215 lines, DONE 04:37 +0500) and `.harness\units\P59-read-defplan.md` (DEFINITION §1.2, BUILD-PLAN, md-x-server-pg.json, ~75 lines, DONE 04:37 PST). Facts in §1 below are from their returns (marked "helper"); a defect claim later must be re-read by me (ORCH §6).
- Domain docs fetched through five `collect:` web-fetch helpers (Sonnet), official pages only, queries without project names. Meter before the waves: 5-hour 48 % / weekly 16 %, then 50 % / 17 %.
- Hooks met: fanout-gate needs a `get_usage` reading in a message before each wave of starts; tier-hook needs the kind prefix on web-fetch helpers too.

## 1. Project context (helper)

**LOCAL-AI-PLAN (`docs\architecture\LOCAL-AI-PLAN.md`)**
- Two separate processes, nothing linked into `md-server` (:161): `md-ai` = C++17 on ONNX Runtime C++ with CUDA EP, HTTP on 127.0.0.1 with `/live`, `/ready`, `/v1/ocr`, `/v1/face/verify|enrol`; `llama-server` = unmodified upstream, from wave 2.
- Models: OCR PP-OCRv5 server det+rec; VLM fallback Gemma 4 E4B or Qwen3-VL-4B (a bench picks), GGUF Q4_K_M, mmproj q8. Jobs: fuel/odometer, payout receipts, NIC/licence, nightly digest, face check.
- Queue: PostgreSQL `ai_jobs`, `FOR UPDATE SKIP LOCKED` (:177); no LISTEN/NOTIFY. Dispatch limits OCR 4, face 2, LLM 2; circuit breaker 5 failures → open 60 s; deadlines OCR 2 s, face 2 s, VLM 15 s, digest 60 s.
- VRAM (all *est.*, to be measured on the 5070): OCR 0.5-1.0 GB, face 0.3-0.5 GB, 4B VLM 4.5-6 GB, desktop 1.5-2.5 GB; peak ~7-10 of 12 GB. No tokens/s figure in the plan; P57 R53: 5070 ~128 t/s tg128 on Llama-2-7B Q4_0.
- Open in the plan: md-server on Windows or WSL2 (:263); supervisor left to the builder (:203).
- Inconsistencies the helper found: "One retry" (:181) vs "Dead-letter after 3 attempts" (:183); plan cites R07/R02 for an sm_120 target (:208) but P57:99 says no NVIDIA page names it; figures without source in either file (2.3 GB PostgreSQL, 39 GB disk, 31 GB RAM); P57 status lines stale (:6, :198 "open" vs :258 LEARNED).
- P57 could not find: Urdu OCR/VLM quality, sm_120 build flags, IPC latency, Windows service recovery, budget-phone figures (P56 phone figures missing when the plan was written).

**DEFINITION §1.2, BUILD-PLAN, unit row**
- §1.2 has no ruling on a home PC, GPU, local models, C++ or a ban on external AI APIs (those rulings live in the user's memory: C++ for AI/ML, Rust for the rest, no external AI APIs, light models on the RTX 5070 12 GB). AI/OCR text in DEFINITION: FUEL-020 (:327) and PAY-045 (:468) "on-device OCR", status "later"; :704 "The app does not read receipts either (PAY-032)"; OA-7 (:105) receipt reading "later". UR-8 (:68) long-term storage on a separate own cheap-storage server; UR-23 (:83) small-server cost line. → P59's server-side AI is not yet reflected in DEFINITION scope rows.
- BUILD-PLAN's only non-Rust component: LiteRT C API on Android via gated crate `md-face-litert` (`unsafe` FFI), held on D3/D4, size test `md-x-size` (fails > 40 MB). No wave, download item, test gate or price for a server model, GPU or C++.
- Unit row fields: `unit, phase, kind, model, needs, expected_M, limit_M, skills, lane, owns, tests{crate,file,ids,ids_source}, basis`. Example `md-x-server-pg`: needs md-server-api, expected 7 M, limit 15 M, basis r57-0173, 5 tests `#[ignore]`-gated on `MD_PG_URL`, builder quotes the `--include-ignored` run.
- Build mechanics: cargo `--offline --locked` after the single D1 fetch; lockfile written only by md-skeleton; targets outside repo and OneDrive (`C:\my-driver-work\target-<unit>`); cargo through kit-queue (4 slots); ≤ 20 helpers; Rust width 8, md-server units width 2; landing = `tools\landing-check.mjs` (clippy `-D warnings` + `cargo test`). Price: Sonnet builder E 4 M / limit 10 M; contract/core E 6 / limit 12; plan ~311 M, cap proposed 350 M, meter stop 95 %; no measured Sonnet Rust-builder record (BUILD-PLAN:6). D2 = Docker + postgres:17, started by the user (ORCH:218, :226: sessions never start infrastructure).

## 2. Domain study (official docs, fetched 2026-12-10)

**llama.cpp server** (github ggml-org/llama.cpp `tools/server/README.md`, `docs/multimodal.md`; README read verbatim to ~80 K of 145 K chars, rest model-summarised)
- Memory: `-ngl` default `auto`; `-c` 0 = from model; `-np` default -1 = auto; `-kvu` unified KV buffer shared across slots (default on when slots auto); `-ctk/-ctv` KV quant (f16 default, q8_0, q4_0 …); `-fa auto`; `-lm/--load-mode` (mmap|mlock|dio …) replaces `--no-mmap/--mlock`; **`--fit on` by default** adjusts unset args to fit device memory, margin `-fitt` 1024 MiB/device, min ctx `-fitc` 4096 → explicit `-ngl`, `-c`, `-np` are needed for a deterministic budget beside another GPU process.
- Vision: `--mmproj`, mmproj offload on by default (`--no-mmproj-offload`), `--image-min-tokens/--image-max-tokens` (dynamic-resolution models), `--mtmd-batch-max-tokens` 1024; image via `image_url` as base64 data URI, URL, or local path (`--media-path`). Listed families: Gemma 3 and **Gemma 4 (E2B, E4B, 26B-A4B, 31B)**, Qwen2/2.5-VL, Qwen2.5/3-Omni, SmolVLM(2), InternVL, Pixtral, Mistral Small 3.1, Llama 4 Scout, Moondream2. **Qwen3-VL not in the pre-quantised list** (only Qwen3-VL-Reranker named) → plan's Qwen3-VL-4B candidate needs checking.
- Supervision: `/health` public, 503 `"Loading model"` while loading, 200 `{"status":"ok"}` ready; `/metrics` with `--metrics` (Prometheus); `/slots` default on; `-to` read/write timeout default 3600 s; `--api-key`/`--api-key-file`; `--sleep-idle-seconds` (default off).
- Router mode: dynamic load/unload, `--models-dir/--models-preset`, `--models-max` (default 4, LRU unload), `--models-memory-margin` MiB kept free, `POST /models/load|unload`.
- Structured output: `json_schema`/`grammar` on `/completion`; `response_format` json_schema on chat completions.

**ONNX Runtime CUDA EP** (onnxruntime.ai CUDA EP page, memory and threading pages, C API, high-level design; CUDA page tail ~9 K chars summarised)
- Versions: ORT 1.27-1.30 default builds = CUDA 13.0 + cuDNN 9; separate CUDA 12.8 packages "require CUDA 12.8 or newer"; 1.21-1.26 = CUDA 12.8 + cuDNN 9. cuDNN 8 and 9 builds not interchangeable. Native Windows: put onnxruntime.dll beside the app, "Do not modify the system %path%".
- `gpu_mem_limit` = "size limit of the device memory arena … total device memory usage may be higher" (cuDNN workspace etc. outside it). `arena_extend_strategy` kNextPowerOfTwo default; kSameAsRequested for known usage. `cudnn_conv_use_max_workspace` default 1 since 1.14 "may increase peak memory … a few GBs"; 0 clamps workspace to 32 MB. `cudnn_conv_algo_search` EXHAUSTIVE default (HEURISTIC/DEFAULT cheaper). Arena does not shrink unless a shrinkage RunOption is set (key string not found on the pages read). Arena config via `CreateArenaCfgV2`; shared env allocators via `CreateAndRegisterAllocator` + `session.use_env_allocators=1` (CUDA applicability not stated).
- Threads: `Run()` may be called from multiple threads on one session — except with CUDA Graphs (which also need fixed shapes + IOBinding; OCR with variable image sizes rules them out). intra_op default = physical cores.
- Blackwell / sm_120 / RTX 50: **not stated** on any ORT page read.

**PostgreSQL** (docs "current", v19 at fetch; SELECT page partly summarised)
- SKIP LOCKED: "inconsistent view … not suitable for general purpose work", fit for "queue-like table"; LIMIT stops locking once satisfied; ORDER BY + locking at READ COMMITTED "might return rows out of order". FOR NO KEY UPDATE is the weaker mode a non-key UPDATE takes.
- NOTIFY: delivered only on commit; identical payloads in one tx folded; commit order; payload < 8000 bytes; queue 8 GB, full → NOTIFY fails at commit; a listener in a long transaction blocks cleanup; `pg_notification_queue_usage()`; delivered only to sessions that already LISTENed → a wake-up hint, never the record; the table stays the truth.
- LISTEN takes effect at commit; notifications delivered only between transactions; run LISTEN, then read state in a new tx.
- Advisory locks: session-level survive rollback, transaction-level auto-release; `pg_advisory_lock … LIMIT` can leave dangling locks.

**Windows / WSL2** (Microsoft Learn)
- Job objects: `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` terminates all processes when the last job handle closes (a parent crash closes it — inference); children of CreateProcess join the job by default; nested jobs (Win 8+); `JOB_MEMORY`/`PROCESS_MEMORY` cap committed RAM (not VRAM); breakaway needs explicit flags.
- Service failure actions: failure = exit without reporting SERVICE_STOPPED; Nth failure → action N, last action repeats; `dwResetPeriod` seconds; SC_ACTION restart delay page not fetched.
- `.wslconfig`: memory default 50 % of Windows RAM (≈15.5 GB of 31 GB), swap 25 %, processors all, `vmIdleTimeout` 60000 ms (VM shut down when idle, Win 11), autoMemoryReclaim dropCache, networkingMode NAT default / `mirrored` (Win 11 22H2+). WSL GPU: install the Windows driver only; one GPU at a time.
- CUDA on WSL (NVIDIA guide v13.5, 2026-12-03): GeForce/RTX in WDDM only; no full managed memory; "Concurrent CPU/GPU access is not supported"; pinned memory limited (no number); nvidia-smi limited — GPU utilisation and active compute process queries not supported; "must not install any NVIDIA Linux GPU driver within WSL".

## 3. Not found / open
- NVIDIA CUDA Sysmem Fallback policy page (nvidia.custhelp a_id 5490): HTTP 403. Whether VRAM overflow on native Windows silently spills to system RAM (slow) and how to set "Prefer No Sysmem Fallback" per process: **not read** (known from general knowledge only, unverified here).
- NVML per-process GPU memory under WDDM: page 404; unread. In WSL per-process queries are unsupported (read).
- sm_120 / Blackwell support statement for ONNX Runtime and llama.cpp CUDA builds: not found on the pages read (the same gap P57 had).
- Qwen3-VL in llama.cpp: absent from the multimodal page's list.
- Windows service restart delay (SC_ACTION) and SERVICE_FAILURE_ACTIONS_FLAG pages: not fetched.
- No book read this turn; official docs only. PaddleOCR PP-OCRv5 ONNX deployment docs not read this turn.

## 4. Points to carry into the task (learning, not decisions)
1. Two GPU processes share 12 GB with no runtime arbiter: llama-server's default `--fit on` sizes itself to free memory at start, and ORT's arena grows and never shrinks by default, so start order decides who fits. A budget needs explicit `-ngl/-c/-np/-ctk` and ORT `gpu_mem_limit` + `cudnn_conv_use_max_workspace=0` or HEURISTIC search, measured on the 5070.
2. On native Windows the driver may spill VRAM to RAM instead of failing (unverified here) → silent slowness rather than OOM; a check must measure latency, not only success.
3. WSL2 brings limits (no per-process GPU memory query, idle VM shutdown, half the RAM by default, NAT) that native Windows avoids; Job Objects give kill-on-close supervision natively.
4. Queue: `ai_jobs` with SKIP LOCKED is the documented pattern; NOTIFY only as a wake-up hint; the retry/dead-letter contradiction in the plan needs one rule.
5. Build: BUILD-PLAN has no lane, download item, landing check or price for C++/model/GPU units; the landing check runs cargo only. The project's own unit row format (needs/owns/tests/basis) is the template for any new AI units; GPU tests would be `#[ignore]`-gated like `MD_PG_URL`.

LEARNED 2026-12-10 04:39 +0500 (learning turn). Task turn below.

---
# Task turn (orchestrator message, 2026-12-10): rulings, wave-1 rows, open items

Inputs read through helpers (this turn): `.harness/units/P59-read-wave1.md` (LOCAL-AI-PLAN in full, MODULE-MAP/ARCHITECTURE ranges, build-plan owns/needs, P55/P58 files), `.harness/units/P59-read-rulings.md` (DEFINITION §1.2 format, superseded candidates, BUILD-PLAN layout, basis records). Own one-command checks: DEFINITION:354-356 (FACE-04/05/06), FACE-CHECKS.md:67-73, HOME-HOSTING.md:9-63, `crates/md-wire/src/pg_migrations.rs`, Cargo.lock (417 packages; `reqwest`, `hyper`, `hyper-util`, `base64` present; `lopdf`, `rxing` absent).

## T1. Facts that shape the rows
- md-server is Unix-only (`tokio::signal::unix`, HOME-HOSTING.md:9) and runs in the WSL2 Ubuntu distro `mydriver-prod` under systemd, with PostgreSQL 17, md-storage and cloudflared, everything on 127.0.0.1, NAT networking kept (HOME-HOSTING.md:16, :63). → md-ai in the same distro reaches md-server on loopback; a native-Windows md-ai would need a listener on a non-loopback interface (the WSL NAT host address).
- CUDA on WSL (NVIDIA guide, read in the learning turn): GeForce in WDDM supported; Windows driver only; nvidia-smi cannot show per-process memory or utilisation in WSL; pinned memory limited. `.wslconfig` defaults: 50 % RAM (≈15.5 GB), swap 25 %.
- No unit owns anything AI today; `ai_jobs`, `md-ai`, `md-docread` have no hits in code (P59-read-wave1 §2). Migration ranges in `crates/md-wire/src/pg_migrations.rs`: 1000-5999 taken; 6000-6999 free.
- The plan's retry text contradicts itself ("One retry", LOCAL-AI-PLAN:181 vs "Dead-letter after 3 attempts", :183). Fixed in the contract below as: at most 2 attempts (one retry, idempotent reads only), then `dead`. The plan's owner should align :183.
- MODULE-MAP:22 "No LiteRT, ONNX Runtime or other native ML code in the host build" still holds: md-ai is a separate C++ process outside the cargo workspace.
- The face embedding is "MobileFaceNet-class … exact model chosen in the build, after a licence check" (FACE-CHECKS.md:67-70); LOCAL-AI-PLAN:114 "popular face weights are non-commercial". No licensed model is named anywhere.

## T2. Contracts fixed in advance (producer → consumers)
C-1 **Job kinds** (strings, `md-wire::ai::JobKind`): `ocr.fuel_pump`, `ocr.odometer`, `ocr.fuel_receipt`, `ocr.payout_screenshot`, `doc.payout_pdf` (no GPU: md-docread), `ocr.nic_front`, `ocr.nic_back`, `ocr.licence_front`, `ocr.licence_back`; held: `face.enrol`, `face.verify`. Priority (smallint): 0 interactive pre-fill, 1 owner verify, 2 enrolment, 3 nightly (wave 2). Lowest shed first.
C-2 **`ai_jobs`** (migration 6000, area `md-ai`, range 6000-6999): `id uuid pk`, `household_id` (RLS: ENABLE+FORCE, policy `household_isolation`, as md-x-server-pg), `kind text`, `content_id text` (content hash = idempotency key; unique `(household_id, kind, content_id)`), `priority smallint`, `deadline timestamptz`, `state text` in (`queued`,`running`,`done`,`no_proposal`,`dead`), `attempts smallint` (≤ 2), `result jsonb` (parsed fields only, never raw OCR text), `created_at`, `updated_at`. Migration 6001 `ai_proposals`: `job_id`, `field`, `proposed`, `confidence real`, `typed`, `outcome` in (`shadow`,`accepted`,`edited`,`rejected`). 6002 reserved for face templates (held). Dequeue `FOR UPDATE SKIP LOCKED … LIMIT n`; a job past its deadline is set `no_proposal` at dequeue; NOTIFY not used (the table is the truth).
C-3 **md-ai HTTP** (C++ → Rust), bound to `127.0.0.1:${MD_AI_PORT:-19100}`: `GET /live` → 200 `{"status":"live"}`, never touches the GPU. `GET /ready` → 200 `{"status":"ready","models":[{"name","sha256"}]}` after a test inference under its timeout, else 503 `{"error":{"code":503,"message":"loading"}}`. `POST /v1/ocr`, header `X-Deadline-Ms`, body `{"job_id":"<opaque>","kind":"<C-1>","image_b64":"<jpeg|png>"}` → 200 `{"job_id","models":[{"name","sha256"}],"lines":[{"text","confidence","box":[[x,y],[x,y],[x,y],[x,y]]}],"elapsed_ms"}`. Errors: 400 bad image, 413 over 8 MB, 503 not ready, 504 deadline passed; body `{"error":{"code","message"}}`. md-ai returns text lines only; field extraction is Rust (md-readers). Stateless; no user ids; never writes PostgreSQL. Face routes (`/v1/face/enrol|verify`) held with the face rows.
C-4 **Schemas and fixtures**: `contracts/ai/ocr-v1.schema.json` and `contracts/ai/fixtures/*.json` (one recorded request/response pair per C-1 kind and per error code). The C++ smoke test and the Rust fake md-ai both read these files; neither side edits them.
C-5 **Phone-facing**: the media upload response (`POST /v1/households/{id}/media`) gains an optional `proposal` `{job_id, state, fields:[{name, value, confidence}]}`, present only when the job finished within 3 s; otherwise the proposal arrives with the next sync poll. The form is never locked.
C-6 **Config**: md-server `MD_AI_URL` (default `http://127.0.0.1:19100`), `MD_AI_STOP=1` (every job → `no_proposal`, no restart); md-ai `MD_AI_MODELS_DIR`, `MD_AI_GPU_MEM_LIMIT_MB` (ORT `gpu_mem_limit`, arena only), with `cudnn_conv_use_max_workspace=0`, `cudnn_conv_algo_search=HEURISTIC`, `arena_extend_strategy=kSameAsRequested`.
C-7 **Workers**: tokio semaphores OCR 4, face 2; breaker opens after 5 consecutive failures for 60 s (jobs → `no_proposal`); md-server polls `/ready` and enqueues only when ready, else `no_proposal`; md-server starts and serves without md-ai.

## T3. Wave AI-1 unit table (Sonnet builders; E and limit from BUILD-PLAN §6 basis: builder 4/10 M, contract/core 6/12 M, build-invariant like md-x-server-pg 7/15 M, all `r57-0173`; run (judged) 1.4 M from hc1-0110 with the run fence 2.6 M, ORCH §5)

| # | Unit | Kind, lane | Needs | Owns | One check | E / limit M | Gate |
|---|---|---|---|---|---|---|---|
| 1 | `md-ai-contract` | build, ai | landed `build` tip | `crates/md-wire/src/ai.rs` (+1 `pub mod ai;` line in md-wire lib.rs); one `md-ai` 6000-6999 block in `pg_migrations.rs`; the `proposal` field in md-wire's media upload response type (own block); `contracts/ai/**` | `crates/md-wire/tests/it/ai_contract.rs`: ai_contract_inv_001-004 (every fixture parses with deny_unknown_fields; kind strings round-trip; ranges disjoint; response without `proposal` still parses) | 6 / 12 | none |
| 2 | `md-ai-svc` | build, ai | 1 | `cpp/md-ai/**` (CMake, C++17, ORT C++ CUDA EP, PP-OCRv5 server det+rec, C-3 routes) | in the test WSL distro: `cmake --build` + `ctest`: fixed image → response matches the C-4 fixture shape; `/live` with no GPU; `/ready` 503 until loaded; 504 past deadline | 6 / 12 | D7, D8 |
| 3 | `md-ai-jobs` | build-invariant, ai | 1 | `crates/md-ai-jobs/**` (migrations 6000-6001, queue, workers, breaker, stop switch, readiness poll, HTTP client on `reqwest`, fake md-ai replaying C-4) | `crates/md-ai-jobs/tests/it/ai_jobs.rs`: ai_jobs_inv_001-008 (idempotent enqueue; two workers never take one job; deadline drop; priority and shedding; one retry then `dead`; breaker; stop switch; not-ready → `no_proposal`); PostgreSQL tests `#[ignore]` on `MD_PG_URL`, run quoted | 7 / 15 | none |
| 4 | `md-docread` | build, ai | 1 | `crates/md-docread/**` (`PdfText` via `lopdf`, QR via `rxing`) | docread_inv_001-003 (text layer read; QR decoded; malformed PDF refused without panic) | 4 / 10 | D9 |
| 5 | `md-readers-rules` | build, ai | 1 | `crates/md-readers/**` (pure functions: P1 pump/odometer parse and checks, P2 payout parsers and rules, P3 NIC/licence rules, shadow record type) | readers_inv_001-008 (litres×price≈amount; odometer ≥ last; litres ≤ tank; receipt = pump amount; payout amount/date/reference/duplicate; NIC 5-7-1 and card = licence; expiry in future; shadow record holds no raw text) | 4 / 10 | none |
| 6 | `md-x-ai-wire` | build, top | 3, 4, 5 | `crates/md-server/src/x_ai.rs` (new); own blocks in `routes.rs` (media upload: enqueue, ≤ 3 s wait, C-5), `main.rs` (C-6, worker start), `metrics.rs` (queue depth, time in queue, per-kind latency, fallback rate, accepted/edited/rejected) | `crates/md-server/tests/it/x_ai.rs`: x_ai_inv_001-005 with the fake (proposal within 3 s; slow → none, then via sync; md-ai down → server unaffected; owner-verify mismatch → one flag; stop switch) | 6 / 12 | via 4 (D9) |
| 7 | `md-ai-ops` | build, ai | 2 | `ops/ai/**` (`models.lock`: file, URL, SHA-256, licence; fetch script refusing a hash mismatch; systemd `md-ai.service` with `Restart=on-failure`, backoff, start-limit cap), `docs/ops/LOCAL-AI.md` | in the test distro: `systemd-analyze verify md-ai.service`; fetch script dry run refuses a wrong hash | 4 / 10 | D7, D8 |
| 8 | `md-ai-bench` | run (judged), ai | 2, 6, 7 | `ops/ai/bench/**`; result `.harness/units/md-ai-bench.md` | on the 5070: per-kind latency p50/p95, total GPU memory peak (nvidia-smi totals: per-process not available in WSL), host RAM; the quality bar later from shadow labels | 1.4 / 2.6 | D7, D8 |
| 9 | `md-face-svc` | build, ai | 2 | `cpp/md-ai/src/face/**`, face tests | ctest: enrol → template; verify same person passes, different fails on fixtures | 4 / 10 | face licence, D10 |
| 10 | `md-x-face-wire` | build, top | 3, 9 | `crates/md-server/src/x_face.rs`, migration 6002 (templates), UR-4 deletion kept | x_face_inv_001-003 | 4 / 10 | face licence |
| 11 | `md-face-burst` | build, android | 1, 10 | phone capture and signed upload of bursts (OA-12) | Android unit test | 4 / 10 | face licence, D3 |

- Order: 1 → {2, 3, 4, 5} in parallel → 6 → 7 → 8. Face rows 9-11 held. Width: within WIDTHS (≤ 8 builders; md-server units 2).
- Repair reserve: 2 units × 4 / 10 M.
- Sums: rows 1-8 E 38.4 M (limits 83.6 M); face rows 12 M (30 M); repairs 8 M (20 M). Wave AI-1 without face E 46.4 M; with face 58.4 M. No measured Sonnet C++ builder record exists; rows 2 and 9 use the Rust builder basis.
- Existing rows: `md-face-litert` gets `"retired"` (UR-30: phones carry no models; not built); `md-x-size` re-pointed to "no ML runtime in the APK"; D4 (LiteRT) is not fetched.
- The C++ row's check is cmake/ctest run by its builder through kit-queue and quoted in its hand-back; `tools/landing-check.mjs` runs cargo only and is unchanged (open item O-5).

## T4. Open items for the user (yes/no on the recommended answer)
- O-1 **Face model licence.** No face-embedding model with a licence for commercial server use is named; popular weights are non-commercial. Recommended: build OCR wave 1 now; hold rows 9-11 until a named model's licence is confirmed for server use. **Yes?**
- O-2 **Where md-ai runs.** Recommended: in the WSL2 distro beside md-server, under systemd, on 127.0.0.1 (md-server is Unix-only and already there; no listener off loopback; same ops scripts). Cost: no per-process GPU memory in nvidia-smi, WSL limits on pinned memory. **Yes?**
- O-3 **Downloads D7 (toolchain):** CMake and a C++17 compiler in the distro, the CUDA toolkit for WSL-Ubuntu (12.8+ or 13.x; no Linux driver), cuDNN 9, the ONNX Runtime Linux GPU C++ release matching them. **Yes?**
- O-4 **Downloads D8 (models):** PP-OCRv5 server det + rec (Apache-2.0) as ONNX from the publisher's official repository, pinned by SHA-256 in `ops/ai/models.lock`; if no official ONNX is published, a one-time export with paddle2onnx (needs Python and PaddlePaddle). D9: Rust crates `lopdf` (MIT) and `rxing` (licence checked at the OK) plus one lockfile update outside md-skeleton. D10 face weights wait for O-1. **Yes to D8 and D9?**
- O-5 **C++ check outside the landing check.** Recommended: the C++ row's cmake/ctest run is its one check, quoted in the hand-back; no change to `tools/landing-check.mjs` now. **Yes?**

## T5. Edits made (from .harness/units/P59-edits.md, line numbers after editing)
### P59-edits

#### Edits (line numbers after editing)
docs/product/DEFINITION.md:57 — UR-1 to UR-8: the user's words of 2026-12-05 ~17:00, quot
docs/product/DEFINITION.md:90 — | UR-30 | All AI runs on the user's PC (RTX 5070, 12 GB);
docs/product/DEFINITION.md:91 — | UR-31 | One APK for both roles: the owner and the drive
docs/product/DEFINITION.md:107 — UR-30 note appended (| OA-7 | ADR)
docs/product/DEFINITION.md:151 — UR-30 note appended (| D-32 | How)
docs/product/DEFINITION.md:329 — UR-30 note appended (| FUEL-020 |)
docs/product/DEFINITION.md:356 — UR-30 note appended (| FACE-04 | )
docs/product/DEFINITION.md:357 — UR-30 note appended (| FACE-05 | )
docs/product/DEFINITION.md:470 — UR-30 note appended (| PAY-045 | )
docs/product/DEFINITION.md:519 — UR-30 note appended (| PRV-014 | )
docs/product/DEFINITION.md:706 — UR-30 note appended (- No on-devi)
docs/product/DEFINITION.md — numbering note (:93) names no last UR number; left unchanged
docs/plan/BUILD-PLAN.md:46 — | AI-1 | `md-ai-contract`, then `md-ai-svc`, `m
docs/plan/BUILD-PLAN.md:63 — **Totals:** 4 contract + 33 wave-3 + 3 wave-4 +
docs/plan/BUILD-PLAN.md:72 — - Lanes: `contract` (4), `domain` (25), `adapte
docs/plan/BUILD-PLAN.md:74 — ### Wave AI-1, local AI on the user's PC (UR-30
docs/plan/BUILD-PLAN.md:135 — | Wave AI-1 units (P59) | 8 + 3 held | 38.4 M 
docs/plan/BUILD-PLAN.md:136 — | AI-1 repairs | 2 | 8 M | 20 M |
docs/plan/BUILD-PLAN.md:140 — The 350 M cap proposal below predates wave AI-
docs/plan/BUILD-PLAN.md:161 — | D4 | LiteRT C API prebuilt for Android, with
docs/plan/BUILD-PLAN.md:164 — | D7 | C++ toolchain in the WSL distro: CMake,
docs/plan/BUILD-PLAN.md:165 — | D8 | PP-OCRv5 server det + rec ONNX, Apache-
docs/plan/BUILD-PLAN.md:166 — | D9 | Rust crates `lopdf` and `rxing` plus on
docs/plan/BUILD-PLAN.md:167 — | D10 | Face weights, after the licence is con
.harness/build-plan/md-ai-contract.json:1 — new row
.harness/build-plan/md-ai-svc.json:1 — new row
.harness/build-plan/md-ai-jobs.json:1 — new row
.harness/build-plan/md-docread.json:1 — new row
.harness/build-plan/md-readers-rules.json:1 — new row
.harness/build-plan/md-x-ai-wire.json:1 — new row
.harness/build-plan/md-ai-ops.json:1 — new row
.harness/build-plan/md-ai-bench.json:1 — new row
.harness/build-plan/md-face-svc.json:1 — new row
.harness/build-plan/md-x-face-wire.json:1 — new row
.harness/build-plan/md-face-burst.json:1 — new row
.harness/build-plan/md-face-litert.json — retired field added
.harness/build-plan/md-x-size.json — repointed field added

#### (i) JSON parse
OK md-ai-contract.json
OK md-ai-svc.json
OK md-ai-jobs.json
OK md-docread.json
OK md-readers-rules.json
OK md-x-ai-wire.json
OK md-ai-ops.json
OK md-ai-bench.json
OK md-face-svc.json
OK md-x-face-wire.json
OK md-face-burst.json
OK md-face-litert.json
OK md-x-size.json

#### (ii) grep UR-3[01]
57:UR-1 to UR-8: the user's words of 2026-12-05 ~17:00, quoted in `archive\docs\product\work\P08\decisions.md:
90:| UR-30 | All AI runs on the user's PC (RTX 5070, 12 GB); the phones carry no models: LOCAL-AI-PLAN §6 acc
91:| UR-31 | One APK for both roles: the owner and the driver choose their role on first start. The APK is shr
107:| OA-7 | ADR-006 (money movement): MNY-01 to MNY-09 are R1 and MNY-10 later; its proposals X3-1 (pay instr
151:| D-32 | How smart the watchdog is in R1 (UR-23) | deterministic rules plus each driver's own baselines in
329:| FUEL-020 | The core reads the pump display, receipt and odometer by on-device OCR. **UR-30 (2026-12-10):
356:| FACE-04 | Face detection and landmarks run on the phone with BlazeFace short-range and Face Landmarker o
357:| FACE-05 | Matching is 1:1 on the phone with one quantised MobileFaceNet-class embedding (<= 5 MB), cosin
470:| PAY-045 | Receipt reading: amount and date pre-filled from the receipt by on-device OCR shared with FUEL
519:| PRV-014 | Face matching runs on the device only, under separate explicit consent, with a non-biometric f
706:- No on-device OCR of pumps or receipts, accelerometer cross-check, OSNMA, second time anchor, face-model 

#### (iii) git diff --stat
warning: in the working copy of 'docs/plan/BUILD-PLAN.md', CRLF will be replaced by LF the next time Git touches it
warning: in the working copy of 'docs/product/DEFINITION.md', CRLF will be replaced by LF the next time Git touches it
 .harness/build-plan/md-face-litert.json |  3 ++-
 .harness/build-plan/md-x-size.json      |  3 ++-
 docs/plan/BUILD-PLAN.md                 | 39 ++++++++++++++++++++++++++++++---
 docs/product/DEFINITION.md              | 20 +++++++++--------
 4 files changed, 51 insertions(+), 14 deletions(-)

- .harness/build-plan/md-x-size.json — needs: md-face-litert removed (retired by UR-30); now ["md-x-android-lib"] (P59 own edit)
- Builder departures accepted: ai lane is 8 rows, 1 held (T3 brief said 9/3: my error); test file names and ids for C++/ops/android rows chosen by the builder; md-ai-contract needs [].
- Not touched: any P55 or P58 file; .harness/landings.jsonl was already modified before this session.

DONE 2026-12-10 04:48 +0500
