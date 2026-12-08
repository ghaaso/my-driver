Deliverable: .harness\units\P42-edgeai.md

# P42 read helper: edge-AI facts for screens (learning only)

Sources: E = `docs\architecture\EDGE-AI-SOLUTIONS.md` (618 lines, read in full); L = `docs\learning\P39-learning-record.md` lines 294-337 (read). Citation form `E:<line>` or `L:<line>`. R = read, I = inferred. No design proposal here. Note: in E the proposals P-1..P-11 are the paper's own wording; they were applied as R1 by the user's ruling (E:384-393). Section numbers in E run §8, §11, §12, §10, §9 in that file order.

## A. Person-facing AI and photo features

Columns: Id | Side | Citation | What the person does or sees | Who acts, trigger | How often | Prerequisites | Data in | Data shown | States / values | Release | R/I

| Id | Side | Citation | What the person does or sees | Who acts and trigger | How often | Prerequisites | Data in | Data shown | Every distinct state or value | Release | R/I |
|---|---|---|---|---|---|---|---|---|---|---|---|
| PAY-045 receipt reading (photo or screenshot) | owner | E:417 (A-4); E:134-138 (§3.4); E:62 | "the employer confirms each money field"; reader proposes amount, paid date and time, reference, method, bank or app | Employer shares or picks the receipt (E:134 "shares or picks the receipt (PAY-032)") | not stated per payout; E:62 "every payout" (value rationale) | Reader model downloaded after install (E:151); field passes checks and threshold (E:417); mode not off | Receipt photo/screenshot from gallery or share sheet (E:89-90) | Proposed fields each beside its crop (E:119); empty field with reason when failing (E:36, E:118) | Mode per field: pre-fill / shadow / off (E:417, E:313-317); field proposed vs empty (E:36, E:41); confirm each money field with its own tap, no "accept all" (E:119, "[hyp: settled by M-6]"); edit/ignore recorded as accepted, edited or ignored (E:45); duplicate reference refused (E:418) | R1 (E:417) | R |
| PAY-045 on iPhone | owner | E:269-274 (§5.3); E:150 | Same flow; reading by Apple's on-device text recognition; PDF text by PDFKit | Employer | not stated | iOS 18+ for `RecognizeTextRequest`, iOS 26+ for `RecognizeDocumentsRequest` (E:271) | Screenshots, PDFs | Same proposals; "its pre-fills may differ" from Android (E:274) | same modes, "measured separately for iOS" (E:341) | R1 | R |
| PAY-047 payout pre-fill with no model | owner | E:418 (A-5); E:87-88; E:134 | Proposes amount, paid date, reference, bank or app from a PDF text layer or QR code; employer confirms each money field | Employer shares PDF / receipt with QR | not stated | PDF with text layer or receipt QR (E:87-88); template per bank/app (E:102) | PDF or QR photo | Proposed fields; unread field stays empty (E:418) | field proposed / empty; each money field own confirmation (E:418); reference already on another live record: refused "like a reused receipt", accepted once that record is voided (E:418, D-41) | R1 | R |
| Duplicate payout check | owner | E:136 (§3.4 step 3); E:418 | Duplicate check runs on reference as well as file hash | system, on save | not stated | reference read | reference, file hash | refusal; the paper does not give its wording | refused until first record voided (E:418) | R1 | R |
| PAY-043 destination-account warning (P-7) | owner | E:419 (A-6); E:137 | "the app warns the employer before saving" when receipt's masked destination account does not match stored payout details; pay instructions shown beside it (E:137) | Employer recording a payout | not stated | receipt text shows a masked destination account; stored IBAN/wallet (E:137, E:419) | masked account on receipt; stored payout details | warning; matching account shows none (E:419) | warning / no warning; whether employer can override: not stated | R1 | R |
| FUEL-020 pump display reading | driver | E:420 (A-7); E:122-128 (§3.3); E:63 | Driver photographs the pump display in a guide box; amount, litres, price per litre proposed; "the three must agree"; driver confirms or types; "a reading never blocks saving" | Driver at fuel stop, in-app camera only (E:91) | each fuel event (E:63 "every fuel event") | Model downloaded; mode pre-fill; checks pass: litres x price = amount within pump rounding, price = notified price FUEL-018 (E:420, E:112-113) | pump display photo (crop by guide box, E:252) | proposal beside crop; field empty if check fails or below threshold | modes pre-fill/shadow/off (E:420); proposal shown/not shown; confirm vs type (E:126); no model / busy / self-test failure / out of memory -> typed form (E:420, E:264) | R1 | R |
| FUEL-020 odometer reading | driver | E:420; E:125; E:109; E:64 | Driver photographs odometer; reading proposed within expected range (previous reading + GPS distance +/- FUEL-006 band) | Driver: shift start and end and each fill (E:64 "3+ readings a day") | "3+ readings a day" (E:64, ranking judgement) | odometer not below previous reading FUEL-003, within GPS band FUEL-006 (E:420) | odometer photo | proposed number; mismatch flag (E:64 "flags a mismatch") | proposed / empty / typed | R1 | R |
| FUEL-020 fuel receipt reading | driver | E:420; E:126; E:65 | If a receipt is issued, it is read; its figures must agree with the display; pre-fill amount, date, suggested category from merchant keywords, duplicate flag | Driver, "if a receipt is issued" (E:126) | not stated; "not every stop issues one" (E:65) | A1 reader; faded thermal print is hard (E:65) | receipt photo | amount, date, litres, price; category suggestion (E:65, ranked item 4, before amendment text) | proposed / empty; category suggestion shown: not in the amendment text, only E:65 (I whether it survives) | R1 (E:420); category suggestion: E:65 | R |
| FUEL-020 spot check on iPhone (FUEL-015) | owner | E:273; E:64 | Odometer spot checks on iPhone use the digit reader through LiteRT for iOS or Core ML | Employer spot check | not stated | iPhone; model | odometer photo | reading | same modes | R1 | R |
| Reader modes per field kind (pre-fill, shadow, off) | both | E:311-343 (§7.1); E:420 | What the person sees: pre-fill = proposed fields beside crop, money field confirmed by a tap; shadow and off = "the typed form" | System decides per field kind and phone; remote manifest can switch (E:335-337) | not stated | measured accuracy, phone self-test | | | pre-fill / shadow / off (E:313-317); field kinds: pump amount, litres, price, odometer, payout amount, date, reference, NIC, licence (E:319); "No mode is worse than today's typed form, and in every mode a person confirms every money field" (E:343) | R1 | R |
| Phone self-test and run-time fallback | driver (mainly) | E:324-330; E:420 | Phone reads ~10 reference crops at first model download; read over 5 s or reader error: "no proposal and the form saves typed"; three failures in a row: reader off until next model version | System | at first model download; per read | | reference crops | none stated to the person | off on phone if wrong string, read > 5 s, extra peak memory > 120 MB (E:326); the person-facing message for these: not stated | R1 | R |
| FUEL-039 "typed figure differs from the photo reading" (P-5) | owner (flag); driver's phone raises none | E:421 (A-8); E:128 | Employer sees a rule flag with both values and the photo crop in the evidence bundle | Employer's phone and server raise it when confirmed litres, amount or odometer differs from an above-threshold pre-fill-mode reading made at capture | per fuel event when differing | pre-fill-mode reading above threshold | confirmed value, reading, photo crop | flag, both values, crop in bundle (FUEL-012) | flag raised / not raised; shadow-mode and below-threshold readings raise none (E:421); "the driver's phone raises no flag (OA-12)"; "Every flag reaches the employer (UR-10)" (E:128) | R1 | R |
| FUEL-040 owner-side re-read (P-6) | owner | E:422 (A-9); E:130 | Employer opens a fuel flag's bundle; own phone re-reads display and odometer photos and shows its reading beside the driver phone's; "a difference is shown, never posted" | Employer opening a flag bundle | per bundle opened | same reader version; on only if cross-phone agreement >= 99% of reference crops (E:422, E:295) | uploaded photos (on storage FUEL-034) | employer reading beside driver reading | shown difference / none; with measurement failed, "the bundle shows no re-read" (E:422) | R1, on only if M-3 passes (E:354) | R |
| WF-40 photo capture quality check (P-2) | both (any in-app evidence photo) | E:423 (A-10); E:66 | Retake prompt when blurred, too dark, glare over guide box, or document/display outside the guide box; near-duplicate of a recent household photo marked on its event as "likely re-shot photo"; person may save anyway | Person taking an in-app photo (fuel, odometer, checklist photo steps, receipts, parking sign) | each photo | no model (classical image checks, E:66) | camera frame / photo | retake prompt; mark on event | retake reasons: blurred, too dark, glare, outside guide box (E:423); near-duplicate marked; "saving is never refused"; override recorded on the event (E:423); a clean photo gives no prompt | R1 | R |
| PROF-012 onboarding document pre-fill (P-9) | driver (confirms); employer accepts profile | E:427 (A-14); E:67 | NIC number, licence number and licence expiry pre-filled from onboarding photos; driver confirms; employer still accepts the profile (PROF-002) | Driver at onboarding | once per driver (E:67 "once per driver") | NIC 13 digits, valid date format check (E:427); reader modes of FUEL-020 | NIC and licence photos | proposed fields | failed format -> empty; nothing submitted without driver's confirmation; reader off -> typed (E:427); expiry "drives the watchdog (PROF-003), so the employer confirms it" (E:67) vs "confirmed by the driver" (E:427): both stated | R1 | R |
| PRV-004 notice line (P-8) | both | E:424 (A-11); E:213 | Notice states that receipt, pump-display, odometer and payout-receipt photos improve on-device readers and that selfies, face-check photos, identity documents never are | Person reading the notice (consent) | not stated | | | the sentence in English and Urdu (E:424) | one statement; "everyone consents" (UR-9, E:213) | R1 | R |
| PRV-032 training-photo rule | none (no screen stated); backend rule | E:426 (A-13); E:213 | Only four image kinds with confirmed fields enter a training export; selfies, face-check, NIC and licence images never | Training export filter | not stated | | | none to the person | accepted kinds: receipt, pump-display, odometer, payout-receipt (E:426) | R1 | R |
| Evidence record `ExtractionEvidence` | none (not shown) | E:44-47; E:120; E:420 | Kept: model version, each proposal, whether accepted, edited or ignored; linked by hash to photo | System, on save | each reading | | | shown to owner only via FUEL-039/040 bundle (I) | accepted / edited / ignored (E:45) | R1 | R/I |
| FUEL-001 / FUEL-003 typed entry | driver | E:432 | "the typed entry remains, and FUEL-020 adds the pre-fill on top" | Driver | | | | | typed always available | R1 | R |
| Provenance line in owner report | owner | E:144 | Report "can show 'read from receipt, confirmed by <role>' per line as provenance" | system | | | | provenance text | "can": optional; not in amendments A-1..A-15 (E:430 lists only P-10, P-11 as unamended) | not ruled | R (statement), I (status) |
| Owner analytics on accepted values (P-10) | owner | E:358; E:69; E:430 | Spend by category and month, price/litre trends, km/L (no model) | | | | | | "not ruled; a proposal for a later planner" | not ruled | R |
| Urdu and handwriting, parking-sign text (FIND-006), learned watchdog ranking (P-11) | both | E:359; E:68, 70-71; E:430 | Reading Urdu/handwriting and "B2-14" parking signs shown as text; ranking model for watchdog | | | | | | "later"; handwritten slips: "A1 tries; usually abstains" (E:92); parking sign photo also gets WF-40 (E:423) | later | R |
| Dropped features | - | E:74-79 | No vision-language model on phone; no language-model report text or driver explanations (WF-33); no Urdu voice entry; no AI allocation of payments (PAY-041); no server models; no learned driving-event detection | | | | | | n/a | dropped | R |

