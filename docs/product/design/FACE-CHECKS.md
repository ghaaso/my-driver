# My Driver: face checks (design paper)

- Domain: selfies and on-device face checks of the driver (brief `archive\docs\plan\briefs\P24-step2.md`; id prefix `FACE-`).
- Machinery only (X1, `docs\plan\product-timeline.md:91`): no screen is designed; screens are named as consumers.
- Written 2026-12-05 by the successor of the learner `analyse: P24 learn-face-checks`. The learner made every decision; this paper writes them up and changes none.

## 0. Conventions

**Files cited** (short names used below):

| Short | Path |
|---|---|
| ST | `archive\.harness\P24-STATE.md` (the learner's decision record; D1-D12 are its decisions) |
| LR | `docs\learning\P24-learning-record.md` ("LR n" = item n of "What I now hold", L32-L122; "R n" = row n of its resource table, L17-L26) |
| TL | `docs\plan\product-timeline.md` (the user's answers A1-A12 at L77-L88, rules X1-X3 at L91-L93) |
| EI | `archive\docs\scout\ems-feature-inventory.md` |
| ML | `docs\research\market-landscape.md` |
| PL | `docs\product\EMS-PORT-LEDGER.md` |
| GS | `docs\product\EMS-GAP-SCAN.md` |

**Status markers** (DOC §6 L155):
- `[user]`: the user's answer or rule (TL §3.0).
- `[verified]`: the cited line was read in this run.
- `[web, P24]`: fetched by the learner in its own run and held through its record; not fetched again here.
- `[inferred]`: designed by the learner from the learning (ST L11: every decision is inferred unless marked).

**Who decided.** Every choice below is the learner's (ST D1-D12). Where ST is silent this paper says so and carries the point to Appendix D as "Assumes ...; if not: ..." for P08; it decides nothing new.

## 1. What the face check is for

**One-to-one presence check of the enrolled driver, never identification** (ST:15-20, D1) `[inferred]`.
- At shift start, and at optional employer-set re-checks, the driver's phone verifies that the person in front of the camera is the driver enrolled on that phone.
- The result is a timestamped attendance signal with evidence.
- It is ported from EMS's selfie signal: "A front-camera selfie on each punch, uploaded later, is best-effort corroboration and never a gate" (EI:391) `[verified]`; and the selfie pipeline, where "Face recognition was dropped because of biometric consent and storage law" (EI:746) `[verified]`.
- A9 puts selfies and face recognition back in scope, with the false-reject lockouts and the legal risk handled (TL:85) `[user]`.
- Why it matters: it stops the phone or the job being handed to someone else (ML:376: "Stops handing the phone or job to someone else; but Uber India shows false-reject lockouts, so the employer, not an algorithm, must be the fallback") `[verified]`.

Rejected (ST:17-19):
- A 1:N search across drivers or households. False-positive differentials grow in 1:N (LR 20); it is identification in law (LR 23); and A6 says households never see each other (TL:82).
- Using the check to recognise anyone else.

## 2. The design

### 2.1 Where it runs: on the driver's phone only (D2)

ST:22-27 `[inferred]`.
- Detection, liveness and matching run on the device. Images and templates never leave the phone; the one exception is the evidence photo (§2.7).
- Rejected:
  - Azure Face liveness and verification (R6) and AWS Rekognition Face Liveness (R7): third-party cloud APIs, excluded by A7 (TL:83) `[user]`.
  - Matching on the product's own server: server load and storage (A7, A10, TL:83, TL:86), and biometric data moved off the phone (LR 24).
- The phone is the driver's own (A3, TL:79) `[user]`; the driver app is Android (A2, TL:78). The employer app (Android and iPhone) does no face processing: it confirms enrolment, sets the mode and resolves flags (§2.4-§2.6).

### 2.2 The pipeline on the phone (D3, D4, D5)

**Detection and landmarks (D3, ST:29-38)** `[inferred]`, figures `[web, P24]`:
- MediaPipe BlazeFace short-range: 128x128 fp16 input, a box and 6 keypoints; 2.94 ms on a Pixel 6 CPU (LR 2).
- MediaPipe Face Landmarker: 478 points, 52 blendshapes, a 4x4 pose matrix (LR 2). Its outputs drive alignment, the pose limits, the quality gates and the liveness challenges.
- Inference on LiteRT CPU (XNNPACK default), single-threaded by default.
- No GPU delegate: the tiny model ran slower on GPU (2.94 vs 7.41 ms), and split CPU/GPU graphs are often slower than CPU alone (LR 2, LR 16).
- The Rust core reaches the runtime through its C API (A11, TL:87; ST:38 marks this inferred).
- Rejected:
  - ML Kit face detection: a closed model; its unbundled path depends on Google Play services (A7 prefers skipping Google services); its 6.9 MB bundled cost buys nothing beyond the landmarker (LR 3).
  - ONNX Runtime as the first runtime: a 7.5 MB custom build against LiteRT (LR 17). Kept as the fallback for a model with no LiteRT form.

**Alignment and matching (D4, ST:40-51)** `[inferred]`:
- Alignment by a similarity transform from the landmarks, not eye roll only: two-point eye alignment fixes only roll (LR 4).
- One MobileFaceNet-class embedding model trained with an angular-margin loss: 112x112 aligned input, 128-512 dimensions, int8 or fp16, a target of no more than 5 MB.
- Cosine similarity against one threshold, fixed per model version and set from labelled mated and non-mated pairs (LR 6). It is not a per-group or per-employer value (LR 6, LR 7, LR 20).
- Operating-point targets, from the FIDO BCC bars (LR 10) `[inferred]`: FMR at most 1:10,000 with FRR at most 5% per transaction.
- The exact model is chosen in the build, after a licence check and measurement.
- Rejected:
  - ArcFace ResNet at full precision: about 133 MB of float weights, too big for low-cost phones (LR 5, LR 17).
  - FaceNet or VGG-Face: older and larger (LR 5).
  - A threshold the employer can tune: FMR and bias would vary per household and could not be justified (LR 7, LR 20).

**Liveness (D5, ST:53-63)** `[inferred]`:
- Each check draws a random sequence of 2-3 actions (turn the head left or right, blink, look up), read from the landmarker's pose and blendshapes and timed against a per-check nonce.
- One passive presentation-attack model (MiniFASNet-class, 80x80, LR 14) scores the frames.
- Both must pass.
- No standard level is claimed: nothing here is certified (LR 11, LR 14). Certified testing is FACE-19 (later).
- Rejected:
  - Passive only: Level A attacks include replayed photos and single-photo deepfakes (LR 12, LR 14).
  - The screen-colour light challenge as the main method: it fails in bright light (LR 14), and drivers check in outdoors and in cars. Kept as an optional extra indoor signal (FACE-18, later).
  - Cloud liveness: A7.

### 2.3 Enrolment (D7, ST:78-88)

`[inferred]`:
- Enrolment runs on the driver's phone and needs the employer's confirmation in the employer app: a one-time code shown in person, which the employer sees at the time the selfie is taken. This anchors that the enrolled face is the hired driver.
- Quality gates from the landmarker:
  - exactly one face;
  - face at least 200 px, with at least 100 px between the eyes (LR 22, from Azure's guidance);
  - |yaw| and |pitch| at most 20°;
  - eyes open, mouth closed;
  - exposure and blur checks.
- 3-5 captures; their templates are averaged.
- Failure to enrol is declared after 3 failed enrolment transactions (LR 22, FIDO); the driver then goes to the non-biometric path (§2.5, §2.8).
- Re-enrolment is allowed at any time with the employer present, and is required on a model change (FACE-16).
- Consent (§2.8) comes before enrolment.
- Rejected:
  - Self-enrolment with no witness: the driver could enrol a stand-in.
  - Enrolment from an ID-document photo: A7, and a quality mismatch (R5).

### 2.4 One check, step by step (D5, D8)

From ST:53-57 and ST:90-101 `[inferred]`; the order of the steps is this paper's reading of those lines.

1. A check window opens: at shift start, or at one of the employer's random re-checks (§2.6).
2. The mode set by the employer decides what runs: off (no check; the employer-confirmed manual check-in), selfie evidence only, or on-device match.
3. In on-device match mode, a **transaction** is up to 3 attempts within 30 s, with quality guidance (LR 8: verification is counted per transaction; FIDO under 30 s; LR 22).
4. Each attempt runs the random action challenge and the passive model (both must pass), then the 1:1 match against the enrolled template.
5. Pass: the check is recorded as verified (§2.7 record).
6. At most 5 attempts per check window (LR 10, the FIDO IdV rate limit).
7. After that, the biometric path locks **for that window only**, and the app raises "face check could not verify" to the employer with the attempt log.
8. The employer resolves it with a manual presence confirmation in the employer app (seen in person, or by call). The check is recorded as "verified by employer".
9. A failed face check is a flag; by itself it is never a pay-deduction prompt; under A8 the employer decides (ST:96; see Appendix D AS-1).

Rejected (ST:102-105):
- A hard lockout after N fails, the false-reject lockout trap: Uber's selfie check, where "nearly half of 150 surveyed Indian drivers reported lockouts from selfie problems" (ML:104) `[verified]`, and ML:376 `[verified]`. It denies work over a model error (LR 25).
- An automatic deduction on a fail: A8 (TL:84) `[user]`.
- Unlimited retries: they invite brute-force replay (LR 15).

### 2.5 What the employer configures, and what nobody configures (D8)

ST:97-101 `[inferred]`. Per driver, the employer sets:
- the mode: off / selfie evidence only / on-device match;
- when the check runs: shift start, plus 0-N random re-checks;
- whether evidence photos are kept (§2.7).

The match threshold and the attempt limits are **not** configurable (D4, D8).

The "off" mode is what keeps the non-biometric alternative real (§2.8, ST:114).

### 2.6 Templates and images on the phone (D6, ST:65-76)

`[inferred]`:
- The enrolment template is encrypted with an Android Keystore key, hardware-backed where the phone has it, and bound to the app (LR 18).
- Raw enrolment frames are deleted once the template exists (LR 24).
- Each check's probe template and frames are deleted right after the decision (LR 24: "Delete intermediate templates immediately after the match decision").
- The template never goes to the employer, the server or the backup.
- Withdrawing consent or uninstalling deletes it.
- The one exception is the **evidence photo**: one low-resolution probe frame, kept only for a flagged check, only where the employer turned evidence photos on and the driver consented (D9). Its retention is §2.7.
- Rejected:
  - A central template store: EDPB 3/2019 wants templates "on an individual device kept by the user and under his or her sole control" (LR 24); it adds server cost (A7); and it is a breach target.
  - Android BiometricPrompt as the face check: it verifies the phone owner's enrolment, which the driver controls; many low-cost phones' face unlock is Class 1, which apps cannot use (LR 10, LR 18).

### 2.7 Records and retention (D10, ST:118-123)

`[inferred]`:
- Each check writes a small local record: time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome.
- The record is kept with attendance for 2 years (A10, TL:86) `[user]`.
- No biometric template or raw frame is ever in a record.
- Evidence photos: the learner proposes keeping them until the employer closes the flag, plus 30 days, then deleting them. This is a proposal against A10's 2 years (P1, §4), so it is not applied here; Appendix D AS-3 states what holds until the user rules.

### 2.8 Consent and the non-biometric alternative (D9, ST:108-116)

`[inferred]`; the legal frame is GDPR and EDPB, used as the reference model (LR 23, LR 24); Pakistan's law was not studied (Appendix D, legal risk L-1).
- Before enrolment the driver gives separate, explicit, demonstrable consent in the app, for the stated purpose and retention.
- Withdrawal is as easy as giving consent; it deletes the template and moves the driver to the alternative.
- The alternative is an employer-confirmed manual check-in, at no cost or penalty to the driver (LR 24: "without restraints or additional cost").
- The consent record and the decision log are kept; biometric data is not.
- Employer and driver is a power imbalance (LR 23, Recital 43), so the alternative must stay real; this is why the mode includes "off".
- Rejected: biometric check-in as a condition of the job (LR 23, LR 24).

### 2.9 Device integrity without Play Integrity (D11, ST:125-131)

`[inferred]`:
- Camera frames are taken only from the camera2/CameraX pipeline inside the app.
- The liveness nonce is bound to the frames and the timing.
- Rooted, emulator and virtual-camera heuristics run; a failed heuristic is recorded as a flag, not a block.
- Whether to add Play Integrity is left to P09's A7 trade-off (TL:83). Without it, injection by a driver who controls a rooted phone is not prevented (LR 13). The check is a deterrent and evidence, not proof (Appendix D, R-1).

### 2.10 Bias and calibration (D12, ST:133-138)

`[inferred]`:
- The threshold and the presentation-attack model are calibrated and tested on a crew drawn from the launch population (A1, Pakistan, TL:77): 25-40% in each Monk band (1-3, 4-6, 7-10) and each age band, 40-60% of each gender (LR 21).
- Pass: FRR under 6% per group at the one threshold. FMR and FNMR are both reported per group (LR 7, LR 21).
- Low-light and harsh-sun capture are tested as separate conditions (LR 19).
- Why: false positives vary 10-100x by region of birth and 2-5x by gender in NIST's study (LR 20); "the system owner [must] know their algorithm" on operational images (LR 20).

### 2.11 EMS rows this paper owns

The port ledger and the gap scan are DONE (PL last line `DONE 2026-12-05 16:33:49 PST`; GS last line `DONE 2026-12-05 15:04`) `[verified]`. Rows whose owner is P24:

| Row | EMS item (verified line) | Ledger verdict | Where this paper covers it |
|---|---|---|---|
| S6-05 (PL:235) | Selfie per punch, best-effort, never a gate; `flag_no_selfie`; selfie-gaps report, 14-day lookback (EI:391) | port with changes, R1 | Mode "selfie evidence only" (FACE-01); "never a gate" kept (§2.4 step 9). The row itself (selfie "uploaded later", flag, 14-day report): **moved to later**: needs a decision: P08 or the user. Its upload conflicts with D2 ("Images and templates never leave the phone", ST:23) (Appendix D, LT-1) |
| B5.7 (PL:482) | Selfie pipeline: path, 5 MiB cap, verified on complete, 24 h grace; face recognition dropped for consent and storage law (EI:746) | port with changes, R1 | Face recognition back in scope under A9 with D2, D6, D9 (ledger C-03, PL:608). The pipeline (storage path, cap, verified on complete, grace): **moved to later**: needs a decision: P08 or the user. It is an upload pipeline, which conflicts with D2 (ST:23), and "face recognition dropped" conflicts with D1 and A9 (Appendix D, LT-2) |
| S3-31 (PL:159) | Selfie by default dropped or kept as an employer option (EI L258) | port with changes, R1 | Employer-configurable mode (FACE-01) |
| S3-04 (PL:132) | Selfie-gap list for the employer (EI L198) | port with changes, R1 | **R1, carried from the ledger's verdict** (no ST decision conflicts): FACE-20 |
| G-38 (GS:78) | Selfie is a pointer pending to uploaded; punch stays valid; 5 MB cap; 24 h grace over 14 days; only mobile punches owe evidence. "Matching is new design" | port with changes, R1 | Matching: §2.2. The row itself (pointer pending to uploaded, size check, grace): **moved to later**: needs a decision: P08 or the user. It is an upload pipeline, which conflicts with D2 (ST:23) (Appendix D, LT-3) |

Other rows that consume this paper's output: G-02 (GS:42, the pay document carries the evidence flags, including `no selfie`; owner P26), B7.7 (PL:509, per-day evidence with selfie thumbnail; owner P22), MV-4 (PL:65; owner P22).

## 3. From the learning

Each main choice and the learning-record items (LR n) and resource rows (R n) it rests on. All `[web, P24]` except R9 and R10, which the learner read itself as PDF text (LR L141).

| Choice | Learning items | Resources |
|---|---|---|
| D1 1:1 presence check, never identification | LR 1, 7, 20, 23 | R2, R8, R10 |
| D2 everything on the phone | LR 18, 24 | R4, R6, R7, R9 |
| D3 BlazeFace + Face Landmarker on LiteRT CPU, not ML Kit | LR 2, 3, 16, 17 | R1, R3 |
| D4 quantised embedding, cosine, one fixed threshold | LR 4, 5, 6, 7, 9, 10, 16, 20 | R2, R3, R5, R6, R10 |
| D5 random action challenge + passive model | LR 11, 12, 13, 14 | R2, R4, R5, R6, R7 |
| D6 template on the phone, encrypted; raw data deleted | LR 5, 18, 24 | R2, R4, R9 |
| D7 employer-witnessed enrolment with quality gates | LR 19, 22 | R4, R5, R6 |
| D8 retry, rate limit, human fallback, no lockout | LR 7, 8, 10, 15, 19, 25 | R5, R6, R7, R10 |
| D9 consent and a real alternative | LR 23, 24 | R8, R9 |
| D10 records without biometric data | LR 24 | R9 |
| D11 integrity heuristics; attestation left to P09 | LR 13 | R4, R5, R6, R7 |
| D12 per-group calibration and test | LR 19, 20, 21 | R5, R6, R10 |

## 4. Proposals (X3)

The learner's proposals (ST:190-194). None is applied; each goes to the orchestrator, who may put it to the user.

- **P1.** Keep evidence photos only until the flag closes plus 30 days, not with the 2-year attendance records (D10). It changes A10 for this data class. Reason: the EDPB favours deleting raw data (LR 24).
- **P2.** State in the product's terms, to employers and drivers, that the face check is evidence for the employer, never an automatic decision (A8, LR 25).
- **P3.** One check per shift by default, with random re-checks off by default, to save battery and friction (X2).

## Appendix A. Requirements

| Id | Requirement (one testable sentence) | Release | Source (path:line) | Depends on |
|---|---|---|---|---|
| FACE-01 | The employer sets, per driver, the face-check mode (off / selfie evidence only / on-device match), when it runs (shift start plus 0-N random re-checks) and whether evidence photos are kept. | R1 | ST:97-100, ST:144; TL:85; PL:159; PL:235 | A9 |
| FACE-02 | Before enrolment the driver gives separate, explicit, recorded consent for the stated purpose and retention; withdrawal is as easy, deletes the template and moves the driver to the employer-confirmed manual check-in at no cost or penalty. | R1 | ST:108-115, ST:145; LR 23, LR 24 | A9, FACE-09 |
| FACE-03 | Enrolment on the driver's phone starts only after the employer confirms with a one-time code shown in person, passes the quality gates (one face; face >= 200 px, >= 100 px between the eyes; abs(yaw), abs(pitch) <= 20°; eyes open, mouth closed; exposure and blur), averages 3-5 captures, and declares failure to enrol after 3 failed enrolment transactions. | R1 | ST:78-84, ST:146; LR 22 | A2, A3, FACE-02 |
| FACE-04 | Face detection and landmarks run on the phone with BlazeFace short-range and Face Landmarker on LiteRT CPU, single-threaded by default, with no GPU delegate and no ML Kit. | R1 | ST:29-37, ST:147; LR 2, LR 3, LR 16 | A7, X2 |
| FACE-05 | Matching is 1:1 on the phone: one quantised MobileFaceNet-class embedding (112x112 input aligned by a similarity transform, 128-512 dimensions, <= 5 MB), cosine similarity, and one threshold fixed per model version from labelled mated and non-mated pairs, aiming at FMR <= 1:10,000 with FRR <= 5% per transaction. | R1 | ST:40-46, ST:148; LR 4-LR 7, LR 10 | A7, FACE-04 |
| FACE-06 | A check passes liveness only if both a random sequence of 2-3 landmark actions timed against a per-check nonce and a passive presentation-attack model (80x80) pass. | R1 | ST:53-57, ST:149; LR 12-LR 14 | FACE-04 |
| FACE-07 | The enrolment template is encrypted with an Android Keystore key (hardware-backed where present), stays on the driver's phone and never reaches the employer, the server or a backup; raw enrolment frames are deleted once the template exists and probe templates and frames right after each decision; withdrawal or uninstall deletes the template. | R1 | ST:66-71, ST:150; LR 18, LR 24 | A3, A7 |
| FACE-08 | A transaction is at most 3 attempts within 30 s; a check window allows at most 5 attempts; after that the biometric path locks for that window only and the employer receives "face check could not verify" with the attempt log. | R1 | ST:92-94, ST:151; LR 8, LR 10 | FACE-09 |
| FACE-09 | The employer resolves a flagged check with a manual presence confirmation (in person or by call), recorded as "verified by employer". | R1 | ST:95, ST:152; ML:376 | A2 |
| FACE-10 | A face-check failure is a flag and never triggers a deduction prompt by itself. | R1 | ST:96, ST:104, ST:153 | A8 (AS-1) |
| FACE-11 | Each check writes a local record (time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome), kept with attendance for 2 years, holding no template or raw frame. | R1 | ST:120-122, ST:154 | A10 |
| FACE-12 | An evidence photo (one low-resolution probe frame) is kept only for a flagged check, only where the employer enabled evidence photos and the driver consented, and is deleted on the retention in force (AS-3). | R1 | ST:72, ST:121, ST:155 | FACE-01, FACE-02, P1 |
| FACE-13 | Frames come only from the app's camera2/CameraX pipeline, the nonce is bound to frames and timing, and root, emulator and virtual-camera heuristics are recorded as flags, never blocks. | R1 | ST:127-129, ST:156; LR 13 | A7 |
| FACE-14 | The model bundle is no more than about 15 MB in all, and the decision latency target is under 1 s on the reference low-cost phone (a target, to be measured). | R1 | ST:157; LR 17 | R-2 |
| FACE-15 | Before launch, threshold and presentation-attack model are calibrated and tested on a launch-population crew (25-40% per Monk band and age band, 40-60% per gender), with FRR under 6% per group at the one threshold, FMR and FNMR reported per group, and low light and harsh sun as separate conditions. | R1 (before launch) | ST:135-137, ST:158; LR 19-LR 21 | A1 |
| FACE-16 | Every template and check record carries the model version, and a model change requires re-enrolment with the employer present. | R1 | ST:84, ST:120, ST:159 | FACE-03 |
| FACE-17 | Play Integrity or other attestation is added if P09's A7 trade-off adds it. | later | ST:130, ST:160 | A7, P09 |
| FACE-18 | A screen-light challenge is added as an extra indoor liveness signal. | later | ST:60, ST:161; LR 14 | FACE-06 |
| FACE-19 | Presentation-attack detection is tested for certification (ISO/IEC 30107-3 at an accredited lab). | later | ST:62, ST:162; LR 11 | FACE-06 |
| FACE-20 | When the employer enables selfies for a driver, missing selfies are listed for the employer (the selfie-gap list). | R1 | PL:132 (S3-04, the ledger's verdict "port with changes, R1": "Missing selfies are listed when the employer enables selfies"); EI L198 | FACE-01, A9 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by | Retention suggested |
|---|---|---|---|---|
| Face-check settings (per driver) | mode; schedule (shift start, 0-N random re-checks); evidence photos on/off | employer (employer app) | employer; driver `[inferred]` | not set by ST (AS-2) |
| Enrolment confirmation code | one-time code | employer app | employer and driver, in person | single use `[inferred]` |
| Consent record | given / withdrawn, purpose, retention, time | driver (driver app) | driver; employer `[inferred]` | kept (ST:113); length not set by ST |
| Enrolment template | encrypted embedding, model version | driver app, on the driver's phone | nobody (the app on that phone only) | until withdrawal, uninstall or re-enrolment (ST:71, ST:84) |
| Raw enrolment frames | images | driver app | nobody | deleted once the template exists (ST:68) |
| Probe template and frames | embedding, images | driver app | nobody | deleted right after the decision (ST:69) |
| Face-check record | time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome | driver app | driver; employer with attendance `[inferred]` | 2 years with attendance (ST:120, A10) |
| Attempt log of a flagged check | attempts and their outcomes | driver app | employer, when flagged (ST:94) | with the check record `[inferred]` |
| Employer presence confirmation | "verified by employer", in person or by call | employer app | employer; driver `[inferred]` | with the check record (ST:95, ST:120) |
| Evidence photo | one low-resolution probe frame | driver app, flagged checks only | employer `[inferred from D2's exception]` | AS-3 (P1 proposes flag close + 30 days) |
| Integrity flags | root, emulator, virtual camera results | driver app | employer, as a flag `[inferred]` | with the check record `[inferred]` |
| Model bundle | detector, landmarker, embedding and presentation-attack models; model version | product (app release) | nobody | per app version |

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Face detection and landmarks | MediaPipe BlazeFace + Face Landmarker on LiteRT CPU, in the app | ML Kit unbundled (Google Play services); Azure Face | On device, LiteRT (D3) |
| Inference runtime | LiteRT through its C API from the Rust core; ONNX Runtime as fallback | none needed | LiteRT (D3; binding AS-6) |
| 1:1 matching | On-device embedding and cosine threshold | Azure Face verification; AWS Rekognition; own server | On device (D2, D4) |
| Liveness | Random action challenge + passive model on device | Azure Face liveness (R6); AWS Rekognition Face Liveness (R7) | On device (D5) |
| Template protection | Android Keystore, hardware-backed where present | central template store | Keystore on the phone (D6) |
| Device integrity | In-app camera pipeline, nonce binding, root/emulator/virtual-camera heuristics | Play Integrity (Google) | Heuristics now; Play Integrity left to P09's A7 trade-off (D11, FACE-17) |
| Employer sees a flag, attempt log or evidence photo | The product's own channel (chosen by P09) | Push (Google's notification service; A7 skip if possible) | Not decided by ST: P09 (A7, TL:83) |
| Certified attack testing | none (no level claimed) | an accredited lab (an outside service, not a cloud API) | later (FACE-19) |

## Appendix D. Assumptions and open risks

### Assumptions (points the answers leave open)

- **AS-1 (A8 and face flags).** Assumes A8's "confirm to deduct their pay" prompt (TL:84) is meant for evidence such as fuel gaps and need not be raised by an unverified face check alone, as D8 decides (ST:96). If not: FACE-10 becomes a proposal (X3), and a face flag carries A8's deduction prompt after the employer's manual confirmation fails.
- **AS-2 (selfie-evidence mode).** Assumes P08 or the user fixes how mode "selfie evidence only" captures, stores and shows the selfie, the retention of the settings, and whether D9's consent covers this mode (a raw photo alone is not biometric data, LR 23). ST decides the mode exists but none of these points. The EMS rows behind it are settled as follows (§2.11): S3-04 is R1 (FACE-20); S6-05, B5.7 and G-38 are moved to later (LT-1 to LT-3). If not fixed: in R1 the mode has the gap list (FACE-20) but no selfie capture, storage or upload requirement, and a selfie that leaves the phone falls under A7 and the transport P09 chooses.

### Ledger rows moved to later (needs a decision: P08 or the user)

Each was R1 in the ledger, owner P24. Each is moved to `later` because it conflicts with a decision in ST or needs a choice ST does not make (PL L5 allows the design session to move a row to `later` with a stated reason).
- **LT-1 S6-05 (PL:235).** Selfie per punch "uploaded later", `flag_no_selfie`, 14-day selfie-gaps report (EI:391). Conflict: the upload breaks D2, "Images and templates never leave the phone" (ST:23). Needs a decision: P08 or the user. It decides whether a selfie leaves the phone, and who produces the `no selfie` flag that the pay document carries (GS:42, G-02).
- **LT-2 B5.7 (PL:482).** Selfie storage path `attendance/{shop}/{tech}/{uuid}.ext`, 5 MiB cap, verified on complete, 24 h grace (EI:746). Conflicts: it is an upload pipeline, against D2 (ST:23); and "face recognition was dropped", against D1 and A9 (TL:85). Needs a decision: P08 or the user (the same choice as LT-1).
- **LT-3 G-38 (GS:78).** Selfie as a pointer from pending to uploaded; size read by HEAD, oversize purged; retry re-mints the URL; 24 h grace over 14 days; only mobile punches owe evidence; the punch stays valid. Conflict: it is an upload pipeline, against D2 (ST:23). Needs a decision: P08 or the user (the same choice as LT-1).
- **AS-3 (evidence-photo retention).** Assumes the user rules on P1. Until then evidence photos follow A10's 2 years for attendance records (TL:86), the rule P1 would change. If P1 is accepted: deleted at flag close + 30 days (ST:121).
- **AS-4 (employer app on iPhone, A2).** Assumes no face processing runs on the employer's phone (D2 puts it all on the driver's phone); the employer app only confirms, sets and resolves. If not: an iOS model runtime is needed.
- **AS-5 (launch population, A1).** Assumes a calibration crew can be drawn from Pakistan's launch population as D12 asks. If not: per-group figures from another population do not transfer (LR 20), and FACE-15 cannot pass before launch.
- **AS-6 (runtime binding, A11).** Assumes the Rust core reaches LiteRT through its C API (ST:38, inferred). If not: P09 chooses the binding; ONNX Runtime is the fallback runtime (D3).

### Open risks: behaviour on drivers' phones (device evidence needed; DOC §6 L157)

- **R-1 Insider attacker.** The driver controls the phone (A3). With no attestation, a rooted phone can inject frames (LR 13). The check is a deterrent and evidence, not proof. Settled by: P09's A7 trade-off and a field test. (ST:167)
- **R-2 Speed and accuracy on low-cost phones.** No measured figure exists; only Pixel 2 and Pixel 6 figures and the old-hardware int8 caveat (LR 17). FACE-14 is a target only. Settled by: the build benchmark on a reference phone. (ST:168)
- **R-3 Outdoor light and harsh sun; low light in cars.** Liveness and matching fail in bad light (LR 19). Settled by: the field test. (ST:169)
- **R-4 Demographic differentials for the launch population** (LR 20). Settled by: FACE-15. (ST:170)
- **R-5 Quality gates and action challenge unvalidated.** D7's gates come from vendor guidance only, and D5's passive model is unvalidated (learning gaps below). Settled by: the field test and FACE-15.

### Open legal risks

- **L-1 Pakistan's law** on biometric data, consent and employee monitoring was not studied. Certainty: unknown. GDPR and EDPB were the reference. Settled by: a legal review before launch; P28 (privacy) shares it (PL:652). (ST:171)
- **L-2 Evidence-photo retention against A10's 2 years** (P1). Certainty: medium; the EDPB favours deleting raw data (LR 24). Settled by: the user's ruling on P1. (ST:172)
- **L-3 Consent under a power imbalance** (LR 23, Recital 43): consent from an employed driver may not count as freely given unless the alternative stays real (D9). Certainty: medium under GDPR; unknown under Pakistan's law (L-1).

### Closed in this run

- ST:173 carried "the EMS selfie and face lines (EI L391, B5.7 L746; ML L104, L376) were cited from product-timeline L85, not verified". They were read in this run (EI:391, EI:746, ML:104, ML:376) and say what TL:85 quotes `[verified]`. ML:104 and ML:376 are market research on Uber, not EMS.

### Learning gaps (ST:175-188, from LR L124-L141)

- ISO/IEC 30107-1 and -3 text not read; held via FIDO and Android only.
- NIST FATE PAD (NISTIR 8491) results not read.
- Presentation-attack internals (texture, moiré, reflection, depth, rPPG; cross-dataset generalisation) not studied: D5's passive model is unvalidated.
- Loss functions and mobile backbones (MobileFaceNet) not studied: D4's model class is inferred.
- No measured face-model latency on low-cost Android phones.
- Face image quality standard (ISO/IEC 29794-5, OFIQ) not read: D7's gates come from vendor guidance only.
- Camera exposure and skin tone (Monk scale site, Real Tone, DHS Rally) not read.
- Apple Face ID security guide not read.
- Other legal regimes (UK ICO, Illinois BIPA, India DPDP, Pakistan) not read.
- EDPB Guidelines 05/2022 technical annex not read.
- Android CDD 7.3.10 held only as a paraphrase; its exact lockout figures are unconfirmed.
- No course or textbook read.
- Rows 1-8 of the record were read through helper notes, not the pages themselves.

## Journal (decisions / ruled out / corrections)

- 2026-12-05 16:45 (+05:00, from the clock): successor started. ST read in full; it ends "A successor writes docs\product\design\FACE-CHECKS.md from this file and changes no decision" (ST:198).
- Decisions: none taken by the successor. D1-D12 and FACE-01 to FACE-19 are transcribed from ST; requirement sentences are expanded only with text from the decision each cites.
- Verified in this run: EI:388-392, EI:745-747, ML:103-105, ML:375-377; PL rows naming P24 (PL:132, 159, 235, 482, 608, 634, 652); GS:42, GS:78, GS:262.
- Ruled out: the brief's §7 read helper was not started (the start message's rules outrank §7: no helper, at most 20 tool calls, one drafting pass).
- Points ST leaves open, carried rather than decided: selfie-evidence mode details and the EMS rows S3-04, S6-05, B5.7, G-38 (AS-2); evidence-photo retention until P1 is ruled on (AS-3); D8 against A8 (AS-1).
- Corrections: ST's open risk on unverified EMS lines closed (Appendix D, "Closed in this run").
- Repair, one round (orchestrator, blind review `archive\docs\product\reviews\P12-design-review-all.md` finding B-FACE-1). Rows settled per PL L5: S3-04 is R1, carried from the ledger's verdict as FACE-20. S6-05, B5.7 and G-38 move to later, "needs a decision: P08 or the user", because they conflict with D2 (and B5.7 also with D1 and A9) (Appendix D, LT-1 to LT-3). No ST decision changed; nothing else changed.

DONE 2026-12-05 16:56:54 +05:00
