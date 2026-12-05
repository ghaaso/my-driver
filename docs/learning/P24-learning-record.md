# P24 learning record: on-device face verification and liveness

- Domain: On-device face verification and liveness.
- Start: 2026-12-05 13:52:34 PST (copied from the clock).
- Web tools used:
  - WebSearch, loaded via ToolSearch. It worked: 12 queries.
  - WebFetch is not loaded in this session. Pages were read through the `web-fetch` helper type (model Sonnet, description `collect: <page>`). Each helper returned detailed notes on its pages, with numbers and definitions quoted, so what I hold from those pages is the helper's faithful notes, not the raw page (see Gaps).
- What worked and what failed:
  - Wave 1 (16 helpers) hit a shared per-domain fetch rate limit. 5 of the 16 returned content; 11 returned nothing.
  - Wave 2 (4 helpers) was cut by the 5-hour usage limit. The orchestrator resumed this session at about 15:03 PST, and wave 3 sent the same 4 helpers again.
  - Some PDFs saved by the fetcher had no text layer the fetcher could extract. I extracted the text of three of them with the `pdftotext` already present in Git Bash (nothing was installed) and read the relevant sections myself (rows 9 and 10).

## Resources studied

| # | Resource (title, author or publisher) | Where | Kind | What it covered | Scope against this brief's scope |
|---|---|---|---|---|---|
| 1 | MediaPipe Face Detector and Face Landmarker task guides (Google AI Edge); ML Kit Face Detection overview, Android guide, concepts (Google) | developers.google.com/edge/mediapipe/solutions/vision/face_detector ; .../face_landmarker ; developers.google.com/ml-kit/vision/face-detection (+ /android, /face-detection-concepts) | official docs | On-device detection and landmarking: BlazeFace models (128x128, fp16, Pixel 6 CPU 2.94 ms / GPU 7.41 ms), 478-point mesh, 52 blendshapes, pose matrix; ML Kit Euler angles, eye-open and smile probabilities, contours, minimum image and face sizes, real-time tips, app-size cost | Equal for detection and alignment inputs; narrower on lighting (none given) and on latency on low-end devices (one Pixel 6 figure) |
| 2 | Sefik Ilkin Serengil, sefiks.com: "A Gentle Introduction to Face Recognition in Deep Learning"; "Deep Face Recognition with ArcFace"; "Fine Tuning the Threshold in Face Recognition"; "Face Alignment for Face Recognition"; "Face Anti-Spoofing for Facial Recognition" | sefiks.com/2020/05/01/... ; /2020/12/14/... ; /2020/05/22/... ; /2020/02/23/... ; /2024/06/08/... | guide (practitioner) | The detect, align, normalise, represent, verify pipeline; embedding models and sizes; cosine, Euclidean and L2 distances; fitting thresholds from labelled pairs and the precision/recall trade-off; effect of alignment; detector choices; embedding sensitivity; passive single-frame anti-spoofing with MiniFASNet (80x80) | Equal for the verification pipeline and thresholds; narrower on loss functions (not explained) and on PAD cues |
| 3 | LiteRT: performance best practices, model optimization, delegates, GPU delegate, post-training quantization (Google AI Edge); ONNX Runtime: "Deploy on mobile", custom build, quantization (Microsoft) | developers.google.com/edge/litert/models/best_practices ; .../model_optimization ; .../performance/delegates ; .../performance/gpu ; .../post_training_quantization ; onnxruntime.ai/docs/tutorials/mobile/ ; /docs/build/custom.html ; /docs/performance/model-optimizations/quantization.html | official docs | On-device runtimes: quantisation types with size, speed and accuracy tables; delegates and when they hurt; threads; binary size; startup serialisation; caveat that int8 can be slower on old devices | Equal for runtimes and model size; narrower on measured speed on low-cost Android (only Pixel 2 and Pixel 6 figures) |
| 4 | Android Open Source Project: "Measure biometric unlock security", Biometrics overview, Face authentication HAL; Android CDD 7.3.10 (paraphrase only); Android Developers "Show a biometric authentication dialog" | source.android.com/docs/security/features/biometric/measure ; .../biometric ; .../biometric/face-authentication ; source.android.com/docs/compatibility/android-cdd ; developer.android.com/identity/sign-in/biometric-auth | official docs / specification | Definitions of FAR, IAR and SAR; Class 1/2/3 numbers; the SAR test protocol for face (PAI species, calibration, 10-degree arcs, E>=10, U>=10, confidence table); TEE, secure camera and template rules; what apps can access (BiometricPrompt only) | Equal for platform-level evaluation and template security; wider in test-protocol detail; CDD read only as a paraphrase |
| 5 | FIDO Alliance, Biometrics Requirements v4.1 (Final Document, 2025-01-06) | fidoalliance.org/specs/biometric/requirements/Biometrics-Requirements-v4.1-fd-20250106.html | specification | ISO/IEC 2382-37 and 30107 definitions (FAR, FRR, FTA, FTE, IAPAR, PAD, PAI species); BCC and IdV-Face levels with exact FAR, FRR and IAPAR limits; test crews (Monk skin-tone bands); online/offline test design; bootstrap and rule of 3 / 1.61; face PAI species at Levels A, B and C, including deepfake replays; injection attacks; demographic differential FRR < 6% per group; reporting | Wider: covers evaluation (FMR/FNMR, enrolment, demographics) and PAD testing per ISO/IEC 30107-3 in depth |
| 6 | Microsoft Learn: Azure AI Face "Face liveness detection", Face transparency note, "Characteristics and limitations", liveness abuse monitoring, liveness shared responsibility | learn.microsoft.com/en-us/azure/ai-services/computer-vision/concept-face-liveness-detection ; .../ai-foundry/responsible-ai/face/transparency-note ; .../characteristics-and-limitations ; .../ai-services/face/concept-liveness-abuse-monitoring ; .../liveness-detection-shared-responsibility | official docs | Passive and passive-active liveness (screen-light illumination, failure in bright light); iBeta Level 1/2 ISO/IEC 30107-3 claim; client/server split, app attestation, RASP; abuse monitoring; verification score vs threshold (FPR table by threshold); enrolment image guidance; failure modes (lighting, blur, pose, occlusion, age, twins); human in the loop and fallback | Wider on deployment, abuse and failure modes; narrower on internals (no APCER/BPCER figures) |
| 7 | AWS: Amazon Rekognition Face Liveness developer guide, CreateFaceLivenessSession and GetFaceLivenessSessionResults API references, Face Liveness shared responsibility model | docs.aws.amazon.com/rekognition/latest/dg/face-liveness.html ; .../APIReference/API_CreateFaceLivenessSession.html ; .../API_GetFaceLivenessSessionResults.html ; .../dg/face-liveness-shared-responsibility-model.html | official docs | Active plus passive liveness (face into oval, colour-light sequence) with a 0-100 confidence; reference and audit images; single-use 3-minute sessions; threshold left to the integrator; device-security and injection responsibility put on the integrator | Narrower: a flow and a contract, not methods or numbers |
| 8 | GDPR (Regulation (EU) 2016/679): Arts 4(11), 4(14), 7, 9, 35; Recitals 43, 51, 91 | gdpr-info.eu/art-4-gdpr/ ; /art-7-gdpr/ ; /art-9-gdpr/ ; /art-35-gdpr/ ; /recitals/no-43/ ; /no-51/ ; /no-91/ | official text (law) | Definition of biometric data; special category for unique identification; Art. 9(2) conditions; conditions for consent and withdrawal; imbalance of power; DPIA triggers and content | Equal for consent and the legal handling of biometric data under one major regime |
| 9 | EDPB Guidelines 3/2019 on processing of personal data through video devices, v2.0 (2020), §5 "Processing of special categories of data" (read by me from the extracted PDF text) | edpb.europa.eu/sites/default/files/files/file1/edpb_guidelines_201903_video_devices_en_0.pdf | official docs (regulator guidance) | Three criteria for biometric data; explicit consent; a non-biometric alternative without extra cost or constraint; deleting on-the-fly templates immediately; templates on a device under the person's sole control; security measures; deleting raw data | Equal on consent and template handling; wider on storage location |
| 10 | NIST, NISTIR 8280, "Face Recognition Vendor Test Part 3: Demographic Effects" (Grother, Ngan, Hanaoka, 2019), executive and technical summary (read by me from the extracted PDF text) | nvlpubs.nist.gov/nistpubs/ir/2019/nist.ir.8280.pdf (doi 10.6028/NIST.IR.8280) | official docs (government evaluation report) | 189 algorithms, 18.27 M images: false positive differentials of 10x-100x by region of birth, 2-5x women vs men, elevated FP in elderly and children; false negatives below 3x, driven by image quality; fixed-threshold operation; developer region effect; "know your algorithm" | Wider on demographic failure modes and on how to report them |

