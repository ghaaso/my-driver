# P59-edits

## Edits (line numbers after editing)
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

## (i) JSON parse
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

## (ii) grep UR-3[01]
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

## (iii) git diff --stat
warning: in the working copy of 'docs/plan/BUILD-PLAN.md', CRLF will be replaced by LF the next time Git touches it
warning: in the working copy of 'docs/product/DEFINITION.md', CRLF will be replaced by LF the next time Git touches it
 .harness/build-plan/md-face-litert.json |  3 ++-
 .harness/build-plan/md-x-size.json      |  3 ++-
 docs/plan/BUILD-PLAN.md                 | 39 ++++++++++++++++++++++++++++++---
 docs/product/DEFINITION.md              | 20 +++++++++--------
 4 files changed, 51 insertions(+), 14 deletions(-)

DONE
Thu Dec 10 04:47:51 PST 2026
