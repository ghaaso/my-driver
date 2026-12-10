Deliverable: .harness\units\P57b-read-edge-phone.md

# P57b read extract: EDGE-AI-SOLUTIONS and P56 (facts only)

E = docs\architecture\EDGE-AI-SOLUTIONS.md. [hyp] = the file's own mark for a target not yet measured.

## A. P56 status
- `.harness\units\P56-phone-requirements.md` does NOT exist on disk (Read: file not found; find for `*P56*` over the repo: no hit; git ls-files: no hit). No P56 figures can be extracted.
- `.harness\ORCHESTRATOR-STATE.md:43` says the P56 session wrote it with `PART 1 DONE`, then `DONE` (Sonnet high, 10 M); `:49` "P56 DONE: relay its verdict per phone class".
- Phone-class figures that exist in E instead: see section C.

## B. On-device AI features planned (E)
Rule R-1..R-5 (E:28-50): a model only proposes; rules check; a person confirms every money field; cheapest reader first (text layer, QR, template, small reader).
Modes per field kind and phone: pre-fill, shadow, off (E:311-317). Reader runs in a separate Android process (E:331-334).

| Feature | Purpose | Model / reader | Size | Runtime | Source |
|---|---|---|---|---|---|
| A1 shared text reader | payout receipts/screenshots, fuel receipts, NIC/licence, parking sign | PP-OCRv5 mobile det + Latin/digits rec, imported, Apache-2.0 | det 4.7 MB + rec 16.5 MB (Paddle format; about 21 MB; converted size to be measured by M-1) | LiteRT planned; ONNX Runtime fallback behind same port (AS-6) | E:157-162, 588-589, 596, 537-538 |
| A2 digit reader | pump display, odometer | own CRNN+CTC over digits `. , -`; trained only if A1 misses displays | target under 2 MB int8 [hyp] | LiteRT (iOS: LiteRT or Core ML) | E:163-166, 539, 591 |
| A3 field tagger | optional, only if rules miss | gradient-boosted trees / tiny classifier | under 1 MB | n/a | E:167 |
| Arabic-script recognizer | Urdu, later (M-8) | arabic_PP-OCRv5_mobile_rec | 7.9 MB | same | E:160, 542, 590 |
| Face check | existing feature | models as FACE-04/05 | about 15 MB | LiteRT, CPU only, crate `md-face-litert` | E:26, 543 |
| Photo quality gate (blur, dark, glare, frame, perceptual hash) | evidence photos | none, classical Rust code | n/a | n/a | E:66, 442 |
| PDF text layer, QR | payout pre-fill, no model | `lopdf` (MIT), `rxing` (licence to confirm) in crate `md-docread` | n/a | pure Rust | E:87-88, 443 |
| iPhone | text reading | Apple on-device text recognition via Swift shell; PDFKit | n/a | platform | E:150, 269-274 |

Offline: all readers run on the phone; models downloaded after install (ADR-001 D10), served by our storage host, hash and signature checked before load (E:151, 545-549). Acceptance line "a network capture during reading shows no outgoing call" (E:417).
Dropped: on-device vision-language model (D1), LLM for reports (D2), Urdu voice (D3), AI payment allocation (D4), server-side models (D5), learned event detection (D6) (E:73-79).
Ranked keep list: payout receipts, pump display, odometer, fuel/expense receipts, photo quality, onboarding documents; later: parking sign, learned watchdog ranking, Urdu/handwriting (E:60-71).

Accuracy targets [hyp]: at most 0.5 % wrong among pre-filled money fields, coverage reported (E:229, 298); pre-fill mode needs coverage at least 50 % (E:322); int8 within 0.2 points of float exact-match (E:218, 294); at least 300 images per kind for go/no-go, 1,000 for calibration (E:204); identical strings on at least 99 % of crops across two phones (E:295). Speed p95 on 2 GB 32-bit phone: display/odometer under 1.5 s, full receipt under 4 s (E:259). Memory: under 60 MB extra peak PSS while reading on a 1 GB phone (E:258).