## B. The user's ruling and the amendments

### B1. §8.1 (E:375-380), quoted
- E:377 — "Yes, we can do that. However, one thing we have to take into consideration is that there are probably distilled models already pre-prepped out there that we might have to simply import, and that would save us a lot of trouble. And also, the AGI solution give me a summary of them in a list."
- E:379-380 — paper's reading: "yes" to Q1-Q3; the second sentence is "a new design constraint. Import ready-made, already distilled models first; train only where none fits."

### B2. §8.2 (E:382-399), quoted
- E:384 — user's first answer "Yes, all three"; then correction replacing answer 2: "no wait the ai will be part of the first release".
- E:386-388 — "1. Teacher (stands). A large open teacher model may run on our own computer, never on the phone and never as a cloud service. People check the money labels." (Qwen2.5-VL-7B or Qwen3-VL-8B, Apache-2.0.)
- E:389-393 — "2. Release (replaced). Model-based reading is in R1, together with the no-model parts. The measurements M-1 to M-7 are early R1 build tasks (§6). A model that fails its measurement falls back per field kind and per phone (§7.1). The core rule is unchanged: the model only proposes, the app's checks run, and a person confirms every money field."
- E:394-397 — "3. Training on photos (stands). Receipt, pump-display, odometer and payout-receipt photos train the readers. Selfies, face-check photos and identity documents never do. The notice line says so."
- E:399 — called "UR-29" unless the hand-off session took it.