No textbook row: the one open-access candidate found, the *Handbook of Biometric Anti-Spoofing* (3rd ed., Springer 2023), is paywalled; and the slides of a university biometrics course (Daniel Moreira, Loyola Chicago, COMP 388/488, Fall 2024) were fetched only as image-based PDFs (see Gaps).

## What I now hold

1. **Pipeline.** One-to-one face verification is detect, align, (optionally crop to the face region), represent (a CNN embedding), then compare the distance with a threshold. Recognition is a "differential operator": two feature vectors give a similarity score, and a fixed threshold decides. The extractor is trained on ID-labelled faces and then works on unseen people (2, 10).
2. **Detection on device.** BlazeFace short-range takes 128x128 fp16 input, gives a box and 6 keypoints, and ran in 2.94 ms on a Pixel 6 CPU (GPU 7.41 ms: the GPU is slower for this tiny model). Face Landmarker gives 478 3D points, 52 blendshapes (for example `eyeBlinkLeft`) and a 4x4 pose matrix. Blendshape left and right flip on mirrored front-camera frames (1).
3. **ML Kit.** It gives Euler X/Y/Z, eye-open and smile probabilities (valid only for |yaw| <= 18 degrees) and tracking IDs. It needs an image of at least 480x360 and a face of at least 100x100 px (200x200 for contours). It adds about 800 KB unbundled or 6.9 MB bundled. Tips: FAST mode, KEEP_ONLY_LATEST backpressure, drop frames while busy (1).
4. **Alignment.** Rotating so the eyes are level adds about 1 percentage point (FaceNet 98.87% to 99.63% as cited by 2). Two-point eye alignment fixes only roll, not yaw or pitch (2).
5. **Embeddings.** VGG-Face gives 2622 dimensions from 224x224 input; FaceNet 128 from 160x160; ArcFace (ResNet34 backbone) 512 from 112x112, LFW 99.83%, 133 MB of float weights. Models are identity classifiers with the head removed (2). Embeddings are sensitive, like fingerprints, and need protection (2, 9).
6. **Thresholds.** A threshold is specific to the model and to the metric. For ArcFace: cosine 0.687, Euclidean 4.159, L2 1.132 (2). Fit it from labelled mated and non-mated pairs. A mean+2σ cut favours recall; a decision-tree split favours precision (2). The score is not a probability. Azure's model maps threshold to theoretical FPR in steps of 10x (0.5 = 1 in 100,000; 0.6 = 1 in 1,000,000). A lower score can mean a poor image rather than a different person (6).
7. **The trade-off.** Raising the threshold cuts false accepts (a security cost to the owner) and raises false rejects (inconvenience, fixed by a retry or a fallback). Most systems run one fixed threshold for all cameras, conditions and demographics, so FMR and FNMR must both be reported per group at that threshold, not FNMR at a fixed FMR (10). Choose the threshold from purpose and error impact, on labelled data from the site (6).
8. **Evaluation metrics (ISO/IEC 2382-37 via FIDO).**
   - FAR is the proportion of transactions with false claims that are accepted; FRR the proportion of true claims rejected.
   - FTA and FTE are separate rates. An FTA on every attempt counts toward FRR.
   - FAR is measured offline on zero-effort impostors, so it says nothing about dedicated attacks.
   - Verification is counted per transaction (attempts until accept or reject; FIDO: under 30 s), not per attempt (5).
