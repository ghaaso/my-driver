Session 280a769b, kind analyse

# P24 face checks: decision record

- Written 2026-12-05 by `analyse: P24 learn-face-checks`.
- The session id is taken from this session's tool-results folder name.
- Bases:
  - L# = item # of "What I now hold" in `docs\learning\P24-learning-record.md`; R# = row # of its resource table.
  - A# and X# = the user's answers in `docs\plan\product-timeline.md` §3.0 (L67-93).
  - EMS and market lines are cited as product-timeline L85 quotes them. They were not verified by me: the source files were not read in this step.
- Status of each item: inferred (designed from the learning) unless marked otherwise.

## Decisions

**D1. What the face check is for: a 1:1 presence check of the enrolled driver, never identification.**
- Choice: at shift start (and at optional employer-set re-checks), the driver's phone verifies that the person in front of the camera is the driver enrolled on that phone. The result is a timestamped attendance signal with evidence, ported from EMS's selfie signal (L85: EI L391, B5.7 L746).
- Rejected:
  - 1:N search across drivers or households: false-positive differentials grow in 1:N (L20); it is identification in law (L23); and A6 says households never see each other.
  - Using the check to recognise anyone else.
- Reason: L1, L7, L20, L23; A3, A9.

**D2. Everything runs on the driver's phone; no cloud face or liveness service.**
- Choice: detection, liveness and matching run on device. Images and templates never leave the phone (D6 has the one evidence-photo exception).
- Rejected:
  - Azure Face liveness and verification (R6), and AWS Rekognition Face Liveness (R7): third-party cloud APIs, excluded by A7.
  - Our own server doing the matching: it costs server load and storage (A7, A10) and moves biometric data off the phone (L24).
- Reason: A7, A10, L18, L24.

**D3. Detection and landmarks: MediaPipe BlazeFace short-range plus Face Landmarker models, run through LiteRT on CPU; not ML Kit.**
- Choice:
  - BlazeFace short-range: 128x128 fp16, box and 6 keypoints, 2.94 ms on a Pixel 6 CPU.
  - Face Landmarker: 478 points, blendshapes, pose matrix. Its outputs drive alignment, pose limits, the quality gates and the liveness challenges.
  - Inference on LiteRT CPU (XNNPACK default), single-threaded by default.
  - No GPU delegate: tiny models ran slower on GPU (2.94 vs 7.41 ms), and split graphs are slower than CPU alone (L2, L16).
- Rejected:
  - ML Kit face detection: a closed model, and its unbundled path depends on Google Play services (L3; A7 prefers skipping Google services). Its 6.9 MB bundled cost also buys nothing beyond what the landmarker gives (L3).
  - ONNX Runtime as the first runtime: a 7.5 MB custom build vs LiteRT (L17). Kept as a fallback if a model has no LiteRT form.
- Reason: L2, L3, L16, L17; X2. The Rust core reaches the runtime through its C API (A11; inferred).

**D4. Matching: one quantised mobile embedding model, cosine similarity, one fixed threshold per model version.**
- Choice:
  - A MobileFaceNet-class embedding model trained with an angular-margin loss: 112x112 aligned input, 128-512 dimensions, int8 or fp16, a target of no more than 5 MB.
  - Alignment uses the landmarks (a similarity transform, not eye roll only; L4).
  - One threshold, fixed per model version, set from labelled mated and non-mated pairs. It is not a per-group or per-employer value (L6, L7, L20).
  - Operating-point targets (inferred, from L10): FMR at most 1:10,000 with FRR at most 5% per transaction.
  - The exact model is chosen in the build, after a licence check and measurement.
- Rejected:
  - ArcFace ResNet at full precision: about 133 MB of float weights, too big for low-cost phones (L5, L17).
  - FaceNet or VGG-Face: older and larger (L5).
  - A threshold the employer can tune: it would make FMR and bias vary per household and could not be justified (L7, L20).
- Reason: L4-L7, L9, L10, L16, L20.

**D5. Liveness: on-device challenge-response on randomised landmark actions, plus a passive presentation-attack model; no screen-light challenge as the main method.**
- Choice:
  - Each check draws a random sequence of 2-3 actions (turn the head left or right, blink, look up), read from the landmarker's pose and blendshapes and timed against a per-check nonce.
  - One passive presentation-attack model (MiniFASNet-class, 80x80) scores the frames.
  - Both must pass.
- Rejected:
  - Passive only: Level A attacks include replayed photos and single-photo deepfakes (L12, L14).
  - The screen-colour light challenge as the main method: it fails in bright light (L14), and drivers check in outdoors and in cars. It is kept as an optional extra signal indoors.
  - Cloud liveness: A7.
  - Claiming a standard level: nothing here is certified (L11, L14).
- Reason: L11-L14.