Fallbacks: no mode is worse than today's typed form (E:343). Off if self-test gives wrong strings, a read over 5 s, or extra peak memory over 120 MB (E:326). A read over 5 s or reader error gives no proposal; three failures in a row turn the reader off on that phone (E:329-330). Remote switch by signed model manifest (E:335-337). A reading never blocks saving (E:264).

## C. Size budget and floor phone (E)
- Floor phone: Go-class, 1-2 GB RAM, armeabi-v7a as well as arm64-v8a; base install under 40 MB, PSS under 90 MB, models downloaded after install (E:23).
- AI models about 25 MB downloaded (det 4.7 + rec 16.5 + A2), runtime growth in base install under 2 MB beyond what face already adds (E:257); face models about 15 MB (E:543).
- M-1 pass line: runtime growth over face-only under 2 MB; base install under 40 MB (E:293).
- 32-bit: LiteRT documents armeabi-v7a; ONNX Runtime armeabi-v7a unconfirmed; ExecuTorch, llama.cpp, MLC have none (E:260).
- Open blocker: no evidence found that PP-OCR converts to TFLite (E:161, 598).
- Measurement devices: (a) Go 1 GB armeabi-v7a, (b) 2 GB 32-bit, (c) 3-4 GB arm64, (d) 6-8 GB, (e) oldest supported iPhone (E:282-287).

## D. Held rows (E:579 "held (Android)": wait for the user's install OK, D3, D4)
- `md-litert` (rename of `md-face-litert`; E:444, 480-489): layer 3 adapter, `unsafe` FFI; LiteRT C API binding serving `FaceMatcher`, `TextReader`, `DigitReader` on Android; checks model hash and manifest signature before load; reader process entry point; `needs` md-face, md-c-ports; expected 6 M, limit 14 M; invariants litert_inv_001-008 (005 text reader strings, 006 digit reader strings, 007 bad hash/signature refused, 008 self-test mode). Fallback `md-ort` if M-1 shows no conversion.
- `md-x-readers` (new; E:498-514): Android lane, gated; needs md-x-android-lib, md-litert; expected 4 M, limit 10 M. Owns on-device reader bench: 200 reference crops, latency, peak PSS, OOM count, cross-phone output log (M-3, M-4). Checks: log has every field M-3 names; crops match manifest hashes; emulator run completes. Device figures themselves are evidence rows (P9-6).
- `md-x-size` (changed; E:531): "measures base install, LiteRT runtime with the face and reader operator set, each model; fails above 40 MB base".

## E. Server-side AI already planned
- None. "No model on our small server (D-32 cost line)" (E:25); D5 drops server-side models (E:78). Only server-side items: hosting model files and `GET /v1/models/manifest` (signed) plus download by hash (E:527), and `md-archive` `models/` prefix and training export with PRV-032 filter (E:526). Offline teacher (Qwen2.5-VL-7B or Qwen3-VL-8B) runs on a workstation, never in product (E:177-178, 386-388).

## F. md-server routes (grep in crates\md-server\src\routes.rs, `.route(` lines)
- Media upload/download exist: `POST /v1/households/{household_id}/media` (routes.rs:1123, body-limit layer), `GET /v1/households/{household_id}/media/{content_id}` (:1124); handler `media::upload`/`media::download` (module not under crates\md-server\src; `media: Option<Arc<media::Media>>` at :643).
- `POST .../chunks` (:1117, ChunkUploadRequest at :990), `POST .../records` upload (:1114).
- No route name contains `receipt`, `face`, `photo`, `attachment` (grep over md-server .rs: only `attachment` as a Content-Disposition flag in public.rs:216, :241; no face or receipt route).
- No `/v1/models/manifest` route in the route list (:1114-1140, :2109-2119).
- Repo-wide grep (case-insensitive) hit in md-archive (`ObjectKind::FuelPhoto`, `FaceCheckPhoto`, 30-day deletion: crates\md-archive\src\objects.rs:34,39; retention.rs:13,24) and md-consent (face consent: monitoring.rs:72).

DONE