9. **Sizing a test.** The pass test is the upper bound of an 80% confidence interval.
   - Zero errors in N trials bound the rate at 3/N (95%) or 1.61/N (80%).
   - 245 subjects give 29,890 cross-comparisons, which supports FAR 1:10,000.
   - Bootstrapping uses at least 1,000 resamples.
   - Each subject does 10 mated transactions, with variation in lighting, pose and expression (5).
10. **Certification bars.**
    - FIDO BCC: FAR < 1:10,000 (Levels 2 and 2+), FRR < 5-7%, IAPAR <= 7% (Level 2) or 15% (Level 1) per PAI species.
    - FIDO IdV-Face: FAR < 1:100 (Level 1) or 1:3,000 (Level 2); IAPAR <= 7% per species and < 4% over all species; at most 5 attempts (rate limit) (5).
    - Android Class 3: FAR 1/50k, FRR 10%, SAR <= 7% on Level A species and <= 20% on Level B; the primary credential is required every 72 h (4).
11. **Presentation attack detection: terms.**
    - A PAI is the artefact; a PAI species is a production method. A different printer or phone model counts as a different species.
    - IAPAR (the old IAPMR) is the share of attack transactions accepted, per species, and the worst species is reported.
    - APCER and BPCER are the PAD-subsystem error rates on attacks and on bona fide presentations.
    - A PAI is valid only if it would pass with PAD disabled (4, 5; ISO/IEC 30107-1 and -3 as quoted there).