**D6. Templates: kept on the phone only, encrypted, raw images deleted.**
- Choice:
  - The enrolment template is encrypted with an Android Keystore key, hardware-backed where the phone has it, and bound to the app.
  - Raw enrolment frames are deleted once the template exists.
  - Each check's probe template and frames are deleted right after the decision.
  - The template never goes to the employer, the server or the backup.
  - Withdrawing consent or uninstalling deletes it.
  - The one exception, the evidence photo: one low-resolution probe frame, kept only for a flagged check, only where the employer turned evidence photos on and the driver consented (D9).
- Rejected:
  - A central template store: EDPB 3/2019 wants templates on a device under the person's sole control (L24); it adds server cost (A7); and it gives a breach target.
  - Android BiometricPrompt as the face check: it verifies the phone owner's enrolment, which the driver controls. Many low-cost phones' face unlock is Class 1, which apps cannot use (L10, L18).
- Reason: L18, L24, A3, A7, A10.

**D7. Enrolment: on the driver's phone, in front of the employer, with quality gates.**
- Choice:
  - Enrolment needs the employer's confirmation in the employer app: a one-time code shown in person, which the employer sees at the time the selfie is taken. This anchors that the enrolled face is the hired driver.
  - Quality gates from the landmarker: one face; face at least 200 px with at least 100 px between the eyes; |yaw| and |pitch| at most 20°; eyes open, mouth closed; exposure and blur checks.
  - 3-5 captures, their templates averaged.
  - Failure to enrol is declared after 3 failed enrolment transactions; the driver then goes to the non-biometric path (D8).
  - Re-enrolment is allowed at any time with the employer present, and on a model change.
- Rejected:
  - Self-enrolment with no witness: the driver could enrol a stand-in.
  - Enrolment from an ID-document photo: A7, and a quality mismatch (R5).
- Reason: L19, L22.

**D8. False rejects and lockout: retry, then a human fallback; never a lockout from work or pay.**
- Choice:
  - A transaction is up to 3 attempts within 30 s, with quality guidance (L8, L22).
  - At most 5 attempts per check window (L10, the FIDO IdV rate limit).
  - After that, the biometric path locks for that window only, and the app raises "face check could not verify" to the employer with the attempt log.
  - The employer resolves it with a manual presence confirmation in the employer app (seen in person, or by call), and the check is recorded as "verified by employer".
  - A failed face check alone is never a pay-deduction prompt: it is a flag, and under A8 the employer decides.
  - The employer configures, per driver:
    - mode (off / selfie evidence only / on-device match);
    - when the check runs (shift start, plus 0-N random re-checks);
    - whether evidence photos are kept.
  - The threshold and the attempt limits are not configurable.
- Rejected:
  - Hard lockout after N fails, the false-reject lockout trap (L85: ML L104, L376): it denies work over a model error (L25).
  - An automatic deduction on a fail: A8.
  - An unlimited retry: it invites brute-force replay (L15).
- Reason: L7, L8, L15, L19, L25; A8, A9.

**D9. Consent and the non-biometric alternative.**
- Choice:
  - Before enrolment the driver gives separate, explicit, demonstrable consent in the app, for the stated purpose and retention.
  - Withdrawal is as easy as giving consent; it deletes the template and moves the driver to the alternative.
  - The alternative is an employer-confirmed manual check-in, at no cost or penalty to the driver.
  - The consent record and the decision log are kept; biometric data is not.
  - Employer and driver is a power imbalance (L23), so the alternative must stay real. This is why the mode includes "off".
- Rejected: biometric check-in as a condition of the job (L23, L24).
- Reason: L23, L24; the legal frame studied is GDPR and EDPB, used as the reference model. Pakistan's law was not studied (open risk).

**D10. Records and retention.**
- Choice:
  - Each check writes a small local record: time, mode, liveness result, match score bucket, decision, model version, attempt count, fallback outcome. It is kept with attendance for 2 years (A10).
  - Evidence photos (D6) are kept until the employer closes the flag, plus 30 days, then deleted. This is a proposal against A10's 2 years (P1).
  - No biometric template or raw frame is ever in a record.
- Reason: L24, A8, A10.

**D11. Device integrity without Play Integrity (A7), with the trade-off shown.**
- Choice:
  - Camera frames are taken only from the camera2/CameraX pipeline inside the app.
  - The liveness nonce is bound to the frames and the timing.
  - Rooted, emulator and virtual-camera heuristics are run; a failed heuristic is recorded as a flag, not a block.
  - Whether to add Play Integrity is left to P09's A7 trade-off. Without it, injection by a driver who controls a rooted phone is not prevented (L13).
- Reason: L13, A3, A7.

**D12. Bias and calibration.**
- Choice:
  - The threshold and the presentation-attack model are calibrated and tested on a crew drawn from the launch population (A1): 25-40% in each Monk band (1-3, 4-6, 7-10) and each age band, 40-60% of each gender.
  - Pass: FRR under 6% per group at the one threshold. Both FMR and FNMR are reported per group (L7, L21).
  - Low-light and harsh-sun capture are tested as separate conditions (L19).
- Reason: L19-L21.

