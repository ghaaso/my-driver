Deliverable: docs\architecture\EDGE-AI-SOLUTIONS.md

# My Driver: on-device AI solutions (P41)

Session: `analyse`, Opus, effort high. Loads no skills. Successor of P39 (`docs\learning\P39-learning-record.md`, cited `P39 H<n> <finding>` or `P39 gap <n>`). Start 2026-12-05 about 21:06 +05:00. Problem: the orchestrator's message of 2026-12-05 about 21:14, carrying the user's words (§0). The final architecture is drafted later; this is a solutions design, not an ADR.

How to read the evidence marks. **[src]** a published source read by P39 or by this session's two helpers (files `.harness\units\P41-collect-H1-ocr-runtimes.md`, cited `H1 Q<n>`, and `.harness\units\P41-collect-H2-digital-receipts-teachers.md`, cited `H2 Q<n>`). **[prod]** a product fact, cited by row. **[hyp]** my reasoning or a target: a hypothesis until the device measurement named next to it (§6) has run. Papers and code give candidates; only measurements on the target phones give conclusions (ORCHESTRATION §6).

## Status

| Step | State |
|---|---|
| 1. Learn | done 21:11; READ DONE sent |
| 2. Gap collect (two Sonnet `collect:` helpers, after a meter reading of 5-hour 62 %, weekly 81 %) | H1 and H2 done |
| 3. Design (§1-§8, §10-§12) | written; reworked for the user's correction (AI in R1, §8.2) |

## 0. The problem and the limits

The user's words (they outrank this file): "figure out how AI can make our features and all of that simple, less friction, and very nice, and keeping it cost effective, fast". On receipts: "take a picture of the receipt. The AI will ... process it, take out a transcripts, go store it in the database, and for later processing, data mining, etc., and for the report going to the owner and managing all of the financials, plus minus, all of that stuff has to be really well done and consistent". On how: "using distilled models ... for edge AI ... small ... there's a lot of techniques out there to make them as good as better models for specific tasks."

Settled limits: no Claude or cloud AI APIs; models run on the phone; owner financial reports exact; cost and size efficient. Product limits that bind every solution below:
- Receipt and display reading is **later** today: FUEL-020, PAY-045 (OA-7, ADR-006 X3-3), PAY-032 ("the employer types amount and date"), non-goals line 703 [prod]. Nothing here changes those rows; §7 lists what each solution would change, as proposals.
- The floor phone: Go-class, 1-2 GB, armeabi-v7a as well as arm64-v8a (ADR-001:36, :116); base install under 40 MB, PSS under 90 MB, models downloaded after install (ADR-001 D10) [prod].
- The driver's phone gives evidence, never verdicts; only the employer role writes money events (ARCHITECTURE §8 items 11-12) [prod].
- No model on our small server (D-32 cost line) [prod].
- LiteRT is already planned for face checks, CPU only, as the adapter crate `md-face-litert`, with ONNX Runtime as the fallback behind the port (FACE-04, P9-5, AS-6) [prod].

## 1. The design rule: the model proposes, rules check, a person confirms, the ledger stays exact

**R-1. A model's output is never a ledger figure.**
- What a model reads is a *proposal*: a value, a confidence, the crop it came from, and the model version.
- A value enters a record only when the person who owns that record accepts or types it. That is the employer for money events (ARCHITECTURE §8 item 11) and the driver for fuel evidence (FUEL-001).
- Owner reports, the pay function and the period statement read only accepted record values (PAY-038, PAY-044). They are exact by construction whatever the model does.

**R-2. Rules check before a person sees a proposal.**
- Every proposed field passes the product's own rules before it is shown. A field that fails is left empty with the reason, never shown as a guess.
- The rules are §3.4's checks: `litres x price = amount`, notified price (FUEL-018), odometer monotonic (FUEL-003), odometer against GPS distance (FUEL-006), receipt reuse (D-41), plus the field formats.
- Reason: constrained decoding guarantees structure, not values (P39 H5 33). Small vision-language models invent digits and confabulate (P39 H4 27, H6 39).

**R-3. Abstain rather than guess.**
- A field below its calibrated threshold is left empty for typing.
- The threshold is set per field and per model version to a target error among *pre-filled* fields (§4.5), measured on labelled data (P39 H7 42).

**R-4. Every reading is kept as evidence and as training data.**
- An `ExtractionEvidence` record keeps the model version, each proposal, and whether the person accepted, edited or ignored it, linked by hash to the photo.
- This is what makes the system improve and lets drift be seen (P39 H7 45, Q12).
- It also gives the employer a second witness. When the driver's typed fuel figures differ from the reading of the photo the driver took, that difference is evidence (§3.3).

**R-5. Cheapest reader first.**
- The order is: a text layer or a QR code first, then a template on clean text, then a small reader on a photo. A vision-language model is never on the money path on the floor phone (§2, item D1).