12. **Attack levels for face (FIDO Appendix A).**
    - Level A: printed photos, photos on a screen, single-photo deepfake video on a screen.
    - Level B: replayed video, paper masks, multi-photo deepfakes.
    - Level C: silicone or ceramic masks, 3D-printed faces, advanced deepfakes.
    - Android tests 2D print and display attacks plus 3D-printed masks, with tricks such as folding the photo at the cheeks, cut-out eyes against blink checks, varying light and acute angles (4, 5).
13. **Injection attacks.** A virtual camera or injected stream bypasses the camera, so presentation-attack testing does not cover it. FIDO asks only for documented protections. Mitigations are challenge-response (random colour light on the face, a visual nonce), a secure camera path and TEE (Android Class 3), app attestation and runtime self-protection (Azure Mobile), and device integrity (4, 5, 6, 7).
14. **Liveness designs.**
    - Passive single-frame CNN (MiniFASNet, 80x80) (2).
    - Screen-light illumination: Azure passive mode, about 12 s, fails in bright light; passive-active falls back to an active step, up to about 20 s (6).
    - Face movement plus a colour-light sequence with a 0-100 score (AWS); dropping the lights is faster but less accurate (7).
    - Platform depth and attention (Android Class 2/3 strongly recommend liveness and attention) (4).
    - Vendors claim iBeta Level 1/2 conformance with 0% penetration; that covers only presentation attacks (6).