## Requirements in outline

| Id | Requirement | Release |
|---|---|---|
| FACE-01 | Employer-configurable mode per driver: off / selfie evidence / on-device match (D8) | R1 |
| FACE-02 | Explicit, separate, withdrawable driver consent before enrolment; a non-biometric alternative at no penalty (D9) | R1 |
| FACE-03 | Employer-witnessed enrolment with a one-time code; quality gates; failure to enrol after 3 transactions (D7) | R1 |
| FACE-04 | On-device detection and landmarks (BlazeFace + Landmarker on LiteRT CPU) (D3) | R1 |
| FACE-05 | On-device 1:1 match with one quantised embedding model and one fixed threshold per model version (D4) | R1 |
| FACE-06 | On-device liveness: random action challenge plus a passive presentation-attack model, both required (D5) | R1 |
| FACE-07 | Template encrypted with an Android Keystore key, on the phone only; raw and probe data deleted after use (D6) | R1 |
| FACE-08 | Transaction of up to 3 attempts in 30 s; at most 5 attempts per window; then a flag to the employer (D8) | R1 |
| FACE-09 | Employer manual presence confirmation as the fallback; recorded as "verified by employer" (D8) | R1 |
| FACE-10 | A face-check failure never triggers a deduction prompt by itself (D8, A8) | R1 |
| FACE-11 | Per-check local record kept 2 years; no biometric data in it (D10) | R1 |
| FACE-12 | Evidence photo only for flagged checks, opt-in by employer and driver, deleted when the flag closes (D6, D10) | R1 |
| FACE-13 | Root, emulator and virtual-camera heuristics recorded as flags (D11) | R1 |
| FACE-14 | Model bundle no more than about 15 MB in all; decision latency target under 1 s on the reference low-cost phone (to be measured) | R1 |
| FACE-15 | Calibration and per-group test (Monk, age, gender); FRR under 6% per group; FMR and FNMR reported (D12) | R1 (before launch) |
| FACE-16 | Model versioning; re-enrolment on a model change (D4, D7) | R1 |
| FACE-17 | Play Integrity or other attestation, if P09's A7 trade-off adds it (D11) | later |
| FACE-18 | Screen-light challenge as an extra indoor signal (D5) | later |
| FACE-19 | Certified presentation-attack testing (ISO/IEC 30107-3 at an accredited lab) | later |

## Open risks

Domain risks:
- **Insider attacker.** The driver controls the phone (A3). With no attestation, a rooted phone can inject frames (L13). The check is a deterrent and evidence, not proof. Settled by: the P09 trade-off and a field test.
- **Speed and accuracy on low-cost phones.** No measured figure exists (learning gap). FACE-14 is a target only. Settled by: the build benchmark on a reference phone.
- **Outdoor light and harsh sun; low light in cars.** Settled by: the field test.
- **Demographic differentials for the launch population** (L20). Settled by: FACE-15.
- **Legal: Pakistan's law on biometric data, consent and employee monitoring was not studied.** Certainty: unknown. GDPR and EDPB were used as the reference. Settled by: a legal review before launch.
- **Legal: retention of evidence photos vs A10's 2 years** (P1). Certainty: medium; the EDPB favours deleting raw data.
- **The EMS selfie and face lines** (EI L391, B5.7 L746; ML L104, L376) were cited from product-timeline L85, not verified. Settled by: the successor's read helper.

Learning gaps (each by name, from the record's Gaps):
- ISO/IEC 30107-1 and -3 text not read; held via FIDO and Android only.
- NIST FATE PAD (NISTIR 8491) results not read.
- Presentation-attack internals (texture, moiré, reflection, depth, rPPG cues; cross-dataset generalisation) not studied. D5's passive model is unvalidated.
- Loss functions and mobile backbones (MobileFaceNet) not studied. D4's model class is inferred.
- Speed on low-cost Android phones: no measured face-model latency.
- Face image quality standard (ISO/IEC 29794-5, OFIQ) not read. D7's gates come from vendor guidance only.
- Camera exposure and skin tone (Monk scale site, Real Tone, DHS Rally) not read.
- Platform vendor material (Apple Face ID security guide) not read.
- Other legal regimes (UK ICO, Illinois BIPA, India DPDP, and Pakistan) not read.
- EDPB Guidelines 05/2022 technical annex not read.
- Android CDD 7.3.10 held only as a paraphrase (exact lockout figures unconfirmed).
- No course or textbook read.
- Rows 1-8 of the record were read through helper notes, not the pages themselves.

## Proposals (X3)

- P1: keep evidence photos only until the flag closes plus 30 days, not with the 2-year attendance records (D10; changes A10 for this data class).
- P2: the face check is evidence for the employer, never an automatic decision; state this to employers and drivers in the product's terms (A8, L25).
- P3: allow one check per shift by default, with random re-checks off by default, to save battery and friction (X2).

## Next step

A successor writes docs\product\design\FACE-CHECKS.md from this file and changes no decision.