### B3. §11 amendments (E:412-428), one line each
- A-1 — §1.2 table, new row after UR-28 (E:414): add UR-29 (AI in R1, three parts above); lists FUEL-020, PAY-045 to R1; PAY-047, WF-40, PRV-032, FUEL-039, FUEL-040, PROF-012 added; PAY-032, PAY-043, PRV-004, OA-7, non-goals amended.
- A-2 — OA-7, "Applied" cell (E:415): X3-3 receipt reading is R1 by UR-29; X3-4 gateway push payout stays later.
- A-3 — PAY-032 requirement (E:416): employer types amount and date "or confirms each of them pre-filled from the receipt (PAY-045, PAY-047)".
- A-4 — PAY-045 whole row (E:417): replaced; reader on Android and iPhone's own text recognition; confirm each money field; evidence record; modes of FUEL-020; criterion at most 0.5 % wrong among pre-filled, no outgoing network call.
- A-5 — new PAY-047 after PAY-046 (E:418): no-model pre-fill from PDF text layer or QR; reference uniqueness refusal.
- A-6 — PAY-043 (E:419): append warning when masked destination account does not match stored details.
- A-7 — FUEL-020 whole row (E:420): imported distilled on-device reader; checks; three modes; self-test (wrong string, read over 5 s, extra memory over 120 MB -> off); three failed reads -> off; separate Android process; targets 1.5 s per display photo, 60 MB.
- A-8 — new FUEL-039 after FUEL-038 (E:421): flag "typed figure differs from the photo reading".
- A-9 — new FUEL-040 after FUEL-039 (E:422): employer's phone re-reads, shows difference; on only where cross-phone agreement passed.
- A-10 — new WF-40 after WF-39 (E:423): capture quality check, near-duplicate mark, override recorded.
- A-11 — PRV-004 (E:424): notice sentence on training photos, English and Urdu.
- A-12 — ADR-006 lines 96 and 263 (E:425): for the ADR writer; receipt reading is R1.
- A-13 — new PRV-032 after PRV-031 (E:426): training-photo kinds filter.
- A-14 — new PROF-012 after PROF-011 (E:427): NIC, licence number, expiry pre-fill.
- A-15 — §5 non-goals (E:428): remove "No on-device OCR of pumps or receipts" and later-listing of FUEL-020, PAY-045; add R1 sentence, "no model runs on our server or in a cloud service".

