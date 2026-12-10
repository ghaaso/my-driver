# Local AI plan: AI on the hosting PC, light phones

Session P57b (kind analyse, Opus high), 2026-12-10. The plan follows from the learning record `docs\learning\P57-learning-record.md` (R-ids below refer to it). Inputs were read through Sonnet helpers: `.harness\units\P57b-read-definition.md` (DEFINITION extract) and `.harness\units\P57b-read-edge-phone.md` (EDGE-AI-SOLUTIONS extract). `.harness\units\P56-phone-requirements.md` was not on disk when this was written, so the floor phone here is EDGE-AI-SOLUTIONS' own (Go-class, 1-2 GB RAM, armeabi-v7a, base install under 40 MB, PSS under 90 MB; E:23). When P56 lands, its figures replace these.

Status: a plan. Nothing is built. Every latency and VRAM figure marked *est.* is an estimate from the record's sources and must be measured on the 5070 before a pipeline leaves shadow mode.

## 0. The user's words (they outrank this plan)

- ~03:00: "since im hosting on my pc and it has a 5070 12gb we can explore options of local llm models for this app, pipelines that would make the user workflow easier etc while keeping the app fast ... plus we'll be doing this in either c++ for the ai/ml part and rust for the rest of the backend so work accordingly".
- ~03:05 (items 7-9): no external AI APIs. Lighter models in pipelines that match a bigger model's quality. Lowering the user's load is a plus.
- ~03:20: "it has to be light on the user's phone so that if the user has a cheap phone, the driver or the owner, either one, the app still works good perfectly and it doesn't require too much phone resource to actually use the app properly."