15. **Abuse controls around liveness.** Single-use sessions (AWS: 3 minutes), tokens valid for few calls, a random per-user correlation ID, flagging repeated templates across IDs, human review of flagged users, and IP or OTP signals (6, 7).
16. **Runtimes.**
    - LiteRT and ONNX Runtime on Android.
    - Quantisation: float16 halves the model on CPU and GPU; dynamic range and full integer cut it 4x, with a 2-3x+ speed-up (CPU).
    - Full integer needs 100-500 calibration samples; QAT recovers accuracy (MobileNetV2 PTQ lost 8 points of top-1).
    - A mismatched delegate rejects the graph and runs everything on CPU; a split CPU/GPU graph is often slower than CPU alone.
    - More threads can be slower under concurrent load.
    - GPU serialisation cuts startup by up to 90% (3).
17. **Old and low-cost phones.**
    - Int8 can be slower on old hardware that lacks the instructions; the gain is best on Arm with dot-product instructions (3).
    - An ONNX Runtime custom operator build shrinks the AAR from 24.4 MB to 7.5 MB (3).
    - No measured face-model latency on a low-cost Android phone was found (see Gaps).
18. **Template security on device.**
    - Raw data and templates stay in the TEE (or secure element), encrypted with a device-specific key, and are signed with the user and path so they cannot be replayed on another device or user (4).
    - Apps get only a result through BiometricPrompt, never raw face data (4).
    - Keys can be bound to biometric auth and invalidated on new enrolment (4).
19. **Failure modes.**
    - Lighting: dark, backlit, uneven, or too bright for liveness (6).
    - Blur, extreme expression, pose beyond ±35° pitch or yaw, occlusion (masks, opaque glasses, head coverings, tattoos), small faces.
    - Ageing between enrolment and probe; children (Azure: use for over-18s); twins and relatives (6).
    - Dirty lenses and sensor cleanliness (6).
    - Low-resolution PAIs give misleading test results (4).
20. **Demographic effects (10).**
    - False positives vary 10-100x by region of birth: highest for West and East African and East Asian people, lowest for East European. They are 2-5x higher for women than men, and elevated for the elderly and children.
    - Several algorithms developed in China show low false positives on East Asian faces, a sign that the training data matters.
    - False negatives vary by less than 3x and track image quality: on border-crossing (low-quality) images they are higher for people born in Africa and the Caribbean.
    - Better image quality reduces false negatives and their differentials; more accurate algorithms show smaller differentials.
    - "It is incumbent upon the system owner to know their algorithm": measure it on operational images.
21. **Testing for bias.**
    - FIDO's optional test requires FRR < 6% in each of 3 age bands, 2 genders and 3 Monk skin-tone bands (1-3, 4-6, 7-10).
    - Test crews must have 25-40% in each age and Monk band, 40-60% of each gender, and no twins (5).
    - Calibrate PAD across genders, ages and ethnicities (4).
    - Lighting must capture detail for different skin tones (6).
22. **Enrolment quality.**
    - Capture guidance comes from the system itself; an FTE is declared after 3 failed enrolment transactions (5).
    - IdV reference images need at least 90 px between the eyes (5).
    - Azure: face at least 200x200 with at least 100 px between the eyes (detectable from 36x36); neutral background; eyes open, mouth closed; allow immediate re-enrolment (6).
    - Android enrols in bright light at 20-80 cm (4).
    - Enrolling an occluded face causes errors (6).
23. **Consent and biometric law (GDPR).**
    - Biometric data is "specific technical processing" that allows or confirms unique identification; a raw photo is not biometric data by itself (8, 9).
    - Processing for unique identification is prohibited unless an Art. 9(2) condition applies, usually explicit consent (8).
    - Consent must be freely given, specific, informed and unambiguous; it must be demonstrable, as easy to withdraw as to give, and not a condition of a service it is not needed for. Imbalance of power undermines it (Recital 43) (8).
    - Member States may add stricter conditions (Art. 9(4)) (8).
    - A DPIA is needed before high-risk processing, including large-scale special-category data (8).