## C. Phone facts that bind a UI (E §5 and related)

- Floor phone: "Go-class, 1-2 GB, armeabi-v7a as well as arm64-v8a (ADR-001:36, :116)" (E:23). 32-bit: "LiteRT documents armeabi-v7a... ONNX Runtime's official armeabi-v7a support is unconfirmed" (E:260). Floor class "Go-class, 1-2 GB, 32-bit" (E:249).
- Install and memory: base install under 40 MB, PSS under 90 MB (E:23); models downloaded after install (E:23, E:151, E:548); AI models about 25 MB downloaded (E:257); "under 60 MB of extra peak PSS while reading, on a 1 GB phone" (E:258) [hyp]; phone off if extra peak memory over 120 MB (E:326).
- "Run on demand, never resident. A model loads when the camera screen opens and unloads when it closes" (E:251) [hyp]. "The guide box crops before inference" (E:252).
- Speed targets (waiting person): "display or odometer under 1.5 s; full receipt under 4 s" p95 on a 2 GB 32-bit phone (E:259) [hyp]; "Slower is still friction removed if typing takes longer" (E:259); a read over 5 s gives no proposal and the form saves typed (E:329); FUEL-020 targets 1.5 s per display photo and 60 MB (E:420). Median time-to-save below typing is the M-6 line (E:298).
- Driver's Android at the pump: "Fuel stops are short and the driver is standing outside. A reading must never block saving: if the model is not downloaded, is busy, or OOMs, the form is the same typed form as R1." Failure "silent to the money path and logged" (E:264-265). Location foreground service is on for driver runs (E:289); reader in separate Android process so crash cannot end the duty service (E:331-334). Heat/battery with location unmeasured (E:296, L:309).
- Owner's iPhone: mostly screenshots and PDFs (E:269); PDFKit text layer; Apple on-device text recognition (E:270-271); iOS 18+ / iOS 26+ APIs (E:271); "oldest iPhone the employer app supports" is device (e) (E:287); no Rust reader crate on iPhone (E:446). Arabic/Urdu support on Apple "not confirmed" (E:271).
- Owner's Android PDF text: Android `PdfRenderer` text API only from API 35 "too new for the floor" (E:87), so PDF text uses `lopdf` in the core (R).
- Not on floor phone: vision-language model, on-device training, reading during driving (E:278).
- Model failure never blocks: no mode "worse than today's typed form" (E:343).
- Devices to be measured: (a) Go-edition 1 GB armeabi-v7a; (b) 2 GB 32-bit; (c) 3-4 GB arm64; (d) 6-8 GB; (e) oldest supported iPhone (E:283-287). No measurement exists yet (L:309).