**Rulings this plan reopens (need the user's yes, section 6):**
- D-32 / EDGE D5 "no model on our small server": the hosting PC with its GPU now replaces "small server" for AI.
- DEFINITION §5 "no OCR" (:704), with FUEL-020 and PAY-045 marked "later": reading moves into R1 as drafts, never as automatic entries.

**Rulings kept:**
- No microphone and no voice (§5 :703, :408).
- No driver free text.
- No learned watchdog in R1 (:710).
- Every flag goes to the employer; nothing is deducted automatically (UR-10).
- Face-check photos are deleted 30 days after the flag closes (UR-4).
- No third-party cloud API (A7, :701).

## 1. Principles (from what proven products do, record §7-9)

1. **Narrow pipelines, not one big model.** Code parses first (PDF text layer, QR, known layouts, regex). A small specialist model reads the photo. Rules check the result. A larger model is a fallback only for the low-confidence tail, and a person confirms every money field (Expensify, Motive, Dext, Ramp, Apple; R57-R64).
2. **AI never blocks a user.** Every form saves typed, as today. A proposal appears when ready, and the user confirms it with one tap or edits it. If a read is late, wrong or failed, it gives no proposal (EDGE rule E:343 kept: "no mode is worse than today's typed form").
3. **Off → shadow → pre-fill.** Each field runs in shadow first: the model reads and the result is logged, never shown. The typed value is the label, so shadow mode builds the evaluation set for free. Pre-fill turns on per field only when the measured bar is met (section 2). This is PAIR's "increase automation as trust grows" (R65).
4. **Model output is untrusted input** (R31, R32). It only fills typed schema fields, is validated by code, and never triggers an action.
5. **Phones carry no models.** All reading and face matching moves to the PC (section 3).

## 2. Pipelines, ranked by user load removed

The ranking weighs how often the step happens, how many taps or how much checking it removes, and who is relieved (the owner's checking time counts as much as the driver's typing).

### P1. Fuel and odometer reader (driver typing + owner checking) — first

- **Today:**
  - The driver types litres, amount and odometer, picks the fuel type, and takes the odometer, pump-display and receipt photos (FUEL-001 :308).
  - Odometer photos are also taken at shift start and end (FUEL-003 :310).
  - That is about 4 typed fields and 3 photos per fuel event, plus 2 odometer readings per shift. *Est.:* 40-70 s of typing per event on a cheap phone.
  - The owner checks fuel claims against the photos by eye (flags :320).
- **Pipeline (on the PC):**
  1. Phone: the classical photo-quality gate (blur, dark, glare, frame, perceptual hash) stays on the phone because it is pure code and avoids a retake after upload (E:66). Photos upload through the existing `POST /v1/households/{id}/media`.
  2. Rust md-server: content hash and duplicate refusal (D-41, existing). It enqueues an `ai_job` (section 4).
  3. C++ `md-ai`: text detection and recognition with PaddleOCR **PP-OCRv5 server det + rec** (Apache-2.0), exported to ONNX and run on **ONNX Runtime C++ with the CUDA EP** (R11). The server models are used, not the mobile ones, because the GPU makes size irrelevant.
  4. Rust rules:
     - Digits-only parse per photo kind (pump display: litres, price, amount; odometer: integer km).
     - Checks: litres × price ≈ amount within rounding; litres ≤ tank capacity (:311); odometer ≥ last reading (FUEL-003) and the distance since last fill is plausible; receipt amount = pump amount.
  5. Low-confidence or rule-failing reads go to the VLM fallback (P1b, wave 2): **Gemma 4 E4B** (Apache-2.0, image input) or **Qwen3-VL-4B** (whichever wins the bench), GGUF Q4_K_M with mmproj in q8, on **llama-server** (llama.cpp, C++). The output is constrained by a JSON schema, and the format is still described in the prompt (R05). The same rules re-check it.
  6. The proposal is returned.
- **Two modes:**
  - **Driver pre-fill.** The fields fill in, and the driver taps Confirm or edits. Offline, the driver types as today.
  - **Owner verify.** After the driver saves, a mismatch between typed values and photos raises one flag to the owner. Verify mode needs no pre-fill accuracy bar to be useful and runs from day one in shadow. It is the bigger owner-load win: the owner stops checking photos by eye.
- **VRAM / RAM:** OCR models about 0.5-1 GB VRAM with the ORT arena (*est.*); host RAM about 1 GB. The VLM fallback is shared with P4 (section 5).
- **Latency, and how the app stays fast:**
  - The upload response waits at most 3 s for the OCR result (*est.* OCR at 0.1-0.5 s per photo on the GPU).
  - Past 3 s, the proposal arrives with the next sync poll. The form is never locked.
  - The VLM fallback is always asynchronous (*est.* 2-6 s), so its result lands in the next poll or as a verify flag.
- **Quality bar:** EDGE's targets (E:229, E:298, E:322, E:204), re-measured on the PC.
  - At most 0.5 % wrong among pre-filled money and odometer fields.
  - Pre-fill per field only at coverage ≥ 50 %.
  - Go/no-go on at least 300 labelled photos per kind; 1,000 for confidence thresholds.
  - Labels are the typed values gathered in shadow mode, plus a hand-checked 10 % sample (R44).
  - Report the pass rate per field and the fallback rate.
- **Risks:**
  - A wrong amount accepted on trust: a person confirms, the rules cross-check, and confidence is not shown as a percentage (R65).
  - A doctored photo: the perceptual hash and duplicate refusal already exist; verify mode raises a flag but never deducts (UR-10).
  - Prompt injection via receipt text: only in the VLM tail; its output is schema fields only, checked by code.
  - Privacy: photos are already stored on the server (OA-9), and OCR adds no new data.

### P2. Payout receipt reader (owner typing) — first

- **Today:** for each bank, Raast or wallet payment, the owner types the amount and date and attaches the receipt screenshot or PDF (PAY-032 :455). The driver then confirms it in a handshake. Payments happen several times a month per driver (pay runs, advances, instalments).
- **Pipeline:**
  1. Rust (`md-docread`, planned in E:87-88): the PDF text layer via `lopdf` and QR via `rxing`. No model is needed when they hit.
  2. C++ `md-ai`: PP-OCRv5 (as P1) on screenshots.
  3. Rust template parsers per wallet or bank app, for the layouts seen most often (Expensify's pattern).
  4. A small LLM field tagger for unknown layouts (wave 2, the same resident model as P1b), constrained to `{amount, date, reference, sender, receiver}`.
  5. Rust rules: the amount matches the pay-run line or advance, the date falls in the period, the reference is unique, and the hash is not a duplicate.
  6. The proposal is pre-filled. The owner confirms it, then the driver's handshake runs as today.
- **VRAM / RAM:** shared with P1.
- **Latency:** as P1. The PDF and QR paths take milliseconds in Rust.
- **Quality bar:** as P1 (money fields).
- **Risks:** as P1. Also, the receipt text names third parties (account holder names), so OCR text is not logged beyond the job's lifetime.

### P3. Onboarding document reader (driver typing, once per driver) — first, cheap add-on

- **Today:** the driver types the 13-digit NIC, the licence number and the expiry date, and takes front and back photos of each (PROF-001 :583). A typo stalls approval.
- **Pipeline:** PP-OCRv5 on the four photos, then Rust rules: NIC format 5-7-1 digits; the NIC on the licence matches the NIC card; the expiry is a valid future date (it feeds the licence reminder :585). The result is a pre-fill the driver confirms. Only the Latin and digit fields are needed; no Urdu script.
- **Load removed:** small, since it happens once per driver, but it removes the most error-prone typing at the first step.
- **Risks:** the NIC is personal data. It is already collected and stored (OA-10, UR-20). No new store; OCR text is discarded after the proposal.

### P4. Owner's daily digest in plain words (owner reading) — wave 2

- **Today:** the owner reads the needs-attention digest (:413), today/month views and watchdog tiers. Plain explanations are generated in English or Urdu (:412); today they are templates.
- **Pipeline:**
  1. Rust computes every fact deterministically (as today).
  2. It emits a JSON of facts with ids.
  3. A small LLM (the same resident Gemma 4 E4B / Qwen-class 4B, Q4_K_M) writes 3-5 short lines, constrained so that each line cites the fact ids it uses.
  4. Rust post-check: every number and name in the text must appear in the cited facts; otherwise the template text is used.
  5. It runs as a nightly batch at low priority, off the request path.
- **Load removed:** the owner reads 3-5 lines instead of scanning screens. The gain is moderate, which is why P4 ranks fourth.
- **Quality bar:** zero unsupported numbers (the post-check enforces it). Human pass/fail on 100 digests (R44). English first. Urdu only after an in-house Urdu set passes, since no model card states Urdu quality (record gap 1).
- **Risks:** an invented fact (the post-check blocks it). Prompt injection is near zero, because drivers have no free text (:408) and the facts come from our own database.

### P5. Face check on the PC — first, if the user agrees (section 3)

- **Today (planned, held):** on-device enrolment with 3-5 captures, random-action liveness and a 1:1 match on LiteRT CPU. The model bundle is about 15 MB, the target under 1 s on the phone (:354-356). A failed check is a flag to the employer, not a gate (UR-5).
- **Pipeline:**
  1. The phone captures a short burst of frames during a server-issued (or, offline, phone-generated) random action prompt. Each frame is signed with the device key (OA-12) and uploaded, or queued offline.
  2. C++ `md-ai` on ONNX Runtime CUDA: face detection and landmarks, a check that the action was performed, a passive presentation-attack model, then the embedding and a 1:1 match against the enrolment template.
  3. The same model families chosen in FACE-04/05 are used, with the same weights and licence. A larger server model only after a licence check, because popular face weights are non-commercial.
- **Latency:** *est.* under 0.5 s per check on the GPU. The verdict is asynchronous, which is acceptable because a failure is a flag, not a block.
- **Quality bar:** the existing targets FMR ≤ 1:10,000 and FRR ≤ 5 % (:355), calibrated on the launch crew (:365).
- **Risks:**
  - Biometric data on the PC. It already holds selfies (OA-10), and deletion per UR-4 is kept.
  - Replay of a recorded video: the server nonce and device-key signature cover it. Offline checks are weaker and are marked as such on the flag.
  - Late verdicts when offline.

### Not proposed

- **Voice notes and Urdu speech:** excluded by §5 (no microphone).
- **A learned watchdog:** excluded in R1 (:710). Map matching, trip detection, stops and driving events stay deterministic on the phone, as products do (record §7: rules plus gates, not models).
- **A semantic cache and a chat assistant:** no workflow needs them (R60: semantic caches return wrong answers on false matches).

## 3. Phones versus PC

**Moves to the PC:**
- All OCR readers: EDGE A1, A2 and A3.
- The Arabic-script reader.
- Face detection, liveness analysis and matching.

**Effect on the floor phone:**
- No LiteRT runtime and no model downloads: about 25 MB of reader models plus about 15 MB of face models are never fetched (E:257, E:543).
- No 60-120 MB extra peak memory while reading (E:258, E:326).
- No separate reader process (E:331).
- The armeabi-v7a runtime question (E:260) and the PP-OCR-to-TFLite blocker (E:161) both disappear.
- The held rows change:
  - `md-litert` is not built.
  - `md-x-readers` becomes a PC-side bench (section 5).
  - `md-x-size` is kept, now proving the base install without any ML runtime.

**Stays on the phone (offline use):**
- The GPS trail, trip and stop detection, geofences, map matching (HMM, pure Rust) and driving events from motion sensors.
- The photo-quality gate.
- Typed forms, the offline place index and offline pay projections (D-45).
- All of these are code, not models.

**Cost to the phone:**
- Upload bytes it already spends: fuel photos are uploaded anyway (OA-9).
- New uploads: face bursts of about 5 frames, *est.* 30-60 KB each after downscaling to 480 px.
- Polling for proposals rides the existing sync.
- Offline, proposals and face verdicts arrive after reconnecting; the user is never blocked.

**iPhone (owner only, A2):** nothing changes. The owner's payout reading also runs on the PC, so the Swift text-recognition shell (E:150) is not needed.

## 4. The C++ inference service and its boundary with Rust

**Shape.** Two separate processes, never a library linked into md-server. A CUDA crash, an out-of-memory abort or a driver reset must not take md-server down: FFI puts them in one crash domain, and a C++ exception across the boundary is undefined behaviour (R38-R40, R43 bulkhead).
1. **`md-ai`**: our C++17 service, built on ONNX Runtime C++ with the CUDA EP. It hosts the OCR and face models (and later, small classifiers).
   - It is a small HTTP server on `127.0.0.1` only.
   - Routes: `GET /live` (process up, never touches the GPU); `GET /ready` (models loaded and a test inference under its timeout); `POST /v1/ocr`, `POST /v1/face/verify`, `POST /v1/face/enrol`.
   - It is stateless. Requests carry the image bytes (or a content id it reads from md-storage read-only) and a deadline header.
   - It replies in JSON with per-field confidence and the model version.
2. **`llama-server`**: the upstream llama.cpp release, C++, unmodified. Used from wave 2 for the VLM fallback and the digest LLM.
   - It listens on `127.0.0.1` with `--api-key`, `--metrics` and `--jinja`.
   - Settings: `-np 2` slots, `-c 8192`, f16 KV (q4 KV hurts structured output, R04), `--sleep-idle-seconds` to free VRAM when idle.
   - Readiness comes from its `/health` (503 while loading). Backpressure comes from `/slots?fail_on_no_slot=1` (R01).
   - It runs no own C++ wrapper. An unmodified, maintained server is the proven path; an embedded binding (`llama-cpp-2`) has no stable API (R42).

**Boundary.** md-server (Rust) owns everything else: auth, household scoping, storage, retention, rules, flags and the user-visible state. The C++ side never sees user ids beyond an opaque job id, and never writes to PostgreSQL.

**Queueing (R27-R30, collect C-12/C-22):**
- A durable `ai_jobs` table in PostgreSQL holds the job id, kind, content hash (idempotency key), priority, deadline, state and attempts.
- A Rust worker pool takes jobs with `SELECT ... FOR UPDATE SKIP LOCKED`.
- Priorities: interactive pre-fill > verify > enrolment > nightly digest. The lowest are shed first.
- Bounded in-memory dispatch per model with a tokio `Semaphore`: OCR 4 in flight, face 2, LLM 2 (= slots).
- A job past its deadline is dropped on dequeue: the user already typed.
- One retry, at the worker layer only, with jittered backoff, and only for idempotent reads.
- A circuit breaker opens after 5 consecutive failures for 60 s; jobs then complete as "no proposal".
- Dead-letter after 3 attempts.

**GPU sharing (12 GB VRAM, *est.*, to be measured):**

| Resident | VRAM | When |
|---|---|---|
| PP-OCRv5 server det + rec (ORT CUDA) | 0.5-1.0 GB | always (wave 1) |
| Face det, landmarks, PAD, embedding | 0.3-0.5 GB | always (if P5) |
| 4B-class VLM/LLM Q4_K_M + mmproj q8 + KV 2×8K | 4.5-6 GB | wave 2; unloaded after idle |
| Windows desktop and the user's own work | 1.5-2.5 GB | always |
| **Total peak** | **about 7-10 GB of 12** | |

- Without the LLM, the AI uses under 1.5 GB.
- Settings: ORT `gpu_mem_limit` per session (note: it caps only the arena, R11), and llama-server `--fit` with a 1 GB margin.
- If the user's own GPU work needs the card, a stop switch in md-server (a config flag) sends every job to "no proposal" with no restart.

**Host RAM:** `md-ai` about 1-1.5 GB; llama-server about 1 GB plus the mmapped model in the file cache. That is about 3-6 GB in total next to md-server and PostgreSQL (2.3 GB at 100 households), within 31 GB.

**Start-up and failure:**
- md-server starts and serves without AI. It polls `/ready` and enqueues only when ready; otherwise jobs complete as "no proposal".
- A supervisor restarts `md-ai` and `llama-server` on failure with backoff: the same mechanism md-server uses on the host (systemd `Restart=on-failure` in WSL2, or the Windows Service Control Manager natively; to be fixed by the builder to match how md-server runs). Restarts are capped to avoid crash loops (R30).
- Every call has a deadline: OCR 2 s, face 2 s, VLM 15 s, digest 60 s.
- Metrics: queue depth, time in queue, per-kind latency, fallback rate, proposals accepted / edited / rejected (R45, R65).
- The degraded path ("no proposal") is exercised in tests (R30).

**Runtimes and platform:** CUDA 12.8+ or 13.x builds with an sm_120 (Blackwell, compute capability 12.0) target or PTX (R07, R02); ORT GPU package with cuDNN 9; llama.cpp built with `-DGGML_CUDA=ON`. Both run on Windows and in WSL2, where the Windows driver is the only driver (R06). Run both where md-server runs.

**Disk (C: has about 39 GB free):**

| Item | Size (*est.*) |
|---|---|
| ORT GPU runtime + CUDA/cuDNN libraries | 1.5-3 GB |
| PP-OCRv5 server det/rec ONNX + face models | 0.2-0.4 GB |
| llama.cpp build | 0.1 GB |
| 4B-class VLM GGUF Q4_K_M + mmproj | 3.5-5 GB |
| Evaluation sets and shadow logs (photos referenced, not copied) | < 0.5 GB |
| **Total** | **about 6-9 GB** |

- An 8B teacher for offline distillation (another 5-6 GB) is optional and wave 3. It is deleted after use if the disk is short.
- Model files are fetched once from the publishers' official repositories, checked by hash, and kept in one `models\` folder outside OneDrive.

## 5. Waves

**Wave 1 (build now if the user says yes; all on the PC; phones lose their model plans):**

| Row | What | Kind |
|---|---|---|
| `md-ai-svc` | C++ `md-ai` service: ORT CUDA, PP-OCRv5 server det + rec, `/live`, `/ready`, `/v1/ocr`; CMake build for sm_120; smoke test on a fixed image | build (Sonnet) |
| `md-ai-jobs` | Rust: `ai_jobs` table and migration, worker pool, priorities, deadlines, circuit breaker, a fake `md-ai` for tests (recorded responses, R01/C-25) | build (Sonnet) |
| `md-readers-rules` | Rust parsers and rules for P1 fuel/odometer, P2 payout receipts (including `md-docread` PDF/QR), P3 NIC/licence; shadow-mode logging of proposal vs typed value; owner verify flag for P1 | build (Sonnet) |
| `md-face-svc` | P5: face routes in `md-ai` plus phone capture and upload of signed bursts; enrolment template on the server; UR-4 deletion kept | build (Sonnet), only if the user agrees to move face |
| `md-ai-bench` | The PC-side bench that replaces `md-x-readers`: per-field pass rate, coverage, latency p50/p95, VRAM peak, on the shadow-labelled set; switches a field to pre-fill only at the bar | run (judged) |

- `md-x-size` is kept, re-pointed at "no ML runtime in the APK".
- Each row is priced at its briefing from measured roles (ORCHESTRATION §5). As a scale, EDGE's `md-litert` was expected at 6 M.

**Wave 2 (after wave 1 has shadow data):**
- `llama-server` with the 4B-class VLM as the P1/P2 fallback. The bench picks Gemma 4 E4B or Qwen3-VL-4B on our own photos.
- P2's field tagger for unknown layouts.
- P4's nightly English digest with the number post-check.

**Wave 3 (only if wave 2 misses the bar):**
- A QLoRA adapter for the 4B model, trained on shadow-labelled fields. It fits in 3.5-6 GB of VRAM (R62).
- Optional distillation from a local 8B VLM teacher, run offline (R63).
- An Urdu digest after an in-house Urdu set passes.

**Waits:** voice (excluded), a learned watchdog (excluded in R1), and the P56 figures for the final phone budget.

## 6. One question for the user (yes/no on the recommended answers)

> Move all AI to the PC and keep phones model-free: OCR readers for fuel and odometer photos, payout receipts and NIC/licence, plus the face check, run on the 5070. They run first in shadow mode, then as drafts the user confirms. That reopens "no model on the server" and "no OCR in R1". Voice stays out, and the LLM digest waits for wave 2. **Yes or no?**

If no: the phones keep EDGE-AI-SOLUTIONS' on-device readers and face check (held rows as they were), and the PC runs only P4 later.

## 7. Open items

- P56 phone figures (the file was not on disk at writing).
- Every *est.* figure must be measured on the 5070 by `md-ai-bench`.
- Urdu quality is unknown for every model (record gap 1).
- The face-weights licence must be confirmed for server use.
- Whether md-server runs natively on Windows or in WSL2 decides the supervisor and the CUDA package.
- No labelled Pakistani pump, odometer or receipt photos exist yet: shadow mode collects them from the first real users and the emulation runs cannot.

DONE
