# P59 read: LOCAL-AI-PLAN.md + P57-learning-record.md (extract, no verdicts)

Abbreviations: PLAN = docs\architecture\LOCAL-AI-PLAN.md (266 lines, "DONE" at :266); REC = docs\learning\P57-learning-record.md (258 lines). Both read in full. Read after ORCHESTRATION.md (read gate).

## 1. What the plan decides

### 1a. Status and frame
- PLAN:5 — "Status: a plan. Nothing is built. Every latency and VRAM figure marked *est.* is an estimate ... must be measured on the 5070 before a pipeline leaves shadow mode."
- PLAN:3 — floor phone is EDGE-AI-SOLUTIONS' own (Go-class, 1-2 GB RAM, armeabi-v7a, base install under 40 MB, PSS under 90 MB); P56 file "was not on disk".
- PLAN:9-11 — user's words: 5070 12 GB, "c++ for the ai/ml part and rust for the rest of the backend"; no external AI APIs; phone must stay light.
- PLAN:13-15 — reopens two rulings (needs user's yes): D-32 / EDGE D5 "no model on our small server"; DEFINITION §5 "no OCR" (:704), FUEL-020 / PAY-045.
- PLAN:17-23 — kept: no microphone/voice, no driver free text, no learned watchdog in R1, every flag goes to employer (UR-10), face photos deleted 30 days after flag closes (UR-4), no third-party cloud API (A7).
- PLAN:251-255 — the single yes/no question for the user (move all AI to PC, phones model-free; shadow first, then drafts). PLAN:255 — if no: phones keep EDGE on-device readers, "the PC runs only P4 later".

### 1b. Principles (PLAN:25-31)
- Narrow pipelines (code parse first, small specialist reads, rules check, larger model only for low-confidence tail, person confirms every money field) :27.
- "AI never blocks a user"; no proposal if late/wrong/failed :28.
- Off -> shadow -> pre-fill per field when bar met :29; model output untrusted, only fills typed schema fields, validated by code, never triggers an action :30; phones carry no models :31.

### 1c. AI jobs (pipelines)
- P1 Fuel and odometer reader, "first" (PLAN:37-71):
  - Phone: classical photo-quality gate stays on phone :46; upload via `POST /v1/households/{id}/media` :46.
  - Rust md-server: content hash + duplicate refusal (D-41), enqueues an `ai_job` :47.
  - C++ `md-ai`: PaddleOCR PP-OCRv5 server det + rec (Apache-2.0), ONNX, ORT C++ with CUDA EP :48. "server models are used, not the mobile ones" :48.
  - Rust rules: digits-only parse; litres x price ~ amount; litres <= tank; odometer >= last; receipt = pump amount :49-50.
  - Low-confidence -> VLM fallback P1b (wave 2): Gemma 4 E4B or Qwen3-VL-4B "(whichever wins the bench)", GGUF Q4_K_M, mmproj q8, on llama-server; JSON-schema constrained, format still described in prompt (R05) :51.
  - Two modes: driver pre-fill; owner verify (mismatch typed vs photo raises one flag; runs from day one in shadow) :53-55.
  - Quality bar: <= 0.5 % wrong among pre-filled money/odometer; pre-fill per field at coverage >= 50 %; >= 300 labelled photos per kind for go/no-go, 1,000 for confidence thresholds; labels = typed values + hand-checked 10 % sample :61-66.
- P2 Payout receipt reader, "first" (PLAN:73-86): Rust `md-docread` (lopdf PDF text layer, rxing QR); `md-ai` PP-OCRv5; Rust template parsers per wallet/bank; small LLM field tagger for unknown layouts (wave 2, same resident model) constrained to `{amount, date, reference, sender, receiver}`; Rust rules; owner confirms, driver handshake as today. OCR text not logged beyond job life :86.
- P3 Onboarding document reader (NIC, licence), "first, cheap add-on" (PLAN:88-93): PP-OCRv5 on four photos + Rust rules (NIC 5-7-1, NIC match, future expiry); "no Urdu script" needed :91; OCR text discarded after proposal :93.
- P4 Owner daily digest, wave 2 (PLAN:95-106): Rust computes facts as JSON with ids; same resident 4B LLM (Gemma 4 E4B / Qwen-class 4B, Q4_K_M) writes 3-5 lines citing fact ids; Rust post-check (every number/name in cited facts, else template text); nightly low-priority batch; English first, Urdu only after in-house Urdu set passes :105.
- P5 Face check on PC, "first, if the user agrees" (PLAN:108-120): phone sends signed burst of frames (device key OA-12) under random-action prompt; `md-ai` does detection/landmarks, action check, passive PAD, embedding, 1:1 match :112-114; same model families as FACE-04/05, licence check before larger weights :114; targets FMR <= 1:10,000, FRR <= 5 % (:355 of DEFINITION) :116; offline checks weaker, marked on flag :119.
- Not proposed (PLAN:122-126): voice/Urdu speech; learned watchdog; semantic cache and chat assistant.

### 1d. Phones vs PC (PLAN:128-157)
- Moves to PC: all OCR readers (EDGE A1-A3), Arabic-script reader, face detection/liveness/matching :130-133.
- Phone effect: no LiteRT runtime/model downloads (about 25 MB reader + 15 MB face models never fetched) :136; no 60-120 MB extra peak memory :137; `md-litert` not built, `md-x-readers` becomes PC bench, `md-x-size` kept as "no ML runtime in APK" :140-143, :236.
- Stays on phone: GPS trail, trip/stop detection, geofences, HMM map matching (pure Rust), motion-sensor driving events, quality gate, typed forms, offline place index, offline pay projections (D-45) :145-149.
- iPhone (owner only): nothing changes; Swift text-recognition shell (E:150) not needed :157.

### 1e. Runtimes, processes, interface
- Two separate processes, "never a library linked into md-server" (crash domain; C++ exceptions across FFI UB; R38-R40, R43) PLAN:161.
  1. `md-ai`: C++17 service on ONNX Runtime C++ CUDA EP; hosts OCR + face models (later small classifiers); small HTTP server on `127.0.0.1` only; routes `GET /live`, `GET /ready`, `POST /v1/ocr`, `POST /v1/face/verify`, `POST /v1/face/enrol`; stateless; request carries image bytes or content id read from md-storage read-only, plus deadline header; JSON reply with per-field confidence and model version :162-166.
  2. `llama-server` (upstream llama.cpp, unmodified, from wave 2): `127.0.0.1`, `--api-key --metrics --jinja`, `-np 2`, `-c 8192`, f16 KV, `--sleep-idle-seconds`; readiness `/health`; backpressure `/slots?fail_on_no_slot=1` :167-171. No own C++ wrapper; `llama-cpp-2` rejected (no stable API, R42) :171.
- Boundary: md-server (Rust) owns auth, scoping, storage, retention, rules, flags; C++ side sees only opaque job id and "never writes to PostgreSQL" :173.
- Host: Windows native vs WSL2 undecided — "Run both where md-server runs" :208; PLAN:263.
- Build/platform: CUDA 12.8+ or 13.x with sm_120 target or PTX; ORT GPU package with cuDNN 9; llama.cpp `-DGGML_CUDA=ON`; both run on Windows and WSL2 :208.
- No named pipes, Unix sockets or gRPC chosen; transport is HTTP on loopback only (nothing else stated).

### 1f. Job queue (PLAN:175-183)
- Durable `ai_jobs` table in PostgreSQL: job id, kind, content hash (idempotency key), priority, deadline, state, attempts :176.
- Rust worker pool, `SELECT ... FOR UPDATE SKIP LOCKED` :177. LISTEN/NOTIFY: not mentioned.
- Priorities: interactive pre-fill > verify > enrolment > nightly digest; lowest shed first :178.
- tokio `Semaphore` bounded dispatch: OCR 4 in flight, face 2, LLM 2 (= slots) :179.
- Past-deadline job dropped on dequeue :180; one retry, worker layer only, jittered backoff, idempotent reads only :181; circuit breaker opens after 5 consecutive failures for 60 s, jobs then complete as "no proposal" :182; dead-letter after 3 attempts :183.

### 1g. Supervision, timeouts, fallback, observability (PLAN:201-206)
- md-server starts and serves without AI; polls `/ready`; enqueues only when ready, else "no proposal" :202.
- Supervisor with backoff: "systemd `Restart=on-failure` in WSL2, or the Windows Service Control Manager natively; to be fixed by the builder"; restarts capped (R30) :203.
- Deadlines: OCR 2 s, face 2 s, VLM 15 s, digest 60 s :204. Upload response waits at most 3 s for OCR :58.
- Metrics: queue depth, time in queue, per-kind latency, fallback rate, proposals accepted/edited/rejected :205.
- Stop switch: md-server config flag sends every job to "no proposal" with no restart :197.
- Degraded path exercised in tests :206.

### 1h. Testing approach
- Shadow mode logs proposal vs typed value; typed value is label; bench picks pre-fill per field at bar (PLAN:29, :232, :234).
- `md-ai-svc` smoke test on a fixed image :230; `md-ai-jobs` uses "a fake `md-ai` for tests (recorded responses, R01/C-25)" :231.
- `md-ai-bench`: "per-field pass rate, coverage, latency p50/p95, VRAM peak" on shadow-labelled set :234. Bench also picks Gemma 4 E4B vs Qwen3-VL-4B "on our own photos" :241.
- P4: human pass/fail on 100 digests (R44) :105.

### 1i. Units / waves (PLAN:224-249)
- Wave 1 rows: `md-ai-svc` (C++ ORT CUDA, PP-OCRv5, /live /ready /v1/ocr, CMake sm_120, smoke test; build Sonnet); `md-ai-jobs` (Rust table, migration, workers, priorities, deadlines, breaker, fake md-ai; build Sonnet); `md-readers-rules` (Rust parsers/rules P1, P2 incl. `md-docread`, P3; shadow logging; owner verify flag P1; build Sonnet); `md-face-svc` (P5; only if user agrees to face; build Sonnet); `md-ai-bench` (run, judged) :228-234.
- Pricing: "Each row is priced at its briefing from measured roles"; scale: "EDGE's `md-litert` was expected at 6 M" :237.
- Wave 2: llama-server + 4B VLM fallback for P1/P2; P2 field tagger; P4 nightly English digest :239-242.
- Wave 3 (only if wave 2 misses bar): QLoRA adapter on shadow-labelled fields (3.5-6 GB, R62); optional local 8B teacher distillation (R63); Urdu digest :244-247.
- Waits: voice, learned watchdog, P56 figures :249.

## 2. Every figure the plan states (with its stated status)

VRAM / RAM / disk
- PP-OCRv5 server det+rec ORT CUDA: "0.5-1.0 GB" always, wave 1 (PLAN:189); in P1 text "about 0.5-1 GB VRAM with the ORT arena (*est.*)" :56.
- Face det/landmarks/PAD/embedding: 0.3-0.5 GB (PLAN:190).
- 4B-class VLM/LLM Q4_K_M + mmproj q8 + KV 2x8K: 4.5-6 GB, wave 2, unloaded after idle (PLAN:191).
- Windows desktop and user's own work: 1.5-2.5 GB (PLAN:192).
- "Total peak about 7-10 GB of 12" (PLAN:193); "Without the LLM, the AI uses under 1.5 GB" :195. Table header: "12 GB VRAM, *est.*, to be measured" :185.
- Settings: ORT `gpu_mem_limit` ("caps only the arena, R11"), llama-server `--fit` with a 1 GB margin :196.
- Host RAM: md-ai 1-1.5 GB; llama-server about 1 GB plus mmapped model; "about 3-6 GB in total next to md-server and PostgreSQL (2.3 GB at 100 households), within 31 GB" :199. P1 host RAM about 1 GB :56.
- Disk: C: "about 39 GB free" :210; ORT+CUDA/cuDNN 1.5-3 GB; OCR+face ONNX 0.2-0.4 GB; llama.cpp build 0.1 GB; 4B GGUF Q4_K_M + mmproj 3.5-5 GB; eval sets < 0.5 GB; total about 6-9 GB (:212-219, all *est.*). Optional 8B teacher another 5-6 GB :221.
- Phone side: face bursts about 5 frames, *est.* 30-60 KB each at 480 px :153; reader models about 25 MB + face about 15 MB avoided :136; 60-120 MB peak avoided :137.

Latency / speed
- OCR *est.* 0.1-0.5 s per photo on GPU; upload waits at most 3 s :58.
- VLM fallback *est.* 2-6 s, always async :60.
- Face check *est.* under 0.5 s per check on GPU :115 (phone target under 1 s, bundle about 15 MB, DEFINITION :354-356) :110.
- Typing today: *est.* 40-70 s per fuel event on a cheap phone :42; about 4 typed fields and 3 photos per fuel event, plus 2 odometer readings per shift :42.
- Deadlines (not measured figures): OCR 2 s, face 2 s, VLM 15 s, digest 60 s :204.
- Tokens/s: the plan states none.

Other
- Quality bars: <= 0.5 % wrong; coverage >= 50 %; 300 / 1,000 photos; 10 % hand sample; face FMR <= 1:10,000, FRR <= 5 % :61-66, :116.
- llama-server: `-np 2`, `-c 8192` (:169); queue limits OCR 4, face 2, LLM 2 (:179); breaker 5 failures / 60 s; dead-letter 3 attempts (:182-183).

## 3. Left open, marked risk, or needs measuring (PLAN)
- PLAN:259-264 (Open items, whole list): P56 phone figures; "Every *est.* figure must be measured on the 5070 by `md-ai-bench`"; Urdu quality unknown (record gap 1); face-weights licence "must be confirmed for server use"; "Whether md-server runs natively on Windows or in WSL2 decides the supervisor and the CUDA package"; "No labelled Pakistani pump, odometer or receipt photos exist yet: shadow mode collects them ... and the emulation runs cannot."
- PLAN:41 — Gemma 4 E4B vs Qwen3-VL-4B undecided (bench).
- PLAN:203 — supervisor mechanism "to be fixed by the builder".
- PLAN:114 — "popular face weights are non-commercial"; face models "chosen in FACE-04/05" (not named in PLAN).
- PLAN:67-71 — P1 risks: wrong amount accepted on trust; doctored photo; prompt injection via receipt text (VLM tail only); privacy.
- PLAN:86, :93, :117-120 — receipt third-party names, NIC personal data, biometric data on PC, replay video, late verdicts offline.
- PLAN:106 — P4 risk: invented fact (post-check blocks it).
- PLAN:196 — ORT `gpu_mem_limit` caps arena only (VRAM may exceed).
- PLAN:197 — if user's own GPU work needs the card -> stop switch (no automatic arbitration stated).
- PLAN:6-7, :249 — P56 final phone budget awaited.
- PLAN:237 — row prices not set.
- PLAN:233 — `md-face-svc` conditional on user agreeing.

## 4. What P57 studied and what the plan relies on

### 4a. Scope of REC
- REC:3-6 — "Step 1 of the user's method: learning only, no problem or decision received yet." 56 resources R01-R56 (REC:12-69); collect lists A-01..A-38, B-01..B-42, C-01..C-40 in `.harness\units\P57-collect-*.md` (REC:71). Items 7-9 added later: R57-R66 (REC:204-243), "LEARNED 2026-12-10 03:27 +05:00" (REC:258).
- Scope items: models for 8-16 GB (REC:131-141); inference on one GPU (REC:79-89, :143-150); C++ runtimes (REC:91-100, :152-155); C++ inside Rust (REC:102-106, :157-162); AI in interactive apps (REC:110-113, :164-169); Android on-device vs server (REC:117-123, :171-177); products (REC:204-219); light-model pipelines (REC:221-233); workload reduction (REC:235-244).

### 4b. Conclusions the plan cites by R-id
- R01 llama-server: `/health` 503 while loading, 200 when ready; `/slots?fail_on_no_slot=1` returns 503 when no slot free — "a ready-made backpressure probe" (REC:93); `-np`, `-c / -np` per-slot, f16 KV default, `--sleep-idle-seconds`, `--fit` leaves `--fit-target` 1024 MiB (REC:83, :87-88); `/metrics` (REC:89). Plan uses all of these (PLAN:168-170, :196).
- R04: "Extreme KV quantization (`-ctk q4_0`) 'can substantially degrade the model's tool calling performance'" (REC:83). PLAN:169 cites it as "q4 KV hurts structured output, R04".
- R05: schema "is only used to constrain ... and is not injected into the prompt" so prompt must describe format (REC:86). PLAN:51 follows.
- R11: `gpu_mem_limit` caps only the EP's arena (REC:96). PLAN:196.
- R06: in WSL2 the Windows driver is the only driver (REC:100). PLAN:208. REC also: no NVIDIA performance figures for WSL2 (REC:100); one community row: WSL2 on 3060 matched native within noise (REC:148).
- R38-R42, R43: in-process FFI risks (cxx std::terminate, UB for foreign exceptions, bindgen limits, "Linking a GPU engine in-process puts a CUDA crash ... in the same crash domain", llama-cpp-2 "does not attempt to create a stable API") (REC:159); bulkhead "separate virtual machines, containers, or processes" (REC:160). PLAN:161, :171.
- R27-R30: retry at one layer only, jitter, budgets, absolute deadline propagation, drop stale on dequeue, shed lowest criticality first, restarts under load cause crash loops, degraded mode must be exercised (REC:104-106). PLAN:178-182, :203, :206.
- Collect C-12 / C-22: bounded channel backpressure, dead-letter, idempotent consumers (REC:161). PLAN:175 cites "collect C-12/C-22". REC:161 also: queue-based load levelling "is wrong when the caller needs a low-latency synchronous answer" — plan's answer is a 3 s wait then async poll (PLAN:58-59).
- Collect C-25: fake model server with recorded responses (insta) (REC:162). PLAN:231.
- R44: eval sets: 20-50 outputs per change, 100 traces first 30 labelled, binary pass/fail, judge needs 100-200 labels (REC:167). PLAN:65, :105.
- R45/R46/R47/R65: log accepted/edited/ignored drafts; progressive automation; misleadingly high confidence display makes users "blindly accept" (REC:166, :240, :243). PLAN:29, :68, :205.
- R31/R32: model output untrusted, validate in code (REC:112). PLAN:30.
- R60: semantic cache "value is more dubious" (REC:227). PLAN:126.
- R62: QLoRA minimum VRAM 3B 3.5 GB ... 8B 6 GB (REC:231). PLAN:245.
- R63: distillation workflow; teacher must be largest local model (REC:232). PLAN:246.
- R02/R07: Blackwell NVFP4/cubin notes; REC:99 "A cubin runs only on the same major compute capability ... include PTX for forward compatibility". PLAN:208 cites R07, R02 for sm_120 target or PTX.
- R57/R58 (Apple): task adapters on one base; R59-R60 start simple; Expensify, Samsara, Motive, Dext, Ramp patterns (REC:207-219). PLAN:27.

### 4c. Figures in REC on hardware/models (not all used by PLAN)
- R53 (REC:148): Llama 2 7B Q4_0 tg128 with FA: RTX 5070 12 GB 128 t/s; 3060 12 GB 77; 4060 Ti 8 GB 64; 5060 Ti 16 GB 93; 5070 Ti 182; 5080 185; 4090 189; 5090 300. "Rows come from different builds." pp512 5060 Ti 4196, 5070 Ti 8420, 5080 9488.
- R03 (REC:81): Llama-3.1-8B Q4_K_M 4.89 bpw, 4.58 GiB, pp512 821.81, tg128 71.93 (hardware not stated); Q8_0 7.95 GiB tg128 50.93; F16 14.96 GiB tg128 29.17.
- R48 (REC:146): Llama 3 8B on 4090 KL: q8_0 0.0014; q6_K 0.0055; q5_K_M 0.0108; q4_K_M 0.0282 (imatrix) / 0.0313; "Practical knee: Q4_K_M to Q6_K".
- R49 (REC:145): Qwen3 8B 144 KiB/token, 4.5 GiB at 32,768 tokens batch 1; Gemma 4 E2B 18 KiB/token, E4B 56 KiB/token (REC:136, collect A-01, not read by P57). At PLAN's 2x8K KV with E4B this would be 56 KiB x 16,384 tokens (arithmetic from the two lines, not stated in either file).
- R20 (REC:95): faster-whisper large-v2 int8 2926 MB; R17 whisper memory table (REC:94). Not used by PLAN (voice excluded).
- R25 (REC:122): ORT Mobile Android AAR 24.4 MB; R54 on-device LLM figures flagship only (REC:173).
- R15: TensorRT for RTX names cc 12.x, JIT "under 30 seconds" (REC:97); REC:96 TensorRT RTX EP "just under 200 MB", currently source build. PLAN does not choose TensorRT.
- REC:98 TensorRT-LLM "Not a fit for one GeForce card on Windows"; REC:155 "llama.cpp and whisper.cpp are the portable paths with the widest model coverage on consumer cards".
- REC:100 WSL2 limits: no full managed memory, limited pinned memory, `nvidia-smi` lacks utilisation/per-process queries, GeForce must be WDDM mode, Docker only `--gpus all`.
- REC:99 drivers: 13.x apps need >= 580; 12.8 GA needs Windows >= 570.65.
- REC:160 supervision: systemd `Restart=on-failure`, `WatchdogSec` on Linux; "Windows Service Control Manager on Windows (recovery actions not read)".
- REC:134-136 models read: gpt-oss-20b (MXFP4, within 16 GB), Ministral 3 (3B/8B/14B), Qwen3.5-35B-A3B etc. (need expert offload on 16 GB), Gemma 4 E2B/E4B/26B/31B (Apache-2.0).

### 4d. What P57 says it could not find / did not read
- REC:181 Gap 1: Urdu and romanized Urdu — "no fetched publisher source names Urdu support or quality for any LLM, ASR, TTS, OCR or embedding model". REC:248: narrowed not closed; PP-OCRv5 and Tesseract name Urdu; "PP-OCRv5's 81.27 % is on a mixed Arabic-script test set, not on receipts" (REC:250); "ML Kit text recognition has no Arabic-script support".
- REC:182 Gap 2 / REC:249: Gemma 4 E4B primary card not read; "Every card claims tool calling, and none promises schema-valid JSON". Qwen3-VL-4B: REC names "Qwen sizes other than 4B" as not read (REC:249); Qwen3-VL as a model is not in REC's reading lists (grep not run; stated from reading).
- REC:183 Gap 3: "no fetched NVIDIA CUDA page names compute capability 12.0 build flags"; "whisper.cpp's README suggests arch 86 for RTX 50 (PTX/SASS question unresolved)"; REC:93 llama.cpp build page "gives no sm_120 value".
- REC:184 Gap 4: TTS and OCR/document models: no primary reading; REC:250 narrowed (names Tesseract, PaddleOCR PP-OCRv5; no VLM-OCR reading such as PaddleOCR-VL, olmOCR, dots.ocr, only collect A-17..A-20 titles at REC:184).
- REC:185 Gap 5: budget-phone on-device figures and battery/thermal: none found.
- REC:186, :251 Gap 6: privacy — primary texts not fully read; "Pakistan has no enacted data protection law (check before launch)".
- REC:187 Gap 7: "IPC latency figures (HTTP versus Unix socket versus named pipe versus shared memory): no authoritative source found."
- REC:188 Gap 8: "Windows service recovery and Windows-native GPU process supervision, and WSL2 performance figures".
- REC:189 Gap 9: partial reads of some pages.
- REC:252-253 Gaps 10, 11: automation bias/alert fatigue no primary guide; "no fuel or odometer reading, and no voice-note-to-entry feature found in household or fleet apps"; household-staff apps found have no AI (REC:218).
- REC:162 — "No source read here covers record-replay tooling."
- REC:169 — no primary privacy guidance read; saved KV slots, logs, caches hold personal data.
- REC:223 — cascade research papers "not used as sources, per the brief"; R60 page read to about 40 of 58 K characters.
- REC:4 — "[summary]" marks facts from fetch-tool summaries.

## 5. Contradictions or tensions between the two files (and inside each)

Between PLAN and REC
- PLAN:208 "CUDA 12.8+ or 13.x builds with an sm_120 (Blackwell, compute capability 12.0) target or PTX (R07, R02)" vs REC:99 "The fetched NVIDIA pages never name sm_120 (gap; R15 is the only NVIDIA page here that names cc 12.0)" and REC:183 "no fetched NVIDIA CUDA page names compute capability 12.0 build flags". (PLAN cites R07/R02 for a target REC says those pages do not name.)
- PLAN:169 "f16 KV (q4 KV hurts structured output, R04)" vs REC:83 "Extreme KV quantization (`-ctk q4_0`) 'can substantially degrade the model's tool calling performance' (R04)". (Tool calling vs structured output: wording differs; q8_0 KV not addressed by either.)
- PLAN:47-48 / :51 name PP-OCRv5 and Gemma 4 E4B / Qwen3-VL-4B as chosen candidates vs REC:184 "TTS and OCR/document models: no primary reading" and REC:249 "Not read: ... Gemma 4 E4B's primary card" (Qwen3-VL not in REC's read list). PLAN says the bench decides.
- PLAN:203 supervision via "systemd `Restart=on-failure` in WSL2, or the Windows Service Control Manager natively" vs REC:160 "Windows Service Control Manager on Windows (recovery actions not read)" and REC:188 gap 8. Restart cap rule cited as R30 (REC:106 supports "restarts under load cause crash loops").
- PLAN:177 job queue in PostgreSQL with SKIP LOCKED cites "R27-R30, collect C-12/C-22"; REC:161 (C-12/C-22) quotes bounded channels, load levelling, dead-letter, idempotency, cancellation tokens; REC's section 4.4 does not mention PostgreSQL or SKIP LOCKED. (Not a contradiction; the DB-table choice is not in REC.)
- PLAN:58-59 (wait up to 3 s synchronously for OCR) vs REC:161 "queue-based load levelling is wrong when the caller needs a low-latency synchronous answer" — plan makes the answer asynchronous after 3 s.
- PLAN:199 "PostgreSQL (2.3 GB at 100 households)" and :210 "C: has about 39 GB free" and "31 GB" RAM have no source in either file.
- PLAN:208 "Both run on Windows and in WSL2" vs REC:100 "NVIDIA gives no performance figures for WSL2" and REC:148 one community row (3060). Not a contradiction; no measurement for the 5070 on WSL2.

Inside PLAN
- PLAN:181 "One retry" vs PLAN:183 "Dead-letter after 3 attempts".
- PLAN:164 `/v1/face/verify` and `/v1/face/enrol` are `md-ai` routes while PLAN:173 says the C++ side "never writes to PostgreSQL" and PLAN:233 says the "enrolment template on the server" (storage of the template not assigned in the plan text).
- PLAN:17 "Rulings kept: ... No driver free text" vs nothing in conflict; PLAN:3 floor-phone figures are from EDGE, not P56.

Inside REC
- REC:6 "Status: learning finished; the problem and the decision have not been received" and REC:198 "No LEARNED line yet: the learning step is open until items 7-9 are done" vs REC:258 "LEARNED 2026-12-10 03:27 +05:00" (earlier statuses are stale after P57b's sections 7-10).
- REC:2.4 line 108 "Continued in section 4 below" etc.: sections 2.1, 3 are stubs pointing to section 4/5.
- REC:95 "R19's install page still says cuDNN 8: unresolved" (self-marked).

DONE 2026-12-10 04:37 +0500