**Why this answers "really well done and consistent".**
- Consistency comes from one shared Rust core: one parser, one set of checks, one pay function, the same on every phone and the server (ARCHITECTURE §2, F6).
- The model only changes how fast and how correctly a figure gets *typed*. With the cross-check of R-2 and the "typed differs from receipt" warning (ADR-006 X3-3), errors in entered figures should fall below what hand-typing gives today [hyp; settled by M-6's edit and mismatch rates against a hand-typed baseline].

## 2. Where AI helps: features ranked by value against cost, size and speed

Value is friction removed for the owner first (UR-21), then the driver, and exactness gained. Cost is model size downloaded, runtime added to the base install, training work, and risk on the floor phone. Ranking is my judgement [hyp]; each "keep" item has its measurement in §6.

| Rank | Feature | What AI does | Model on the phone | Value | Cost | Verdict |
|---|---|---|---|---|---|---|
| 1 | Bank, Raast and wallet payout receipts (PAY-032), employer side | Pre-fill amount, date-time, transaction reference, method, bank or app. The reference also catches the same transfer saved twice as different screenshots, which D-41's file hash cannot | none for text-layer PDFs (text extraction) and QR codes; the shared OCR (A1) for screenshots and photos | high: every payout, both phones see it, the driver's "Received" checks it again | low: screenshots are clean renders with Latin digits [hyp, M-6] | **keep** |
| 2 | Pump display at a fuel stop (FUEL-001) | Read amount, litres and price per litre; the three must agree (`litres x price = amount`) and the price must match the notified list (FUEL-018) | digit reader A2 (seven-segment, LCD, mechanical) | high: every fuel event, and it is the anti-fraud core of the product statement | medium: own training data needed, no public set (P39 gap 2) | **keep** |
| 3 | Odometer photos (FUEL-003, shift start and end, each fill; FUEL-015 spot check) | Read the reading. The previous reading plus the GPS distance gives an expected range that constrains decoding and flags a mismatch | digit reader A2 | high: 3+ readings a day | low once A2 exists | **keep** |
| 4 | Fuel and expense receipts (FUEL-001 "receipt photo when issued", PAY-014) | Pre-fill amount and date and suggest a category from merchant keywords; flag a duplicate. Fuel receipts add litres and price to the agreement check | shared OCR A1 plus rules | medium: not every stop issues one; faded thermal print is hard (P39 gap 2) | medium | **keep, after 1-3** |
| 5 | Photo quality gate for every evidence photo (WF-25/26, FUEL-001, FIND-006) | Classical image checks before the shutter result is accepted: blur (Laplacian variance), too dark or glare (histogram), receipt or display fully in a guide box. Also a perceptual hash against the household's recent photos to catch a re-shot old photo | none (classical code in Rust) | medium: fewer unreadable evidence photos and disputes; better input for 1-4 | very low | **keep, earliest** |
| 6 | Driver onboarding documents (PROF-001, PROF-003) | Pre-fill the NIC number (format `#####-#######-#`, a checksum-like format check) and the licence number and expiry. Expiry drives the watchdog (PROF-003), so the employer confirms it | shared OCR A1 | low-medium: once per driver | very low once A1 exists | **keep, with 1** |
| 7 | Parked-spot sign photo (FIND-006) | Read "B2-14" and show it as text in the find session | shared OCR A1 | low | near zero | **later, free rider** |
| 8 | Owner reports and "data mining" | Deterministic analytics on accepted values in the Rust core: spend by category and month, price per litre over time, km/L trends (FUEL-007 baselines, FUEL-010 CUSUM already), unexplained float age (PAY-014) | none | high for the owner, but exactness forbids a model in the figures | low | **keep, no model**: AI's part is only in getting clean inputs |
| 9 | Learned watchdog ranking (WATCH-007, later) | A tiny ranking model (logistic regression or small trees) over the item kind, tier and employer actions that WATCH-005 already stores | < 100 KB, or none | medium later | low | **later, as the row says** |
| 10 | Handwritten and Urdu receipts | Read Urdu or handwritten merchant text | Arabic-script recognizer (A1 variant) | low for money: amounts and dates on Pakistani receipts are in Western digits [hyp, M-5 sample census]. Urdu handwriting is unmeasured (P39 H3 20, gap 5) | high | **later**: abstain and type; keep the photos for training |

**Dropped** (does not pay on the floor phone or breaks exactness):
- **D1. A vision-language model (SmolVLM, Florence-2, Qwen2.5-VL, Gemma 3n) on the phone.** 0.23-6 B parameters, 23-60+ s per query and OOM on phones that are richer than the floor (P39 H2 10-12, H6 36-38); invented digits (P39 H4 27); arm64 only for most runtimes (P39 H1 6). Kept only as an offline teacher (§4.2).
- **D2. A language model writing owner reports or the driver's explanations (WF-33).** Templates in English and Urdu are exact and cost nothing; a generator can state a wrong figure.
- **D3. Voice entry in Urdu.** A speech model costs tens of MB, Urdu quality is unmeasured, and A8 and WF-29 allow no free text.
- **D4. AI allocation of payments.** PAY-041 says "nothing is matched by guessing". A rule (pre-select the oldest open item) is allowed and is not AI.
- **D5. Server-side models.** These break D-32's cost line and the limits.
- **D6. Re-detecting driving events with a learned model.** ADR-008 already decides the signal processing.

## 3. The receipt flow end to end

### 3.1 Inputs and the reader each takes (R-5, cheapest first)

| Input | Where it comes from | Reader | Expected quality [hyp] |
|---|---|---|---|
| PDF with a text layer (bank e-receipt) | employer, share sheet or file (PAY-032) | text extraction, then template or field rules (§3.2). In the Rust core: `lopdf` (MIT, `extract_text`, no positions documented) is the default; keyword anchors and line order are enough for bank PDFs [hyp, M-5]. Not chosen: `pdfium-render` (positions, but needs the PDFium native library, a third native library, size not found), `mupdf` (AGPL-3.0). Android's `PdfRenderer` text API exists only from API 35, too new for the floor; iOS `PDFDocument.string` is unverified (H2 Q1) | exact text; the risk is only the template |
| QR code or barcode on a receipt (FBR-integrated point-of-sale receipts carry an invoice number and QR [hyp: to verify on M-5's sample]) | photo | QR decode (no model; for example the pure-Rust `rxing` port of ZXing [hyp, licence to check]) | exact when present |
| Screenshot of a bank or wallet app | employer, gallery or share sheet | shared OCR A1 on a clean render, then the per-app template | high: no blur, fixed fonts, Latin digits |
| Photo of a printed or thermal receipt | driver (fuel, expenses), employer | quality gate (item 5), then A1, then field rules and the small field tagger | medium; faded thermal is the hard case (P39 gap 2) |
| Photo of a pump display or odometer | driver, in-app camera only (FUEL-001) | guide box in the camera view, then digit reader A2 on the crop | medium-high after own training (P39 gap 2) |
| Handwritten slip | any | A1 tries; usually abstains | low; typed by the person |

### 3.2 Extraction pipeline (all field logic in the shared Rust core)

1. **Capture.** In-app camera with a guide box and the quality gate (item 5); or a pick from file or share sheet where PAY-032 allows it. The photo is hashed at capture (FUEL-001) and stored as today (FUEL-034).
2. **Text source.**
   - PDF text layer: parse it.
   - Otherwise QR code: decode it.
   - Otherwise `TextReader` port: lines with boxes and per-character probabilities.
   - For displays, the `DigitReader` port: digits with per-digit probabilities.
3. **Classify the document.** Bank or app name and keywords pick a template (H2 Q2 lists the fields these receipts show). A generic rule set covers the rest.
4. **Field extraction.**
   - Templates for known apps and pump brands: anchor words and relative positions.
   - Generic rules for the rest: keyword anchors such as "Total", "Amount", "Rs", "PKR", "Ltr", "Rate", date patterns.
   - A small learned field tagger only where rules miss on M-5's sample. Templates beat learned models on known fixed layouts and break on new ones (H2 Q3); the tagger and the abstention cover new layouts.
5. **Constrained decoding per field.**
   - Each field has a grammar: amount `\d{1,3}(,\d{3})*(\.\d{2})?`, date, NIC, litres with up to 2 decimals.
   - The odometer range comes from the previous reading plus GPS distance plus or minus the FUEL-006 band.
   - The CTC beam search keeps only strings the grammar accepts (cheap on a CTC output; P39 H5 33 caution: structure only).
6. **Checks (R-2).** These run in the domain crates that own the rules:
   - `litres x price = amount` within the pump's rounding;
   - price equals the notified price for that date (FUEL-018);
   - the reading is monotonic and within the GPS band (FUEL-003, FUEL-006);
   - the date is within the event window;
   - the reference is unique in the household (extends D-41);
   - payout amount against the open item (shown, never auto-allocated, PAY-041).
7. **Confidence and abstention (R-3).** A calibrated score per field (§4.5). Below the threshold the field stays empty and the reason is shown.
8. **Show.** Each pre-filled field sits beside its crop, so the person compares the figure with the paper at a glance. Money fields need an explicit tap per field, not one "accept all" (a guard against automation bias; P39 H7 45) [hyp: settled by M-6's error rate of accepted pre-fills].
9. **Record.** The domain record stores the accepted values exactly as today (FUEL-001, PAY-032). Beside it an `ExtractionEvidence` record (R-4) is written by the same device and signed like every record (F1).

### 3.3 Fuel stop, driver side

1. The driver photographs the pump display in the guide box. A2 reads amount, litres and rate, and the three must agree.
2. The driver photographs the odometer. A2 reads it within the expected range.
3. If a receipt is issued, A1 reads it and its figures must agree with the display.
4. The driver confirms or types. The driver's phone records both the typed or accepted values and the model's own reading. These are evidence, not a verdict (OR-1).
5. The employer's phone and the server run `md-flags`. A new rule flag, "typed figure differs from the photo reading", sits beside FUEL-009's eight (proposal P-5, §7). Every flag reaches the employer (UR-10).

The driver's phone could be modified to fake its own readings. So the employer's phone may re-run A2 on the uploaded photo when it opens a flag bundle (proposal P-6, §7): the model is small, the photo is already on our storage (FUEL-034), and a figure read on a device the driver does not control is stronger evidence [hyp: settled by M-3, whether the same model gives the same digits on two phones].

### 3.4 Payout, employer side

1. The employer shares or picks the receipt (PAY-032). The reader order of §3.1 applies.
2. Pre-filled: amount, paid date and time, reference, method, bank or app.
3. The duplicate check runs on the reference as well as the file hash (D-41).
4. The employer confirms each money field. The pay instructions (PAY-043) are shown beside it; if the receipt's masked destination account does not match the driver's stored IBAN or wallet, a warning shows (proposal P-7).
5. The handshake is unchanged (PAY-033): the driver's "Received" is the second check of the figure.

### 3.5 Storage, later processing, the owner's report

- **Storage.** Photos and PDFs are content-addressed on our storage host (FUEL-034, ARCHITECTURE §6), with only hashes in the log. Accepted values sit in the signed records. `ExtractionEvidence` holds the proposals: the "transcript" the user asked for is the reader's full text, kept in that record as evidence. No new store is needed.
- **Later processing ("data mining").** Deterministic analytics over accepted values run in the shared core (item 8). They are reproducible on both phones and the server, so the owner's report and the driver's statement agree. Cross-household statistics, such as fuel price by station or common merchants, are only aggregates without identity, like TRAF-005, and are later.
- **The owner's report.** Built from posted records only (PAY-038, PAY-042, PAY-044). It never shows a figure that only a model produced, and it can show "read from receipt, confirmed by <role>" per line as provenance.

### 3.6 Where it sits in the architecture (a proposal for the later architecture draft)

- **`md-extract`** (new domain crate, layer 1, pure): document classes, templates, field grammars, the checks that are not owned elsewhere, confidence policy, and the `FieldProposal` and `ExtractionEvidence` types. Ports: `TextReader`, `DigitReader`, `PdfText`, `CodeReader`. The checks owned by `md-fuel` and `md-ledger` stay there and are called. This needs a MODULE-MAP decision row (AD-3).
- **Android adapter.** Generalise `md-face-litert` into one LiteRT adapter (`md-litert`) that serves face, OCR and digits, so there is one runtime, one operator-selective build and one size measurement (P39 H1 3).
- **iPhone.** The shell supplies `TextReader` from Apple's on-device text recognition (§5.3) and `PdfText` from PDFKit; the core logic is the same.
- **Model files.** Downloaded after install like the face model (ADR-001 D10). They are served by our storage host, content-addressed, and signed with the server key (F11). That also works for direct-download installs (A12), where Play AI packs would not (P39 H1 4: alpha library, Play only). Every proposal carries the model version (as FACE-16).

## 4. Small-model techniques: which this product uses

### 4.1 The models

- **A1, shared text reader (Android).**
  - PP-OCRv5 mobile detection (4.69 MB in Paddle format) plus a recognizer (H1 Q1).
  - Code and these weights are Apache-2.0 per their model cards (H1 Q1), so commercial shipping is allowed [src; recheck each file's card at download time].
  - Recognizer: the Latin and digits model first. The Arabic-script mobile recognizer (7.92 MB; its list includes Urdu; 81.27 % on Baidu's own 2,676-image set, self-reported, P39 H3 18) comes later (item 10).
  - Conversion: Paddle2ONNX (Apache-2.0) gives ONNX (H1 Q2). From ONNX to LiteRT, onnx2tf (MIT) exists, but **no evidence was found that PP-OCR converts to TFLite** (H1 Q2). This is a blocker to settle by M-1 before choosing the runtime.
  - Fallback: ONNX Runtime behind the same port (AS-6). Its official AAR's armeabi-v7a support was **not confirmed** (H1 Q4), while LiteRT's armeabi-v7a support is documented (H1 Q4). M-1 settles both.
- **A2, digit reader (both platforms).** Our own small CRNN with CTC over a charset of digits, `.`, `,` and `-`, trained on display and odometer crops.
  - CRNN is the standard small recognizer: 8.3 M parameters and 33 MB in float32 at full size (P39 H3 16). A digits-only, narrow-input version should be far smaller (target under 2 MB at int8) [hyp, M-2].
  - CTC decoding is about 0.1 ms against 17 ms for attention (P39 H3 23).
  - On iPhone the same model runs through LiteRT's iOS build or Core ML. One model file means one version in records.
- **A3, field tagger (optional).** Gradient-boosted trees or a tiny token classifier over OCR tokens, boxes and keyword features. It is under 1 MB and is built only if rules miss on M-5's sample.

### 4.2 Distillation and the teacher

The user's "make weak models as good as better ones for specific tasks" comes, for this task, from these levers (P39 H5 29-31, 35):
1. **Narrow the task.** Digits only, inside a guide box, with a grammar and a range prior. This lever matters most and costs nothing.
2. **Fine-tune on our own domain data.** The evidenced lever at small scale (P39 H5 30, 35).
3. **Distil a teacher's labels into the student:** sequence-level distillation, where the teacher labels images and the student trains on them. Hard labels suffice for OCR; the teacher's per-character probabilities can be used as soft targets where the teacher exposes them.
4. **Synthetic data.** Seven-segment and drum-odometer digits, plus receipts rendered with Pakistani formats, degraded with thermal fade, blur, glare and perspective. Donut pre-trained on synthetic documents (P39 H4 26).

**Teacher, answer A: a large open model run locally counts as allowed.**
- An open-weight vision-language model runs on our own workstation to label crops and receipts. It never runs on the phone and never in the product.
- Candidates (H2 Q4):
  - **Qwen2.5-VL-7B or Qwen3-VL-8B (Apache-2.0): recommended.** About 18 GB at fp16, about 6 GB at 4-bit. These are third-party or arithmetic figures, not measured.
  - **olmOCR (Apache-2.0):** needs 12 GB or more of GPU memory.
  - **InternVL3-8B:** the card body says MIT, the metadata Apache-2.0; ask before use.
  - **Avoid Gemma 3.** A student trained on its outputs is a "Model Derivative" under its terms.
  - **Avoid Qwen2.5-VL-72B.** It is under the Qwen licence (a training attribution duty and a 100 M-user clause) and needs about 146 GB at bf16.
  - None of them states Arabic or Urdu OCR ability (H2 Q4), which keeps item 10 later.
- A person checks every label on money fields in a sample, and all labels where the teacher and the product's accepted value differ.

**Teacher, answer B: no AI teacher.**
- The labels come from:
  - the product's own accepted values (§4.3);
  - people labelling the seed set;
  - synthetic data;
  - a second, larger OCR model of our own (the PP-OCR server-size recognizer, also Apache-2.0 [hyp: check its card]) as a non-generative teacher.
- The design is the same; only labelling speed differs (B is slower at the start, the same once the product's data flows).

The question goes to the user (§8 Q1).

### 4.3 Labelled data from the product itself

- **The source.** Every accepted or edited field paired with its photo crop is a label (R-4).
  - Employer-confirmed payout fields that the driver then acknowledges are the cleanest.
  - Driver-accepted fuel fields are labels only where they agree with the display's own checksum (`litres x price = amount`) and the notified price. That way a driver's false figure does not train the model.
- **Box-level labels.** These come by aligning the accepted string to the reader's tokens (string match on the transcript), with no person needed.
- **Seed set before any release** (M-5): at least 300 images per kind for the go/no-go and 1,000 per kind for calibration (conformal needs "a moderate number (e.g., 500)" of fresh pairs, P39 H7 43). The kinds are:
  - thermal fuel receipts;
  - pump displays, by type;
  - odometers, analog and digital;
  - screenshots per main bank or wallet app;
  - PDFs;
  - handwritten slips;
  - NIC and licence.
  They are photographed by our own testers on low-cost phones.
- **Never used for training:** selfies and face-check photos (UR-4, FACE-11 hold no template); NIC and licence images beyond the field crops. Proposal P-8 adds one line to the notice text (PRV-004) saying receipt, display and odometer photos improve the readers. UR-9 means everyone consents.

### 4.4 Quantization

- Full-integer int8 with 100-500 calibration samples (LiteRT: 4x smaller, 3x+ faster, P39 H1/H5 32). INT8 is usually lossless; below 8 bits needs care (P39 H5 32).
- **The gate is exact-match on digits, not a benchmark score** (P39 Q9): an int8 model ships only if its field exact-match on M-5's held-out set is within 0.2 points of float [hyp target, M-2].
- If post-training quantization fails that, use quantization-aware training (P39 H5 32).
- No 4-bit: not needed at these sizes.

### 4.5 Confidence, calibration and abstention

- **Score.** Per field, the minimum per-character CTC probability along the decoded path, with agreement terms:
  - display or receipt checksum agreement;
  - range-prior agreement;
  - test-time agreement: read the crop 2-3 times with small shifts and require the same string. This is the small-model counterpart of self-consistency (P39 H5 35), affordable because A2 is tiny [hyp, M-2 latency].
- **Calibration.** Temperature scaling on a held-out set per model version (P39 H7 41).
- **Threshold.** Selective classification to a target error among pre-filled money fields. Proposed target: at most 0.5 % wrong among pre-filled fields, coverage reported (P39 H7 42) [hyp target; a minor default of this design, revisable with M-6 evidence].
- **Drift.** Recalibrate on each model version and watch the edit rate per field, per app or pump type, per week. A rise is a data-validation alarm (P39 H7 45), seen by us, never by the household.
- **Conformal guarantees are not claimed.** A shifting receipt population breaks exchangeability (P39 H7 43).

### 4.6 Not used

- Prompting methods: few-shot, decomposition, chain-of-verification. Their evidence is from 20-540 B models (P39 H5 35).
- RAG (P39 H5 35: index sizes).
- LoRA and QLoRA on the phone; useful only to adapt the offline teacher if answer A holds (P39 H5 30).
- LLM self-reported confidence (P39 H7 44).

### 4.7 The training machine

- **Answer A:** a workstation with one 24 GB GPU, enough for a 7-8 B teacher at fp16 (about 18 GB, H2 Q4; unmeasured), or a 12-16 GB GPU with a 4-bit teacher. Training A2 and fine-tuning A1 are small jobs [hyp, measured on the first run].
- **Answer B:** any machine with a mid-range GPU, or rented GPU hours for each training round.
- Training code (Python: Paddle or PyTorch, export to ONNX and LiteRT) lives outside the Rust workspace, in its own folder with its own lock file. It never builds into the app.
- Each model release records its training set hash, metrics and calibration, like a basis record.

## 5. Phones

### 5.1 The floor: Go-class, 1-2 GB, 32-bit

- **Run on demand, never resident.** A model loads when the camera screen opens and unloads when it closes. Reading runs once per photo, so there is no continuous load beside location (P39 H2 13's heat concern is about sustained runs) [hyp, M-4].
- **Small inputs.** The guide box crops before inference, so detection sees a small image. A2 needs no detection at all.
- **Size, downloaded:**
  - A1: about 5 MB detection plus about 8-10 MB recognition in Paddle format (H1 Q1);
  - A2: under 2 MB;
  - the runtime is shared with face (FACE-04).
  - Target: AI models about 25 MB downloaded (imported PP-OCRv5 mobile det 4.7 MB + rec 16.5 MB in Paddle format, §10, plus A2), and runtime growth in the base install under 2 MB beyond what face already adds [hyp, M-1 by `md-x-size`].
- **Memory target:** under 60 MB of extra peak PSS while reading, on a 1 GB phone [hyp, M-2/M-3].
- **Speed targets, p95 on a 2 GB 32-bit phone:** display or odometer under 1.5 s; full receipt under 4 s [hyp, M-2/M-3]. Slower is still friction removed if typing takes longer; M-6 measures time-to-save against typing.
- **32-bit:** LiteRT documents armeabi-v7a (H1 Q4). ONNX Runtime's official armeabi-v7a support is unconfirmed (H1 Q4). ExecuTorch, llama.cpp and MLC have none (P39 H1 6), which is one more reason for D1.

### 5.2 Driver's Android at the pump

- Fuel stops are short and the driver is standing outside. A reading must never block saving: if the model is not downloaded, is busy, or OOMs, the form is the same typed form as R1.
- Failure is silent to the money path and logged in `ExtractionEvidence`.

### 5.3 Employer's iPhone

- **Bank receipts on iPhone are mostly screenshots and PDFs.**
  - PDFKit extracts the text layer.
  - Apple's on-device text recognition reads screenshots. The newer `RecognizeTextRequest` is iOS 18+, and `RecognizeDocumentsRequest` iOS 26+ (H1 Q5). Arabic and Urdu support is not confirmed from an Apple source (H1 Q5), but the money fields are Latin digits.
  - The same Rust templates and checks run on the result.
- **Odometer spot checks (FUEL-015) on iPhone** use A2 through LiteRT for iOS or Core ML (coremltools converts TensorFlow and PyTorch, H1 Q6).
- **Platform differences.** The iPhone's text reader differs from Android's A1, so its pre-fills may differ. The checks and the person's confirmation are the same, so the ledger is not affected. M-6 reports accuracy per platform.

### 5.4 Not on the floor phone

A vision-language model (D1), on-device training, and any reading during driving.

## 6. Measurement plan (for the implementer; every [hyp] above maps to one of these)

**Devices.**
- (a) a Go-edition phone, 1 GB, armeabi-v7a;
- (b) a 2 GB phone, 32-bit build;
- (c) a 3-4 GB arm64 low-mid phone;
- (d) a 6-8 GB mid phone;
- (e) the oldest iPhone the employer app supports.

Each run notes the model and build hash, device, OS, battery temperature at start, and whether the location foreground service is on (it is on for the driver's runs).

| Id | What | How | Pass line (target, revisable with evidence) |
|---|---|---|---|
| M-1 | Runtime and conversion | Convert PP-OCRv5 mobile det and rec: Paddle2ONNX, then onnx2tf to LiteRT. Build the LiteRT selective-operator AAR for face plus A1 plus A2 for arm64-v8a and armeabi-v7a. If conversion fails, use the ONNX Runtime reduced-operator build (P39 H1 3) and check its armeabi-v7a support. `md-x-size` measures base install, runtime and each model | conversion output matches the source model's strings on 200 crops; runtime growth over face-only under 2 MB; base install still under 40 MB |
| M-2 | A2 offline accuracy and quantization | Train on synthetic plus seed set; evaluate float and int8 on held-out M-5 crops per display type | field exact-match int8 within 0.2 points of float; size under 2 MB |
| M-3 | On-device latency, memory, determinism | 200 reads per device (a)-(e) for A1 and A2; p50/p95 latency, peak PSS (`dumpsys meminfo`), OOM and ANR count. The same 200 crops on two different phones compare outputs | the §5.1 targets; zero OOM on (a)-(b); identical strings on at least 99 % of crops across phones (for P-6) |
| M-4 | Heat and battery with location on | 20 consecutive reads during an on-duty session with the location service; battery temperature, thermal status and battery drop against 20 minutes without reads | no thermal throttling status; battery delta within measurement noise of the no-read run |
| M-5 | Seed set and census | Collect and label the §4.3 seed set. Count how many receipts carry a QR code, a text layer (PDFs), Urdu-only money figures, or handwriting | at least 300 per kind before go/no-go; census reported |
| M-6 | Field accuracy and friction in use | On held-out M-5 data and then in a field test: exact-match per field, *invented-value rate* (a pre-filled value wrong above threshold, P39 gap 3), coverage at threshold, edit rate, time-to-save against hand typing, per platform | at most 0.5 % wrong among pre-filled money fields; coverage reported; median time-to-save below typing |
| M-7 | Calibration | ECE (15 bins) before and after temperature scaling per field, per model version (P39 H7 41) | ECE reported; threshold set from M-6's held-out data |
| M-8 | Urdu (later item 10) | Arabic-script recognizer on M-5's Urdu and handwritten slips; character and field exact-match (P39 gap 5) | decides whether item 10 is worth building |

Order: these are **early R1 build tasks**, not a gate for a later update. The user's correction of §8.2 puts the AI in R1.
- **Start in build wave 0:** M-1 and M-5, beside the skeleton; no code needs them (§12).
- **Next:** M-2 and M-7 follow M-5.
- **On the Android lane:** M-3 and M-4 run as soon as that lane builds `md-litert`. They wait for the user's install OK, like the other Android rows.
- **Before release:** M-6 runs on held-out data, and again in the field test.
- **What a result does:** no result stops R1. Each result sets the reader's mode per field kind and phone class (§7.1).

## 7. Releases, and what R1 does where a model fails

### 7.1 Reader modes (my design call; the core rule R-1 to R-3 is unchanged in every mode)

| Mode | What the person sees | What is recorded | Flags |
|---|---|---|---|
| **pre-fill** | proposed fields that passed the checks and the threshold, each beside its crop, each money field confirmed by a tap | accepted values in the record; proposals and outcome in `ExtractionEvidence` | FUEL-039 may be raised from these readings |
| **shadow** | the typed form, as if there were no model | the reading is made and kept in `ExtractionEvidence` (training data, accuracy watch) | none |
| **off** | the typed form | photos and accepted values as always | none |

How the mode is set, per field kind (pump amount, litres, price, odometer, payout amount, date, reference, NIC, licence) and per phone:
1. **By the field's accuracy:**
   - M-6 and M-7 on held-out data, per model version and per platform.
   - Pre-fill when at most 0.5 % of pre-filled fields are wrong at the threshold and coverage is at least 50 % [targets, revisable with evidence]; otherwise shadow.
   - A shadow field moves to pre-fill when a newer model version passes. No app release is needed: the models download after install.
2. **By the phone (self-test):**
   - At first model download the phone reads about 10 reference crops shipped with the model. It checks the exact strings and measures latency and peak memory.
   - Pass: the measured modes apply. Wrong strings, a read over 5 s, or extra peak memory over 120 MB: **off** on that phone [fail lines are hyp, set from M-3].
   - A Go-class phone that fails is a phone where R1 works as it is written today: typed, with all no-model parts on.
3. **At run time:**
   - A single read over 5 s, or a reader error, gives no proposal and the form saves typed.
   - Three failures in a row turn the reader off on that phone until the next model version.
4. **Process isolation (Android):**
   - The reader (LiteRT and the model) runs in a separate app process.
   - So an out-of-memory kill or a native crash in the reader cannot end the driver's duty foreground service.
   - The text lines come back to the main process, where the Rust field logic runs [hyp: the extra memory of a second process is measured by M-3; if it does not fit 1 GB phones, those phones are off by rule 2].
5. **Remote switch:**
   - The signed model manifest (§12.3) carries the mode per field kind and phone class.
   - So we can move a field to shadow or off at once if field data (edit rate, §4.5 drift) shows a problem.
6. **Always on, no model:**
   - PDF text layer and QR codes (PAY-047), with the photo quality check (WF-40).
   - FUEL-040 (re-read on the employer's phone) is on only if M-3's cross-phone agreement passes.
7. **iPhone:** Apple's on-device text recognition, with the same modes per field kind, measured separately for iOS.

No mode is worse than today's typed form, and in every mode a person confirms every money field.

### 7.2 Releases (the user's ruling, §8.2)

| Id | Solution | Release | Rows and rulings it changes (exact text in §11) |
|---|---|---|---|
| P-1 | Ports `TextReader`, `DigitReader`, `PdfText`, `CodeReader`; crate `md-extract`; record `ExtractionEvidence` | R1 | architecture: MODULE-MAP, BUILD-PLAN (§12) |
| P-2 | Photo quality check | R1 | WF-40 new |
| P-3 | Payout pre-fill: text layer and QR codes (no model), screenshots and photos (reader) | R1 | PAY-032, PAY-045, PAY-047 new, OA-7, ADR-006 lines 96 and 263, non-goals |
| P-4 | Pump display, odometer and fuel receipt reading | R1 | FUEL-020, non-goals |
| P-5 | Flag "typed figure differs from the photo reading" | R1 | FUEL-039 new |
| P-6 | The employer's phone re-reads a flagged photo | R1 (on only if M-3 passes) | FUEL-040 new |
| P-7 | Destination-account warning | R1 | PAY-043 |
| P-8 | Notice line and training-data filter | R1 | PRV-004, PRV-032 new |
| P-9 | Onboarding pre-fill (NIC, licence) | R1 | PROF-012 new |
| P-10 | Owner analytics on accepted values (no model) | not ruled; a proposal for a later planner | none now |
| P-11 | Urdu and handwriting, parking-sign text, learned watchdog ranking | later | none now |

Also for the later architecture: ADR-001 OR-14 (LiteRT as a second native library) becomes "one LiteRT adapter for face and readers" (§3.6). P9-5's `md-face-litert` becomes `md-litert` (§12).

## 8. Questions for the user (through the orchestrator)

1. **Teacher.** May a large open AI model run on our own computer, never on the phone and never as a cloud service, to label training photos, with people checking the money labels?
   - Recommended: **yes**. It is not a cloud API, and labelling goes faster and cheaper.
   - Gates: §4.2 and §4.7 (answer A or B). The design works either way.
2. **Release of receipt reading.** Keep model-based reading later, but put the no-model parts in R1?
   - Recommended: **yes**. In R1: P-1 (seams), P-2 (photo quality gate), P-8 (notice line), and the text-layer and QR payout pre-fill of P-3. The pump, odometer, receipt and screenshot reading (P-3 rest, P-4, P-5) ships in the first update after R1, once M-1 to M-6 pass.
   - Gates: the rows in §7.
3. **Training on household photos.** May receipt, pump-display and odometer photos from households be used to improve the readers, with selfies, face photos and identity documents never used?
   - Recommended: **yes, with that exclusion and P-8's notice line**.
   - Gates: §4.3, the data that makes the small models good.

### 8.1 The user's reply (typed directly in this session, 2026-12-05, before 21:20 +05:00)

The user's words: "Yes, we can do that. However, one thing we have to take into consideration is that there are probably distilled models already pre-prepped out there that we might have to simply import, and that would save us a lot of trouble. And also, the AGI solution give me a summary of them in a list."

- **How I read it:** "yes" to Q1-Q3 as recommended. The orchestrator should confirm this reading with the user before the rows of §7 change.
- **The second sentence is a new design constraint.** Import ready-made, already distilled models first; train only where none fits. It is applied in §10.

### 8.2 The user's ruling (binding)

The user's first answer came about 21:24 +05:00 on 2026-12-05, to the orchestrator's question "Did your 'yes' cover all three: the teacher model, the release split and training on photos?". The user answered: "Yes, all three". A few minutes later the user sent a correction, which replaces answer 2: "no wait the ai will be part of the first release". Both were relayed by the orchestrator. So:
1. **Teacher (stands).**
   - A large open teacher model may run on our own computer, never on the phone and never as a cloud service.
   - People check the money labels.
   - This is answer A of §4.2: Qwen2.5-VL-7B or Qwen3-VL-8B, Apache-2.0.
2. **Release (replaced).**
   - Model-based reading is in R1, together with the no-model parts.
   - The measurements M-1 to M-7 are early R1 build tasks (§6).
   - A model that fails its measurement falls back per field kind and per phone (§7.1).
   - The core rule is unchanged: the model only proposes, the app's checks run, and a person confirms every money field.
3. **Training on photos (stands).**
   - Receipt, pump-display, odometer and payout-receipt photos train the readers.
   - Selfies, face-check photos and identity documents never do.
   - The notice line says so.

Below this ruling is called "UR-29": the next free UR number, unless the hand-off session has already taken it.

## 11. Amendments for the definition writer

**When and how to apply.**
- A writer session applies these after the hand-off session finishes its edits to `docs\product\DEFINITION.md`.
- Locations are row ids, with line numbers as read at 2026-12-05 21:24; they may shift.
- "Replace" gives the exact old fragment and the exact new fragment.
- Every new or changed row is R1 and has an acceptance criterion.
- After applying, the writer updates §3's "Counts" per domain and adds the new rows to the R1 summary in §2.

**Architecture side, not the definition writer's:** §12. The ADR-006 text is A-12, for the ADR writer.

| Id | Where (current) | Change (exact) | Release |
|---|---|---|---|
| A-1 | §1.2 table, new row after UR-28 (line 88) | Add: `\| UR-29 \| On-device AI is part of R1 (the user, 2026-12-05: "Yes, all three", then "no wait the ai will be part of the first release", relayed by the orchestrator): (1) a large open model may run on our own computer, never on the phone and never as a cloud service, to label training photos, with people checking the money labels; (2) reading receipts, screenshots, pump displays, odometers and onboarding documents on the phone is R1, together with the parts that need no model (photo quality check, payout pre-fill from a PDF's text layer or a QR code); a model only proposes, the app's checks run and a person confirms every money field; where a model fails its measurement it runs in shadow or off for that field and phone, and the form is typed as before; (3) receipt, pump-display, odometer and payout-receipt photos train the readers; selfies, face-check photos and identity documents never do. \| FUEL-020, PAY-045 to R1; PAY-047, WF-40, PRV-032, FUEL-039, FUEL-040, PROF-012 added R1; PAY-032, PAY-043, PRV-004, OA-7, non-goals amended; design in docs\architecture\EDGE-AI-SOLUTIONS.md. \|` | — |
| A-2 | §1.5 OA-7 (line 105), "Applied" cell | Replace `X3-3 (receipt reading) and X3-4 (gateway as a push payout, decided after the State Bank texts are read) later` with `X3-4 (gateway as a push payout, decided after the State Bank texts are read) later; X3-3 (receipt reading) is R1 by UR-29 (PAY-045, PAY-047, FUEL-020)` | — |
| A-3 | PAY-032 (line 455), Requirement cell | Replace `the employer types amount and date (no receipt reading in R1, PAY-045).` with `the employer types amount and date, or confirms each of them pre-filled from the receipt (PAY-045, PAY-047).` Changed-by cell: append `; UR-29` | R1 |
| A-4 | PAY-045 (line 468), whole row | Replace the row with: `\| PAY-045 \| Receipt reading from photos and screenshots: the phone's on-device reader (FUEL-020's reader on Android, the iPhone's own on-device text recognition) proposes amount, paid date and time, reference, method and bank or app; a proposed field is shown only if it passes the field checks and its calibrated confidence threshold, otherwise it stays empty; the employer confirms each money field; the reading is kept as an extraction evidence record (model version, each proposal, accepted, edited or ignored); each field runs in the mode of FUEL-020 (pre-fill, shadow or off). \| R1 \| OA-7 (ADR-006 X3-3); UR-29 \| On the labelled held-out set a field in pre-fill mode has at most 0.5 % of pre-filled values wrong at the shipped threshold, with coverage reported; a field failing that runs in shadow mode; a field below threshold is empty; no money field is saved without the employer's confirmation; the evidence record holds model version, proposals and outcome; a network capture during reading shows no outgoing call. \| ADR-006 §8 (X3-3); EDGE-AI-SOLUTIONS §3.4, §7.1 \|` | R1 |
| A-5 | after PAY-046 (line 469), new row | Add: `\| PAY-047 \| Payout pre-fill with no model: from a receipt PDF's text layer or a QR code on the receipt, the shared core proposes amount, paid date, reference and bank or app by templates and field rules; the employer confirms each money field; a field the rules cannot read stays empty; a reference already on another live record of the household is refused like a reused receipt and accepted once that record is voided (D-41). \| R1 \| UR-29 \| For a fixture PDF of each supported template the proposed fields equal the fixture's values; a fixture PDF of an unknown layout proposes no wrong field (unread fields empty); each money field needs its own confirmation; a second record with the same reference is refused until the first is voided. \| EDGE-AI-SOLUTIONS §3.1, §3.4 \|` | R1 |
| A-6 | PAY-043 (line 466), Requirement cell | Append before the closing `\|`: ` When a receipt's text shows a masked destination account that does not match the stored payout details, the app warns the employer before saving (UR-29).` Criterion cell: append ` A fixture receipt whose masked account differs from the stored details shows the warning; a matching one shows none.` | R1 |
| A-7 | FUEL-020 (line 327), whole row | Replace the row with: `\| FUEL-020 \| The phone reads the pump display (amount, litres, price per litre), the odometer and the fuel receipt from the driver's in-app photos with an imported, already distilled on-device reader (an own digit reader only where the imported one misses its target); a proposed figure is shown only if it passes the checks (litres times price equals amount within the pump's rounding, price equal to the notified price FUEL-018, odometer not below the previous reading FUEL-003 and within the GPS band FUEL-006) and its calibrated threshold; the driver confirms or types; the driver's phone records the confirmed values and the reading in an extraction evidence record; a reading never blocks saving. Each field kind runs in one of three modes, set per model version and phone and changeable by the signed model manifest: pre-fill (shown for confirmation), shadow (read and recorded, not shown) or off; a field whose held-out accuracy misses its target runs in shadow; a phone whose self-test on reference crops gives a wrong string, a read over 5 s or extra memory over 120 MB runs off; three failed reads in a row turn the reader off on that phone until the next model version; on Android the reader runs in its own process so that its failure cannot stop the duty service. \| R1 \| UR-29 \| On the labelled held-out set (at least 300 images per kind) a field in pre-fill mode has at most 0.5 % of pre-filled values wrong at the shipped threshold, with coverage reported; a proposal failing a check is not shown; with no model, a busy reader, a self-test failure or out of memory the typed form saves as without a reader; a fixture manifest switching a field to shadow stops its proposals without an app update; killing the reader process leaves the duty service running; latency (p95) and peak memory on the reference low-cost phone are measured and reported against 1.5 s per display photo and 60 MB (targets, like FACE-14). \| FUEL-MILEAGE.md:304; EDGE-AI-SOLUTIONS §3.3, §7.1 \|` | R1 |
| A-8 | after FUEL-038 (line 345), new row | Add: `\| FUEL-039 \| When a fuel event's confirmed litres, amount or odometer reading differs from a pre-fill-mode reading of its photo made at capture above the threshold, the employer's phone and the server raise the rule flag "typed figure differs from the photo reading", with both values and the photo crop in the evidence bundle (FUEL-012); the driver's phone raises no flag (OA-12); shadow-mode readings raise none. \| R1 \| UR-29; UR-10 \| A fixture whose confirmed amount differs from an above-threshold pre-fill-mode reading raises exactly this flag on the employer's phone and the server; equal values raise none; a below-threshold or shadow-mode reading raises none; the bundle holds both values and the crop. \| EDGE-AI-SOLUTIONS §3.3 (P-5) \|` | R1 |
| A-9 | after FUEL-039, new row | Add: `\| FUEL-040 \| When the employer opens a fuel flag's bundle, the employer's phone re-reads the display and odometer photos with the same reader version and shows its reading beside the one made on the driver's phone; a difference is shown, never posted; the feature is on only where the cross-phone agreement measurement passed. \| R1 \| UR-29; OR-1 \| For the reference crops the employer phone's reading equals the driver phone's reading for the same reader version on at least 99 % of crops; a fixture difference is shown in the bundle and changes no record; with the measurement failed, the bundle shows no re-read. \| EDGE-AI-SOLUTIONS §3.3 (P-6) \|` | R1 |
| A-10 | after WF-39 (line 418), new row | Add: `\| WF-40 \| Every in-app evidence photo (fuel, odometer, checklist photo steps, receipts, parking sign) gets a capture quality check on the phone with no model: blurred, too dark, glare over the guide box, or the document or display outside the guide box asks for a retake; a photo near-identical to one of the household's recent photos (perceptual hash) is marked on its event as a likely re-shot photo; the person may save anyway, and the event records that the warning was overridden. \| R1 \| UR-29 \| Fixture images that are blurred, dark, glared or out of frame each give their retake prompt and a clean one gives none; a near-duplicate fixture is marked on the event; saving is never refused; an override is recorded on the event. \| EDGE-AI-SOLUTIONS §2 item 5 (P-2) \|` | R1 |
| A-11 | PRV-004 (line 507), Requirement cell | Append before the closing `\|`: ` The notice also states that receipt, pump-display, odometer and payout-receipt photos are used to improve the app's on-device readers, and that selfies, face-check photos and identity documents never are (UR-29).` Criterion cell: append ` The notice text holds that statement in English and Urdu.` | R1 |
| A-12 | ADR-006 line 96 and line 263 (for the ADR writer, not DEFINITION) | Line 96: replace `No OCR of the receipt in R1; amount and date are typed (FUEL-020's OCR is later, \`DEFINITION.md:257\`).` with `Receipt reading is R1 (UR-29): amount and date are pre-filled from a PDF's text layer or a QR code (PAY-047) or by the on-device reader (PAY-045, FUEL-020), and the employer confirms each money field; where the reader is off they are typed.` Line 263: replace `**X3-3. On-device receipt reading (later),**` with `**X3-3. On-device receipt reading (R1 by UR-29; PAY-045, PAY-047),**` | — |
| A-13 | after PRV-031 (line 534), new row | Add: `\| PRV-032 \| Photos used to train the readers are only receipt, pump-display, odometer and payout-receipt images with their confirmed fields; selfies, face-check photos and NIC and licence images are never put in a training set. \| R1 \| UR-29 \| The training export's filter accepts only the four named kinds; a fixture export run over a household with every image kind contains no selfie, face-check, NIC or licence image. \| EDGE-AI-SOLUTIONS §4.3 \|` | R1 |
| A-14 | after PROF-011 (line 593), new row | Add: `\| PROF-012 \| The NIC number, the licence number and the licence expiry date are pre-filled from the onboarding photos by the on-device reader, in the modes of FUEL-020, and confirmed by the driver; a proposal that fails its format check (NIC 13 digits, a valid date) stays empty; the employer still accepts the profile (PROF-002). \| R1 \| UR-29 \| A fixture NIC photo pre-fills its 13 digits; a misread failing the format stays empty; nothing is submitted without the driver's confirmation; with the reader off the fields are typed as before. \| EDGE-AI-SOLUTIONS §2 item 6 (P-9) \|` | R1 |
| A-15 | §5 non-goals (line 704) | Replace `- No on-device OCR of pumps or receipts, accelerometer cross-check,` with `- No accelerometer cross-check,`. Replace `face-model certification or screen-light challenge (FUEL-020, PAY-045, INT-30, INT-20, INT-19, FACE-19, FACE-18: later)` with `face-model certification or screen-light challenge (INT-30, INT-20, INT-19, FACE-19, FACE-18: later)`. Replace ` The app does not read receipts either (PAY-032).` with ` On-device reading of receipts, pump displays and odometers is R1 (UR-29: FUEL-020, PAY-045, PAY-047); no model runs on our server or in a cloud service.` | — |

**Not amended now, left as proposals for a later planner:** P-10 (owner analytics rows) and P-11 (Urdu and handwriting, parking-sign text; WATCH-007 stays as it is).

FUEL-001 and FUEL-003 stay unchanged: the typed entry remains, and FUEL-020 adds the pre-fill on top.

## 12. Build-plan impact (proposals for the plan writer; form of `.harness\build-plan\md-*.json`)

### 12.1 Crates

The count goes from 30 to 32: two new crates, and one renamed. Each needs a MODULE-MAP decision row (AD-3).

| Crate | Layer | Holds | Note |
|---|---|---|---|
| `md-extract` (new) | 1, pure | document classes, templates, field grammars and grammar-constrained CTC decoding, the checks not owned elsewhere (it calls `md-fuel` and `md-ledger` for theirs), confidence policy and modes (§7.1), `FieldProposal`, `ExtractionEvidence`, the photo quality check (blur, dark, glare and in-frame maths on a greyscale buffer) and the perceptual hash; ports `TextReader`, `DigitReader`, `PdfText`, `CodeReader` | untrusted input (text from images and PDFs) |
| `md-docread` (new) | 3, adapter | `PdfText` through `lopdf` (MIT) and `CodeReader` through `rxing` (pure-Rust ZXing port; licence to confirm at the dependency OK), pure Rust, host-buildable | malformed PDFs are refused without panic |
| `md-litert` (rename of `md-face-litert`) | 3, adapter, `unsafe` FFI | the LiteRT C API binding serving `FaceMatcher`, `TextReader` and `DigitReader` on Android; model hash and manifest signature checked before load; reader process entry point | gated Android lane, as `md-face-litert` was. Fallback ONNX Runtime behind the same ports (AS-6) if M-1 shows the PP-OCR models do not convert to LiteRT; then `md-ort` replaces it |

The iPhone needs no Rust reader crate. The Swift shell supplies `TextReader` and `DigitReader` from Apple's on-device text recognition, as a thirteenth foreign trait of `md-ffi` (`PlatformTextReader`; ADR-001 D3 lists twelve). `PdfText` and `CodeReader` come from `md-docread` on both platforms.

### 12.2 Rows (new and changed), in the JSON form of `.harness\build-plan\`

The `expected_M` and `limit_M` figures follow the plan's basis for a Sonnet unit (r57-0173: expected 4 M, limit 10 M). `md-litert` is raised for its three adapters.

New `md-extract.json`:
```json
{ "unit": "md-extract", "phase": "B", "kind": "build", "model": "sonnet",
  "needs": ["md-c-ports"], "expected_M": 4, "limit_M": 10, "skills": ["C", "M", "S"],
  "lane": "domain", "owns": ["md-extract crate modules"],
  "tests": { "crate": "md-extract", "file": "crates/md-extract/tests/it/extract.rs",
    "ids": ["PAY-045", "PAY-047", "FUEL-020", "WF-40", "PROF-012"],
    "ids_source": "R1 id table of docs/architecture/MODULE-MAP.md (one test fn per id, named <area>_<nnn>)" },
  "basis": "r57-0173" }
```

New `md-docread.json`:
```json
{ "unit": "md-docread", "phase": "B", "kind": "build", "model": "sonnet",
  "needs": ["md-c-ports"], "expected_M": 4, "limit_M": 10, "skills": ["M", "S"],
  "lane": "adapter", "owns": ["PdfText and CodeReader adapters"],
  "tests": { "crate": "md-docread", "file": "crates/md-docread/tests/it/docread.rs",
    "ids": ["docread_inv_001", "docread_inv_002", "docread_inv_003", "docread_inv_004"],
    "ids_source": "section 5 \"Invariant tests of units with no R1 ids\" of docs/architecture/MODULE-MAP.md" },
  "basis": "r57-0173" }
```

The docread invariants:
1. Each fixture bank PDF gives its exact text.
2. A malformed or encrypted PDF gives an error, not a panic.
3. A QR fixture decodes exactly.
4. A PDF over the size cap is refused.

`md-litert.json` replaces `md-face-litert.json`:
```json
{ "unit": "md-litert", "phase": "B", "kind": "build", "model": "sonnet",
  "needs": ["md-face", "md-c-ports"], "expected_M": 6, "limit_M": 14, "skills": ["W", "M"],
  "lane": "android", "owns": ["LiteRT FFI adapter: FaceMatcher, TextReader, DigitReader; reader process entry"],
  "tests": { "crate": "md-litert", "file": "crates/md-litert/tests/it/litert.rs",
    "ids": ["litert_inv_001", "litert_inv_002", "litert_inv_003", "litert_inv_004",
            "litert_inv_005", "litert_inv_006", "litert_inv_007", "litert_inv_008"],
    "ids_source": "section 5 \"Invariant tests of units with no R1 ids\" of docs/architecture/MODULE-MAP.md" },
  "basis": "r57-0173", "gated": true }
```

The new invariants 005-008:
- 005: the text reader on fixture crops gives the reference strings.
- 006: the digit reader on fixture crops gives the reference strings.
- 007: a model whose hash or manifest signature fails is refused before load.
- 008: the self-test of §7.1 rule 2 gives the mode its fixture expects.

New `md-x-readers.json` (Android lane, gated):
```json
{ "unit": "md-x-readers", "phase": "B", "kind": "build", "model": "sonnet",
  "needs": ["md-x-android-lib", "md-litert"], "expected_M": 4, "limit_M": 10, "skills": [],
  "lane": "android", "owns": ["on-device reader bench: 200 reference crops, latency, peak PSS, OOM count, cross-phone output log (M-3, M-4)"],
  "tests": { "crate": "xtask", "file": "crates/xtask/tests/it/x_readers.rs",
    "ids": ["readers_inv_001", "readers_inv_002", "readers_inv_003"],
    "ids_source": "section 5 \"Invariant tests of units with no R1 ids\" of docs/architecture/MODULE-MAP.md" },
  "basis": "r57-0173", "gated": true }
```

The bench's own checks:
1. Its log has every field M-3 names.
2. Its crops match the manifest hashes.
3. A run on the emulator completes.

The device figures themselves are evidence rows (P9-6), run on the phones of §6.

**Changed rows**, each adding the R1 ids named to its `tests.ids`:

| Row | Change |
|---|---|
| `md-skeleton` | members `md-extract`, `md-docread`, `md-litert` (rename); `[workspace.dependencies]` adds `lopdf`, `rxing`; the `unsafe_code` override moves from `md-face-litert` to `md-litert` |
| `md-c-ports` | the four reader ports with error enums in `md-extract`'s `ports.rs`, one fake each in `testkit`; `PlatformTextReader` mirrored in `md-core::ports` |
| `md-c-wire` | CBOR schema of `ExtractionEvidence`; the model manifest schema (model id, version, SHA-256, size, licence, minimum app version, modes per field kind and phone class) |
| `md-fuel` | ids `FUEL-039` |
| `md-ledger-book` (owner of PAY-032 and PAY-043) | the reference-uniqueness refusal; ids add the `PAY-043` warning |
| `md-consent` | `PRV-004`'s new notice sentence |
| `md-archive` | model files under a `models/` prefix, content-addressed; the training export with `PRV-032`'s filter |
| `md-server-api` | `GET /v1/models/manifest` (signed) and model download by hash |
| `md-core-driver` | fuel capture with reader and modes; onboarding pre-fill (PROF-012) |
| `md-core-employer` | payout pre-fill (PAY-045, PAY-047 use cases); `FUEL-040` re-read |
| `md-ffi` | reader calls exported; foreign trait `PlatformTextReader` for iOS |
| `md-x-size` | `owns`: "measures base install, LiteRT runtime with the face and reader operator set, each model; fails above 40 MB base" |

### 12.3 Model files and where they are hosted

| File | Source, licence | Size | Shipped in R1 |
|---|---|---|---|
| text detector | PP-OCRv5 mobile det, Apache-2.0 (H1 Q1, H3) | 4.7 MB (Paddle format; converted size measured by M-1) | yes |
| text recognizer (Latin and digits) | PP-OCRv5 mobile rec, Apache-2.0 | 16.5 MB (Paddle format) | yes |
| digit reader | our own, trained only if M-2 shows the imported recognizer misses displays | under 2 MB target | only if needed |
| reader modes and thresholds | ours, from M-6 and M-7 | small | yes |
| self-test reference crops | ours, from M-5 | about 10 crops | yes |
| Arabic-script recognizer | arabic_PP-OCRv5_mobile_rec, Apache-2.0 | 7.9 MB | no (M-8 and later) |
| face models | as FACE-04 and FACE-05 | about 15 MB | yes (existing) |

Hosting and delivery:
- **Where:** our storage host (`md-archive`), content-addressed by SHA-256.
- **Manifest:** listed in a manifest signed with the server key (F11).
- **When:** downloaded after install on first use, like the face model (ADR-001 D10). This works for Play and direct-download installs alike.
- **Check:** the phone verifies the hash and the signature before loading.
- **Version:** every proposal records the model version.
- **Licences:** the Apache-2.0 notices go into the app's licence screen.

### 12.4 Models lane

This lane is outside the cargo workspace and is not a kit unit. Its work is Python, in a `models\` folder with its own lock file. These rows are planned like evidence rows: each has its own check and none is landed by `kit-unit`.

| Row | Does | Needs | Kind, model |
|---|---|---|---|
| `md-m-convert` (M-1) | download PP-OCRv5 mobile det and rec; Paddle2ONNX, then onnx2tf to LiteRT; strings on 200 crops equal the source model's; write the manifest entries | the user's OK for download item D5 | build, Sonnet |
| `md-m-seed` (M-5) | the seed set: our testers photograph at least 300 per kind on low-cost phones; the teacher pre-labels; people check money labels | phones and people; D6 for the teacher | operations (people), with a Sonnet `run` for the labelling script |
| `md-m-teacher` | run Qwen2.5-VL-7B (or Qwen3-VL-8B) locally on a 24 GB GPU to pre-label | D6 (weights about 16 GB) and the GPU machine | run, Haiku for the script run; Sonnet where judged |
| `md-m-calibrate` (M-2, M-6, M-7) | exact-match per field, float against int8, temperature scaling, thresholds, modes file | `md-m-convert`, `md-m-seed` | run (judged), Sonnet |
| `md-m-digits` (conditional) | train the own digit reader on synthetic plus seed crops, int8, re-run `md-m-calibrate` | `md-m-calibrate` showing displays fail | build, Sonnet |

New download-list items for BUILD-PLAN §8 (the user's OK is needed, as D1-D4):
- **D5:** PP-OCRv5 mobile det and rec weights, Paddle2ONNX, onnx2tf, and a Python toolchain with a lock file.
- **D6:** the teacher's weights and a GPU machine (own or rented).
- **The D1 cargo fetch adds `lopdf` and `rxing`.**

### 12.5 Place in the parallel split (BUILD-PLAN §2)

| Wave | Change |
|---|---|
| 0 | the models lane starts beside `md-skeleton` (no code needs): `md-m-convert` and `md-m-seed` at once, once D5 and D6 are OK |
| 2 | `md-c-ports` and `md-c-wire` carry the new ports and schemas (still two parallel units) |
| 3 | `md-extract` joins the domain units, and `md-docread` joins the adapter units. Wave 3 becomes 26 domain and 9 adapter units, all parallel; no file is shared with another unit |
| 4 | `md-core-driver` and `md-core-employer` take the reader use cases |
| 5 | `md-ffi` takes the new exports and the foreign trait |
| held (Android) | `md-litert` (renamed), `md-x-size` (changed), `md-x-readers` (new); they still wait for the user's install OK (D3, D4) |
| before release | `md-m-calibrate` sets the modes file from M-6 and M-7 on held-out data, and the field test repeats M-6. R1 ships whatever the modes are (§7.1) |

## 10. Import first: ready-made distilled models (the user's constraint, §8.1)

Source: `.harness\units\P41-collect-H3-ready-models.md` (H3; about 14 web calls; partial). The rule is **import what exists, test it on our data (M-5, M-6), and train only where it fails.**

| Need | Ready-made model | Already distilled? | Format, size, licence | Verdict |
|---|---|---|---|---|
| A1 text detection | PP-OCRv5 mobile det (PaddlePaddle on Hugging Face); ONNX copies in `monkt/paddleocr-onnx` and RapidOCR | **yes** for the family: PP-OCRv3 detection was distilled by CML from a 124 M teacher into a 3.6 M student, 85.4 % Hmean (paper, self-reported). Distillation for v4/v5 is not verified | 4.7 MB Paddle format; ONNX available; Apache-2.0 | **import** |
| A1 text recognition, Latin and digits | PP-OCRv5 mobile rec; ONNX copies as above | PP-OCRv3 recognition used U-DML distillation; v5 not verified | 16.5 MB Paddle format; Apache-2.0 | **import**; fine-tune only if M-6 fails on thermal receipts |
| Urdu and Arabic script (later item 10) | arabic_PP-OCRv5_mobile_rec; an ONNX copy in `monkt/paddleocr-onnx`, whose card lists Urdu | not stated | 7.9 MB Paddle format; Apache-2.0; no accuracy on the card | **import for M-8**; no Urdu-specific small model found |
| A2 pump display and odometer digits | `seven-segment-ocr` (GitHub, float16 TFLite) | no | **no licence file**, so it cannot be shipped | **first test the imported A1 recognizer on display and odometer crops** (M-2); train our own A2 only if it misses the target |
| Receipt field extraction (KIE) | Donut fine-tuned on CORD (MIT) | no | far above 100 MB (inferred; size not stated) | **not imported**: too big for the floor phone; rules and templates (§3.2) instead |
| Document corners, blur | no licensed ready mobile model found; packages with an MIT licence use classical image code | — | — | classical code (item 5), no model |

What this changes in the design:
- **A1 becomes an import, not a training job.** The PaddleOCR mobile models are themselves the product of distillation from large teachers, which is what the user described. Size: about 21 MB in Paddle format (4.7 + 16.5), so §5.1's "under 20 MB" becomes about 25 MB with A2 [hyp: ONNX or LiteRT size, measured by M-1].
- **Training shrinks to two cases:** A2 digits, and only if the imported recognizer fails on displays; and fine-tuning A1, only if field accuracy on our receipts misses M-6. The teacher (Q1) is then needed only for those.
- **M-1's conversion question remains:** ONNX copies exist, so ONNX Runtime is the shortest route; LiteRT needs onnx2tf, unproven for these models (H1 Q2).
- **Licence:** every model shipped must have a licence file; the seven-segment model is excluded for that reason. Each model's licence is rechecked at download (Apache-2.0 for the PaddleOCR family).

Not covered by H3 (budget): EasyOCR mobile, MMOCR, LayoutLM and LiLT small receipt models, blur-detection models; the RapidOCR docs page failed (404).

## 9. Gap collect run by this session

Meter read 2026-12-05 21:15 (5-hour 62 %, weekly all models 81 %) in its own message. Then two Sonnet `collect:` helpers (general-purpose type with the lean-collect body, ORCHESTRATION §16 C14), each `token limit 5 M (expected about 3.2 M, basis hc1-0110)`:
- H1 (OCR licences and conversion, Rust OCR crates, 32-bit, iOS): done; 85.5 K tokens by the notification. Failed pages: Apple `VNRecognizeTextRequest` (no content), LiteRT iOS (404). Not found: RapidOCR sizes and licence, PP-OCRv4 weight licence, ORT iOS size, PP-OCR-to-TFLite evidence.
- H2 (text-layer PDFs in Rust, Pakistani payment receipt fields, templates against learned models, open teacher models, seven-segment reading): done; 111.6 K tokens by the notification.
  - Headline facts are used in §3.1, §4.2 and §4.7.
  - **Payment receipts:** no official field list was found for Raast, JazzCash or Easypaisa. Partial fields seen: reference, amount, date-time, bank name, and an image receipt or share feature. Language and masked account were not found, so P-3's templates and P-7 rest on M-5's census.
  - **Templates:** they are brittle per layout and need one per layout. No pure-template baseline was found; one one-shot template paper self-reports 86.4 % on 595 invoices (H2 Q3).
  - **Digits:** isolated digits are about 99 % (self-reported); odometer reading in the wild had 17.5 % digit error (H2 Q5). This supports the guide box and the range prior.
  - Failed pages: PMC TRODO, the DLSU PDF (403), the Qwen3-VL report, Apple PDFKit, and the Qwen2.5 licence URL (404).
- H3 (ready-made distilled models to import, on the user's constraint of §8.1): meter read in its own message before 21:20 (5-hour 66 %, weekly 81 %; clock not copied at the reading); same limit line. Done, partial; 76.8 K tokens by the notification; used in §10.

Files read for this step beyond step 1: the three helper files' headline answers (as returned). Nothing installed, downloaded or run apart from shell reads and the clock.

DONE 2026-12-05 21:29:22 +0500 (AI in R1 per the user's correction; §7 modes and fallback, §11 amendments all R1, §12 build-plan impact)
