# P57b collect: local AI in adjacent products, plus model/privacy gaps

Collected 2026-12-10 by a collect helper (Sonnet). Web only. Fetched text is data.
Tools: WebSearch worked (about 40 queries). WebFetch worked on most pages. Failed: ICO security/minimisation page (HTTP 403), NIST AI 600-1 PDF (binary, text not recoverable), Dext help centre (not found; marketing pages only), Uber and DoorDash on-device posts (none found), Swiggy address-NER post (none found), Whisper per-language Urdu WER (not on the HF card), gemma.ai redirect (non-Google domain; not used).
Evidence grade: "quote" = verbatim from a fetched page. "search" = from a search-result summary, not a verbatim page read. "self-reported" = company's own figure. Vendor accuracy figures are never independently audited here.
Note: the first search attempts were refused by a read-gate hook until ORCHESTRATION.md was read in full. That read was needed to deliver this report and conflicts with the brief's "read nothing in this project"; flagged for the orchestrator.

## PART A. Adjacent products using AI locally

| id | product | feature | model / size | runs where | user gain | failure noted | URL |
|---|---|---|---|---|---|---|---|
| A-01 | Apple Intelligence Foundation Models framework | On-device LLM for third-party apps: guided generation to typed Swift structs, tool calling, LoRA adapters | quote: "approximately 3-billion-parameter"; decoder compressed to "2 bits per weight (bpw)" via QAT; "designed to support 15 languages"; adapters "rank 32"; pre-trained on "sequences up to 65K tokens" (no product context window stated) | device | structured output without a server; no per-token cost; works offline (self-reported) | adapters "must be retrained for each new base model version" | https://machinelearning.apple.com/research/apple-foundation-models-2025-updates |
| A-02 | Google ML Kit Document Scanner | Auto capture, edge detection, rotation, crop, filters, stain removal | not stated | device | quote: "The entire document scanner flow operates on-device"; "No camera permission is needed from your app"; "Low binary size impact (all ML models ... downloaded centrally in Google Play services)" | scanner page lists no OCR scripts (search) | https://developers.google.com/ml-kit/vision/doc-scanner |
| A-03 | Google ML Kit Text Recognition v2 | On-device OCR | scripts: Chinese, Devanagari, Japanese, Korean, Latin (search). Arabic script / Urdu not in that list (search; confirm on the languages page) | device | no network call; free | Urdu (Arabic script) not supported by this API on the evidence found | https://developers.google.com/ml-kit/vision/text-recognition/v2 |
| A-04 | Google ML Kit GenAI APIs on Gemini Nano | Summarise, proofread, rewrite, image description, speech recognition, Prompt API | quote: "harness the power of Gemini Nano"; Gemini Nano versions 2, 3, 4 | device via AICore | quote: "Input, inference, and output data is processed locally" | device list is short; "Model availability and version may vary depending on the device's RAM configuration, OS version, and AICore update status"; language support varies by device | https://developers.google.com/ml-kit/genai |
| A-05 | Android Activity Recognition Transition API | Reports start/stop of IN_VEHICLE, walking etc. | Google-trained model, size not stated | device (Play services) | search/blog: Intuit "more reliable solution that also reduced our battery consumption"; Life360 "higher accuracy and reduced battery drain" (customer statements in Google's blog) | none stated in blog | https://android-developers.googleblog.com/2018/03/activity-recognitions-new-transition.html |
| A-06 | MileIQ | Automatic drive detection and logging | motion + location rules; model not stated | phone | no manual start/stop; classify by swipe | search: needs about 0.5 mile of movement to start a drive, up to 1 mile on cell/Wi-Fi location; waits about 15 minutes at rest before showing the drive; short drives may be missed; filters walking and flights | https://support.mileiq.com/hc/en-us/articles/204475585-What-determines-a-drive |
| A-07 | Everlance | Auto mileage tracking | GPS + motion sensors; not stated | phone | hands-free trip log | search: starts GPS "once motion is detected at about 5 MPH"; help says automatic tracking "is still not 100% accurate"; background location drains battery (third-party review); free plan capped at 30 auto trips a month | https://help.everlance.com/hc/en-us/articles/4403478082189-Tracking-Preventing-Tracker-Trouble |
| A-08 | Grab driver app telematics | Crash detection on phone; harsh braking, cornering, speeding report | rules + filters (low-pass, Kalman), ML safe-driving score; no size | crash rule on device; reports built on backend after the trip | quote: sensors "sampled at much more than 1 Hz"; safety report next day | quote: "data collected from two wheel vehicles tend to be noisier"; no accuracy figure given; low-end phones lack a gyroscope so cornering falls back to lateral acceleration plus GPS bearing | https://engineering.grab.com/using-mobile-sensor-data-to-encourage-safer-driving ; https://engineering.grab.com/telematics-at-grab |
| A-09 | Motive AI Dashcam | In-cab phone use, drowsiness, lane swerve, eating detection | search: Qualcomm QCS6490 "30+ high-precision AI models running simultaneously" | device alerts; cloud validation (EVE) | quote: "detect 20+ safety events with up to 99% accuracy" (self-reported); "More than 80% of safety events validated by EVE are delivered without human review" | quote: "no AI model is perfect", false positives "can happen"; low-confidence events go to a "400+ member global Safety Team" | https://gomotive.com/blog/motive-event-validation-engine-filter-false-positives/ |
| A-10 | Samsara AI dash cam | Phone use, no seat belt, speeding, drowsiness, bridge-strike, collision alerts | search: drowsiness model "based on over 17 fatigue indicators" (self-reported) | camera firmware (edge) plus cloud | in-cab alert with no cloud latency | no third-party accuracy found; figures self-reported | https://www.samsara.com/ca/blog/ai-at-the-edge-stopping-bridge-collisions |
| A-11 | Netradyne Driver-i | Driver and road scene analysis, in-cab alerts | embedded in edge device; size not stated | device | search: works with poor connectivity; "sensitive video data remains secure within the vehicle" | trade press repeats vendor claims; upload rules not stated | https://www.sdcexec.com/transportation/fleet-management/news/22951518/netradyne-netradyne-introduces-edge-ai-platform-for-smarter-fleet-management |
| A-12 | Geotab GO Focus Plus | Distraction, tailgating, fatigue, phone use | quote (search): "runs continuous AI inferencing on the device"; collision classifier trained on "over 3.6 million vehicles" | device, cloud-trained models pushed down (patent: edge reversing model "updated based on a centralized ... model") | alerts "in milliseconds" (self-reported) | marketing blog, no failure data | https://www.geotab.com/blog/edge-ai-future-fleet-safety/ |
| A-13 | Lytx DriveCam MV+AI | In-cab alerts; "risk identification without recording" | not stated | in vehicle and cloud | search: alerts without recording video; "about 95% accuracy" (self-reported) | behaviour count conflicts across pages (60+ in 2020, 100+ later) | https://www.lytx.com/video/mv-ai-technology |
| A-14 | Nauto | Driver distraction/drowsiness and predictive collision | multi-task CNN; size not stated | in vehicle (works with no mobile or internet connection) | search: "more than 90 percent" alert accuracy from "more than 10" indicators (self-reported) | independent VTTI assessment is cited only by a trade site | https://www.nauto.com/blog/predictive-ai-fleet-safety |
| A-15 | Expensify SmartScan | Receipt OCR into merchant, amount, date, currency, tax | OCR + receipt parsers + human check on low confidence | cloud | no typing of receipts | search: Expensify says best OCR is right "around 85% of the time"; a separate Expensify post claims 98% (self-reported); G2 users report faded and foreign-language receipts fail | https://use.expensify.com/blog/mastering-accuracy-for-receipts |
| A-16 | Dext | Receipt and invoice extraction | not stated | cloud | search: "over 99% accuracy" (self-reported); "nothing is published to your accounting software without your review" | G2 users: supplier name not always right | https://dext.com/us/business-owners/data-extraction |
| A-17 | Ramp | Receipt capture, match to card transaction, GL coding | OCR + rules; transaction embeddings with triplet loss | cloud | search: receipt match "90%+ accuracy" (self-reported); auto-verified when amount matches and date or merchant matches | no categorisation-model post found | https://support.ramp.com/receipt-verification ; https://engineering.ramp.com/transaction-embeddings |
| A-18 | HomePay (Care.com) | Household payroll: tax calc, withholding, filing | rules; no AI claimed | cloud | search: user approves each payroll, service files and pays taxes | none; marketing only | https://www.care.com/homepay |
| A-19 | ApnaStaff / AttendAssist / HelperTrack (India household-staff apps) | One-tap attendance, auto salary deduction, salary slip | no AI claimed | phone; AttendAssist is "entirely offline" | search: one tap per day; auto deductions for absences and advances | none found; no voice or AI feature in any result | https://devravik.github.io/attendassist/maid-attendance-app/ |
| A-20 | Swiggy last-mile POI work | Gate and entry-point finding from delivery GPS traces | not stated | own backend | search: about 70% accuracy before human validation (self-reported) | needs human validation | https://daily.dev/posts/pois-for-hyperlocal-delivery-a-data-centric-approach-to-the-last-last-mile-wpz78sfkg |

Not found (searched, nothing usable): Uber and DoorDash posts on on-device ML in the driver app; Swiggy address-parsing NER post; Google sleep API; fuel-card or odometer-reading products; voice-note-to-structured-entry products in household apps. Zero products are listed for these; no figures were invented.

### Patterns seen across products
- Detect on the device, verify in the cloud. Motive, Lytx and Expensify all pair a local or first-pass result with a confidence score and a human review of low-confidence cases. Motive: "More than 80% ... delivered without human review", so about one in five still gets a person.
- Alerts that must be instant run on the device (Samsara, Netradyne, Nauto, Geotab). Reporting and coaching run after the trip (Grab: report "the next day").
- Phone trip detection is rules on motion plus location, not a big model, and it has a distance or speed gate (MileIQ about 0.5 mile; Everlance about 5 MPH). Result: short trips are missed and a rest delay (MileIQ about 15 minutes) shows the log late.
- Phone platforms now give trip and activity detection as an OS service (Activity Recognition Transition API), claimed to cut battery against home-made detection (customer statements).
- Receipt capture is a pipeline: camera-side crop and edge detection (ML Kit, on device), OCR, parsers, then a confirm screen. Expensify says raw OCR alone is about 85%, so the parsers and the confirm step carry the rest.
- Human confirmation before posting is the norm: Dext publishes nothing without review; Ramp auto-verifies only when amount plus date or merchant match (a plain rule, not a model).
- Matching a receipt to a bank or card line uses simple field rules first (amount equal, date or merchant equal) before any learned model.
- Vendors admit noise: Grab on two-wheel phones, G2 users on faded or foreign receipts, Everlance "not 100% accurate". Every accuracy figure above is self-reported.
- Apple and Google both put small LLMs on the phone with structured-output hooks (@Generable, Prompt API) and say data stays local; device lists and language support limit reach.
- Household-staff apps in the sources are tap-based and several are offline-first; none shows an AI feature, so AI there is open ground, not proven value.
- Privacy is a selling point: Lytx recording-free mode, Netradyne "video stays within the vehicle", AttendAssist "never leaves your device".

## PART B. Gaps

### B1 Urdu and romanized Urdu

| id | model | what is stated | licence | URL |
|---|---|---|---|---|
| B1-01 | Whisper large-v3 | quote: "99 languages" tag; Urdu not named on the card; no Urdu WER on the card; 1550 M params; "1 million hours of weakly labeled audio and 4 million hours of pseudo-labeled audio"; only per-language figure on card is Hindi WER 26.8 (Vaani) | Apache-2.0 | https://huggingface.co/openai/whisper-large-v3 |
| B1-02 | Whisper Urdu, third-party (search, not official) | large-v3-turbo Urdu fine-tune WER about 26.2 on Common Voice 17; large-v3 fine-tune FLEURS WER 21.8; a 2026 corpus paper reports zero-shot large-v3 average WER about 0.29 without and 0.53 with code-switching, and that it sometimes writes English in Urdu script | per card | https://huggingface.co/kingabzpro/whisper-large-v3-turbo-urdu |
| B1-03 | Meta MMS-1B-all (ASR) | quote: "fine-tuned from facebook/mms-1b on 1162 languages"; Urdu in three scripts: "urd-script_arabic", "urd-script_devanagari", "urd-script_latin" (latin is the nearest to romanized Urdu); card lists a mean WER 22.54 on the open-asr-leaderboard (an average over English sets, not Urdu); a 2023 community post says output came out in Roman letters | CC-BY-NC 4.0 (non-commercial) | https://huggingface.co/facebook/mms-1b-all |
| B1-04 | Meta MMS-TTS Urdu | quote: 36.3M parameters; "urd-script_arabic" text-to-speech; "non-deterministic" so fix a seed | CC-BY-NC 4.0 | https://huggingface.co/facebook/mms-tts-urd-script_arabic |
| B1-05 | NLLB-200 / SeamlessM4T | search: Urdu code urd_Arab in NLLB-200; Seamless paper lists "urd | Urdu | Arab | medium" for speech and text | NLLB CC-BY-NC (not verified here) | https://arxiv.org/pdf/2312.05187 |
| B1-06 | Aya Expanse 8B | quote: "We cover 23 languages" and the list has Hindi and Persian; Urdu is not in the list; 8 billion params; 8K context | CC-BY-NC | https://huggingface.co/CohereLabs/aya-expanse-8b |
| B1-07 | Gemma 4 E2B | quote: "Out-of-the-box support for 35+ languages, pre-trained on 140+ languages"; Urdu not named on the card text read | Apache-2.0 | https://huggingface.co/google/gemma-4-E2B-it |
| B1-08 | Gemma 3 | search: "over 140 languages" in training data; 128K context for 4B and up, 32K for 1B and 270M | Gemma terms (not verified) | https://ai.google.dev/gemma/docs/core/model_card_3 |
| B1-09 | Qwen3 / Qwen3.5 | quotes: Qwen3 "100+ languages and dialects"; Qwen3.5 "Expanded support to 201 languages and dialects"; neither card names Urdu | Apache-2.0 | https://huggingface.co/Qwen/Qwen3-4B |
| B1-10 | Phi-4-mini | quote: language list starts "Arabic, Chinese, Czech, Danish, Dutch, English, Finnish, French, German"; Urdu not in the list | MIT | https://huggingface.co/microsoft/Phi-4-mini-instruct |

Key facts B1:
- No model card read states an Urdu WER. Official cards for Whisper, Gemma 4, Qwen3, Qwen3.5 do not name Urdu. Any Urdu claim for them needs a test on real Urdu audio and text.
- Only MMS (ASR and TTS) and Seamless/NLLB name Urdu on their own pages. MMS is non-commercial (CC-BY-NC), which may bar a paid product.
- MMS-1B-all offers a latin-script Urdu variant, the only direct handle on romanized Urdu found.
- Third-party Whisper Urdu fine-tunes show roughly 21-26 WER, and a larger WER with code-switching. These are community figures, not the publisher's.
- Aya Expanse covers Hindi and Persian but not Urdu.

### B2 Small model cards

| id | model | size | licence | context | languages | tool calling | structured output |
|---|---|---|---|---|---|---|---|
| B2-01 | Gemma 4 E2B | quote: "2.3B effective", "(5.1B with embeddings)" | Apache-2.0 | 128K | 35+ out of box, 140+ pre-trained | quote: "Native support for structured tool use" | not named on the card read |
| B2-02 | Gemma 4 E4B | effective 4B (search; table not read) | Apache-2.0 | 128K (search) | as E2B | as E2B | not verified |
| B2-03 | Qwen3-4B | "4.0B" (3.6B non-embedding) | Apache-2.0 | 32,768 native, 131,072 with YaRN | "100+ languages and dialects" | quote: "excels in tool calling" | not named |
| B2-04 | Qwen3.5-4B | "4B" LM; safetensors 5B (vision encoder) | Apache-2.0 | quote: "262,144 natively and extensible up to 1,010,000" | 201 languages and dialects | quote: "excels in tool calling" | not named; has vision |
| B2-05 | Phi-4-mini-instruct | 3.8B | MIT | 128K | Arabic, Chinese, Czech ... (no Urdu) | yes; quote: "could sometimes hallucinate function names or URL's" | not named |
| B2-06 | Granite 4.0 Micro | 3B | Apache-2.0 | 128K | English, German, Spanish, French, Japanese, Portuguese, Arabic, Czech, Italian, Korean, Dutch, Chinese | yes, OpenAI function schema | not named; tool calls return JSON in tags |
| B2-07 | SmolLM3-3B | 3B | Apache-2.0 | trained 64k, "up to 128k tokens using YARN" | 6 native (English, French, Spanish, German, Italian, Portuguese); some Arabic, Chinese, Russian | quote: "supports tool calling" (xml_tools or python_tools) | via tool JSON; dual reasoning mode (/no_think) |
| B2-08 | Gemma 3 | 270M, 1B, 4B, 12B, 27B (search) | Gemma terms | 128K (4B+), 32K (1B, 270M) | 140+ (training) | not verified | not verified |

Qwen3 0.6B-9B other sizes and Qwen3.5 other sizes were not read (only the 4B cards).
Key facts B2:
- Apache-2.0 or MIT for Gemma 4, Qwen3/3.5, Granite 4, SmolLM3, Phi-4-mini: no royalty or use limit seen.
- Only Gemma 4 E2B lists audio input (30 seconds max), as ASR and speech-to-translated-text.
- Every card points to tool calling; none of the cards read promises schema-valid JSON, so a constrained decoder or parser must check output.
- Gemma 4 "effective" size hides the 5.1B total in memory with embeddings.

### B3 Local TTS and OCR

| id | model | size | licence | languages | speed / accuracy stated | URL |
|---|---|---|---|---|---|---|
| B3-01 | Piper | not stated on page | engine GPL-3.0; each voice has its own licence | quote: "fast and local neural text-to-speech engine"; Urdu: community thread says a male voice (Fasih) exists and a community female voice (Aegis) was trained, non-commercial (search; unverified in the voices repo) | none on page | https://github.com/OHF-Voice/piper1-gpl |
| B3-02 | Kokoro-82M | 82 million | Apache-2.0 | page says 8 languages and 54 voices (v1.0); names none; no Urdu named | "under $1 per million characters" (hosted price, self-reported); no benchmark | https://huggingface.co/hexgrad/Kokoro-82M |
| B3-03 | MMS-TTS Urdu | 36.3M | CC-BY-NC 4.0 | Urdu (Arabic script) | none | https://huggingface.co/facebook/mms-tts-urd-script_arabic |
| B3-04 | PaddleOCR PP-OCRv5 arabic_mobile_rec | size not stated | not stated on page read | quote: "Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English" | quote: 81.27% on its set of 2,676 text images, "22.83% improvement" over the prior model; docs claim 106 languages (search) | https://www.paddleocr.ai/latest/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html |
| B3-05 | PaddleOCR-VL | 0.9B (NaViT-style encoder + ERNIE-4.5-0.3B) (search) | not read | 109 languages incl. Arabic-script group with Urdu per the paper (search) | a newer 1.6 version exists | https://huggingface.co/paddlepaddle/PaddleOCR-VL |
| B3-06 | Tesseract `urd` | traineddata; fast = smaller integer LSTM | Apache-2.0 (tessdata repo) | quote: row "urd | Urdu" marked present in 4.0.0 tessdata, best and fast | tessdata_fast "faster but probably a little less accurate than tessdata_best" | https://github.com/tesseract-ocr/tessdoc/blob/main/Data-Files-in-different-versions.md |
| B3-07 | docTR | not stated | not read | detection: DBNet, LinkNet, FAST; recognition: CRNN, ViTSTR, PARSeq, VIPTR (search) | no official Arabic-script model found; community PARSeq Arabic checkpoints exist, unverified | https://github.com/mindee/doctr |
| B3-08 | Qwen VL (Qwen2.5-VL, Qwen3-VL) | 3B, 7B (Qwen2.5-VL); 2B, 4B (Qwen3-VL) (search) | not read | Qwen blog says structured output from "scanned invoices and forms" | no receipt benchmark from the publisher found | https://qwenlm.github.io/blog/qwen2.5-vl |

Key facts B3:
- Tesseract and PP-OCRv5 both name Urdu on official pages. ML Kit text recognition does not (scripts: Chinese, Devanagari, Japanese, Korean, Latin).
- PP-OCRv5's 81.27% is on a mixed Arabic-group test set, not Urdu receipts; a test on real receipts is needed.
- Piper's Urdu voices are community work and may be non-commercial; Kokoro does not name Urdu; MMS-TTS Urdu is non-commercial.

### B4 Privacy guidance for AI on personal data (location, receipts, voice) on a self-hosted server

| id | source | status | actionable rules |
|---|---|---|---|
| B4-01 | UK ICO, Guidance on AI and data protection (search; page 403 on the security chapter) | not a statutory code; "under review" after the Data (Use and Access) Act | (1) Give each processing operation its own purpose and lawful basis. (2) Use data protection by design and by default. (3) Find "the least personal data needed" and process only that. (4) Assess security risks of the AI system, not only the server. (5) Special category data needs an extra condition. (6) Check Article 22 if a decision is fully automated. |
| B4-02 | NIST AI 600-1 Generative AI Profile (PDF not readable; search-only) | published profile | (1) Data privacy risk: "leakage, unauthorized use, or de-anonymization of personal data" (search). (2) MS-2.10-001: test whether outputs reveal training data or personal data (search summary). (3) Align use with applicable privacy law. Exact action text was not verified. |
| B4-03 | EDPB Opinion 28/2024 (EDPB news page quote) | adopted 17 Dec 2024 | (1) Anonymity per model, case by case: "very unlikely ... to directly or indirectly identify individuals". (2) Legitimate interest passes only a three-step test (purpose, necessity, balance). (3) Unlawfully processed data "could have an impact on the lawfulness of its deployment, unless the model has been duly anonymised". (4) Mitigating measures can be technical, easier rights handling, more transparency. (5) Right to object applies (search). |
| B4-04 | Pakistan Personal Data Protection Bill | not law (search, status late 2026) | The 2023 draft got Cabinet approval in July 2023 and is not enacted; no data protection authority exists; Ministry of IT released a draft Data Governance Policy in June 2026. Enforcement falls on the PECA cybercrime law. Rules to follow meanwhile: treat the draft and a recognised standard (UK ICO) as the working bar; keep data local; recheck status at build time. |

Key facts B4:
- ICO, NIST and EDPB are all stated for models trained on personal data; a self-hosted server using a published model for inference mainly faces the data minimisation, purpose and security rules.
- Self-hosting keeps location, receipts and voice out of external AI APIs; the sources do not address a home-hosted server directly.
- Pakistan has no enacted data protection law; do not rely on a Pakistani regulator; verify before launch.
- NIST and ICO security chapters were not read in primary text; confirm wording before citing.

DONE 2026-12-10 03:25