## D. Receipt flows as the person experiences them

### D1. Fuel stop, driver (E:122-131 §3.3, with §3.2 and §5.2)
1. Driver photographs the pump display in the guide box (E:124, E:91 in-app camera only). Quality check can ask for a retake (E:423).
2. Reader reads amount, litres and rate; "the three must agree" (E:124). A field failing a check or below threshold stays empty with the reason (E:36, E:118).
3. Driver photographs the odometer; read within the expected range (E:125).
4. If a receipt is issued, it is read; figures must agree with the display (E:126).
5. Each proposed field is shown beside its crop (E:119, rule written for "the person"); money fields: tap per field (E:119, hyp).
6. Driver "confirms or types"; the phone records typed or accepted values and the model's own reading, "evidence, not a verdict" (E:127).
7. Saving is never blocked; with no model or failure, the typed form (E:264, E:329).
8. Afterwards (employer side, not driver-visible per E:421 "the driver's phone raises no flag"): rule flag FUEL-039 to the employer (E:128); employer may open the bundle and see a re-read (E:130, E:422).
Order of reads before the driver sees anything: text layer, QR, then OCR reader (E:50, E:97-101). Photo is hashed at capture (E:96).

### D2. Payout, employer (E:132-139 §3.4)
1. Employer shares or picks the receipt (PAY-032) (E:134). Reader order: text-layer PDF text, QR, screenshot OCR, photo OCR (E:87-92).
2. Pre-filled: amount, paid date and time, reference, method, bank or app (E:135).
3. Duplicate check runs on reference and file hash (E:136).
4. Employer confirms each money field; pay instructions (PAY-043) shown beside; warning if the receipt's masked destination does not match the driver's stored IBAN or wallet (E:137).
5. Handshake unchanged: the driver's "Received" is the second check (E:138, PAY-033).
Further stated: payout amount against the open item is "shown, never auto-allocated, PAY-041" (E:117).