24. **EDPB 3/2019 on biometric authentication (9).**
    - Offer a non-biometric alternative "without restraints or additional cost", plus a back-up for people who cannot enrol and for device failure.
    - Delete intermediate templates immediately after the match decision.
    - Store templates "on an individual device kept by the user and under his or her sole control", or centrally only encrypted with a key held by the person.
    - Separate templates from identity data, encrypt them, add integrity codes, prohibit external access.
    - Delete raw images.
    - Prevent templates being moved across systems.
25. **Human in the loop.** Use face as one factor among several, with a fallback and human review for disputes and drift; avoid it where no secondary method exists, to prevent denial of service from false negatives (6, 10).

## Gaps

- **ISO/IEC 30107-1 and -3 text itself.** Paywalled. The free previews (VDE, ISO OBP, NIST slides) were refused by the fetch rate limit. The terms and test structure are held only as quoted by FIDO (5) and Android (4).
- **NIST FATE PAD (NISTIR 8491) results.** The page is rendered by JavaScript (empty to the fetcher) and the PDF was rate-limited. No independent figures on how passive PAD software fares per attack type.
- **PAD method internals.** Texture, moiré, specular reflection, depth and rPPG cues; cross-dataset generalisation. No proper long-form resource was read: learnopencv was rate-limited, and the sefiks and AWS pages do not cover it. Held only as the screen-light challenge (6, 7) and a passive CNN (2).
- **Loss functions** (softmax, triplet, CosFace, ArcFace, AdaFace) and mobile backbones (MobileFaceNet). Learnopencv was rate-limited, and sefiks does not explain them.
- **Speed on low-cost Android phones.** No documented latency for a face-embedding or PAD model on a low-end device. Only Pixel 2 and Pixel 6 figures, plus the old-hardware int8 caveat.
- **Face image quality standard (ISO/IEC 29794-5, OFIQ).** BSI, eu-LISA and GitHub were rate-limited; the NIST IFPC slides were image-only. Enrolment quality is held from (1), (4), (5) and (6).
- **Camera exposure and skin tone (Monk scale site, "Real Tone", DHS Rally acquisition rates).** Rate-limited. Held only as the Monk bands in (5), lighting guidance in (6), and NIST's note that it did not model skin tone (10).
- **Platform vendor material (Apple Face ID security guide).** Rate-limited.
- **Other legal regimes.** The UK ICO biometric guidance (HTTP 403), the Illinois BIPA text (connection refused), India's DPDP Act (not attempted). Only GDPR and EDPB are held.
- **EDPB Guidelines 05/2022 (technical annex on facial recognition).** The text was extracted but not read, to stay under the window stop line.
- **CDD 7.3.10.** Held only as the fetcher's paraphrase. The exact lockout and rate-limit numbers are unconfirmed.
- **Course or textbook.**
  - The Moreira biometrics course slides (lectures 02, 03, 09, 10, 12, 13) were fetched as image-based PDFs with no text to the fetcher.
  - The textbooks it names (Jain, Ross and Nandakumar, *Introduction to Biometrics*; *Handbook of Biometrics*) and the *Handbook of Biometric Anti-Spoofing* have no open copy found.
  - So no resource of the kind "course" or "textbook" is in the table. Specifications, official docs and one practitioner guide carry the scope instead.
- **How I read the material.** Rows 1-8 were read through Sonnet `web-fetch` helpers that returned detailed notes with exact quotes and numbers, not the raw pages. Rows 9-10 I read myself as PDF text. The brief's "read the material itself" holds fully only for rows 9 and 10.

## Window

- Context at the end: 236 K tokens, as the window-ceiling hook reported on the final write (checkpoint 154 K, hard line 261 K).
- My own running estimate had been about 165 K. It undercounted, so the study ran past the brief's 190 K stop line; the overrun came from the size of the helper reports.
- The room left for the next step is about 25 K tokens before the 261 K hard line, not the 50-80 K the brief planned.
- About 55 tool calls in this session, 24 of them `web-fetch` helpers (4 of those were cut by the usage limit and sent again).
- No compaction occurred.

LEARNING DONE 2026-12-05 15:06:03 PST