## E. Gaps a screen designer would need (listed, not filled)

1. Cadence: no feature states a frequency except "once per driver" (PROF-012, E:67) and "3+ readings a day" (odometer, E:64) as value rationale; payout and fuel counts per week/month not stated.
2. No screen layout: how a proposed field, its crop and the confirm tap are arranged; crop size; how the "reason" for an empty field is worded or shown (E:36, E:118, E:119).
3. Whether the person can see the mode (pre-fill/shadow/off) or that a reader is loading/unavailable; no message text for self-test failure, read over 5 s, reader off, or model not yet downloaded (E:264, E:326, E:329). Shadow and off look identical to the person (E:316-317).
4. Download of models: no screen, progress, or Wi-Fi/data rule stated for the "download after first use" (E:548); what the driver sees at first use offline is not stated.
5. Retake prompt wording and the "save anyway" control; how the "likely re-shot" mark looks on an event and who sees it (E:423).
6. PAY-043 mismatch warning: whether the employer can override or must retype; wording; handling when the receipt shows no masked account (E:419; masked account not found in sources, E:609).
7. Duplicate-reference refusal: message and what the employer can do other than void the first record (E:418).
8. "Tap per field" confirmation for money fields is [hyp] pending M-6 (E:119); behaviour for non-money fields (date? reference? NIC?) and for edited fields not stated; undo/edit-after-confirm flow not stated.
9. Which fields count as "money fields" is not listed; field kinds in E:319 include date, reference, NIC, licence.
10. FUEL-039 flag: text shown to the employer, tolerance for "differs", how the bundle displays the crop and both values; whether the driver learns of the flag (stated none on the driver's phone, E:421, but driver notification otherwise not stated).
11. FUEL-040 re-read: waiting time on the employer's phone, and what is shown when the re-read is running or fails; the employer's iPhone path (Apple reader vs LiteRT) for a re-read of digit crops is not stated (E:273 covers spot checks only).
12. Driver-side feedback when typed value differs from reading at capture: stated only as evidence recorded (E:127); whether the driver sees the mismatch at that moment not stated.
13. Category suggestion for expenses (E:65): not in the amendment text; whether it appears and its categories not stated. Parking-sign text (FIND-006) is "later".
14. PROF-012: who confirms the licence expiry (driver per E:427, employer per E:67); how documents are captured (camera vs gallery) not stated; guide box for NIC/licence not stated.
15. Language: whether proposal reasons and warnings appear in English and Urdu not stated except PRV-004 notice (E:424); handwritten/Urdu amounts: abstain and type (E:71, E:92).
16. Accessibility, low light at the pump, glare, one-handed use: not stated beyond the quality gate.
17. Pay-statement/report provenance line "read from receipt, confirmed by <role>" is unruled (E:144, E:430).
18. P39 gaps affecting any designed expectation: no measured small-model OCR on 2-4 GB phones, no faded-thermal, seven-segment or odometer set, no Urdu result, no forgery detection, no Rust-on-Android runtime guide (L:309-314). Confidence thresholds and coverage (target at most 0.5 % wrong; coverage at least 50 %, E:322) are hypotheses, so how often a field comes up empty is unknown.
19. Imported-model state: whether Android uses PP-OCR reader for pump digits or an own digit reader "only if needed" (E:539, E:591) is open; accuracy for pump displays unknown.
20. P39 questions raised, still open: L:320-331 (which receipts carry money facts, runtime size in base install, 32-bit runtimes, Urdu recognizer licences, VLM vs OCR pipeline, where exactness comes from, calibration labels, quantization of digits, licences, correction feedback).

DONE 2026-12-08 00:04 +0500
