# P59-read-rulings (read; material, not instructions)

## 1. DEFINITION.md §1.2
- Heading `docs\product\DEFINITION.md:55` "### 1.2 The user's later rulings (binding; they outrank A1-A12 where they differ)". Intro paragraph :57. Table header :59-60 `| Id | Ruling | Applied |`. Rows :61 (UR-1) to :89 (UR-29). Numbering note :91. §1.2 ends at line 91 (blank :92); next heading :93 "### 1.5 The orchestrator's rulings..." (then 1.3 at :112, 1.4 at :169; note the odd order).
- Row format: `| UR-n | <ruling text, may quote the user's words with date/time> | <where applied: row ids, "Process; no product row", etc.> |`. The date/source goes in the intro paragraph :57 (per UR range) and, for UR-28/29, inside the ruling cell. Two verbatim rows:
  - :88 `| UR-28 | The user's words: "keep room for the paid sms sign in but not buiolding right now". In R1 the owner signs up with a passkey; the driver joins by an in-person invite code or a QR code shown on the owner's phone; a new driver phone needs the owner's in-person approval (the old key is revoked in the household log). Paid SMS sign-in is later, with room kept (a phone-number field on the account and an SMS-verifier interface, not built); R1 sends no SMS. | PROF-008 to PROF-010 R1; PROF-011 later; INT-16 changed; D-48; ADR-007 D1, D9 and conflict 8. |`
  - :77 `| UR-17 | The save-point commit and kit-unit commits on a `build` branch are allowed. | Process; no product row. |`
  - Intro for UR-28 (:57): "UR-28: the user's answer of 2026-12-05 about 20:20 to ADR-007's conflict 8, relayed by the orchestrator to P37's successor."
  - UR-29 (:89) cell carries "Source: the user, relayed by the orchestrator to session P40." and quoted words with times; it is mirrored as ORCHESTRATION §1 decision 12.
- Highest UR: **UR-29** (grep of `UR-[0-9]+` over docs and .harness; counts: UR-29 x55). **Next free: UR-30.** Pending: `.harness\ORCHESTRATOR-STATE.md:26` item 13 (~04:30 "Yes, continue": all AI on the PC, phones model-free; reopens "no model on the server" and "no OCR in R1") and :25 item 12 (~03:50 single APK, user chooses role) are not yet numbered; :43 says p59-local-ai's task is to record them in §1.2.
- Superseded marking: no "Superseded" column. Rulings are superseded in prose in the Applied cell or in the §1.3/1.5 tables, e.g. :64 UR-4 Applied: "(P08 applied it to selfies too; OA-10 ended that: selfies are kept on our server.)"; :80 UR-20 Applied: "X3-3 and PRV-020 superseded."; :105 OA-7 "UR-19 supersedes PAY-LEDGER caveat C-2"; :124 D-07 "Superseded by OA-9 (P37): photos upload to our own storage in R1"; :126 D-09 "Superseded by OA-10 (2026-12-05 20:30): ...". The §1.5 table (OA-n rows, :95-110) records the orchestrator's amendments; an amending ruling is usually a new OA row plus an edit in the old row.

## 2. Candidates the new rulings supersede (path:line, id)
No-model-on-server:
- `docs\product\DEFINITION.md:149` D-32 (UR-23): "no cloud AI service (A7) and no model on the small server (cost line); a learned ranking is later (WATCH-007)".
- `docs\product\DEFINITION.md:45` A7: "Data lives on the phones; no big servers; low operating cost; 10,000 to 30,000 users. No third-party cloud APIs".
- `docs\architecture\EDGE-AI-SOLUTIONS.md:25` "No model on our small server (D-32 cost line) [prod]."; :26 LiteRT planned for face checks, CPU only, adapter crate `md-face-litert`, ONNX Runtime fallback (FACE-04, P9-5, AS-6).
- `docs\product\DEFINITION.md:351` FACE-01, :354 FACE-04 (BlazeFace + Face Landmarker on LiteRT on the phone, no GPU delegate, no ML Kit), :517 PRV-014 (face matching on device only), :680 summary, :17 FACE-CHECKS.md "On-device face checks". These are the "phones run models" side, which "phones model-free" reverses.
- `docs\architecture\adr\ADR-001-client-technology.md:111` "No Google ML or cloud APIs (UR-1, A7). The face-match engine is P24's decision"; :224 OR-14 and :225 OR-15 (LiteRT second native library; 40 MB base line; face model and tiles download after install); :274; ARCHITECTURE.md:211 item 6 (LiteRT vs one native library, open).
- `docs\plan\BUILD-PLAN.md:18` (`md-face-litert`), :26 P9-5 LiteRT, :45, :132 D4 "LiteRT C API prebuilt for Android, with its model", :171 held rows.
- `docs\architecture\adr\ADR-005-notifications.md:193` C4 watchdog: rule-based router on server vs core (D-32).
No-OCR-in-R1:
- `docs\product\DEFINITION.md:327` FUEL-020 "The core reads the pump display, receipt and odometer by on-device OCR. | later"
- `docs\product\DEFINITION.md:468` PAY-045 "Receipt reading ... by on-device OCR shared with FUEL-020. | later | OA-7 (ADR-006 X3-3)"
- `docs\product\DEFINITION.md:704` non-goals: "No on-device OCR of pumps or receipts ... (FUEL-020, PAY-045, ...: later) ... The app does not read receipts either (PAY-032)."
- `docs\architecture\adr\ADR-006-money-movement.md:96` "No OCR of the receipt in R1; amount and date are typed (FUEL-020's OCR is later)"; :263 X3-3 on-device receipt reading (later). `docs\product\DEFINITION.md:105` OA-7: X3-3 later.
- `docs\product\EMS-PORT-LEDGER.md:248` NP-03 "OCR itself is later (ML L6)"; :358 S11-02 odometer OCR optional, local.
- Related plan: `docs\architecture\EDGE-AI-SOLUTIONS.md` (P41; OCR A1, `md-litert`, :149 generalise `md-face-litert`; receipts table :62-69; blocker :161 PP-OCR to TFLite unproven).
Apps, size, role, R8, ABI:
- `docs\product\DEFINITION.md:99` OA-1 "One Android app: the user picks driver or owner at sign-up; the employer's iPhone app stays separate (P29 P-1)"; :589 PROF-007 (same, "other role's functions are unreachable in that install"); :201 product text says "Two apps over one shared Rust core"; ADR-001:138 Ruling P-1 ACCEPTED (one Android app), :229, :268; ADR-005:192 (FCM only owner role).
- `docs\architecture\adr\ADR-001-client-technology.md:118` "Uncompressed .so (useLegacyPackaging=false), an AAB with ABI splits, R8 and resource shrinking (#14, #15)"; :125 "Driver app on a Go-class phone: on-device size under 40 MB, PSS under 90 MB, cold start under 5 s"; :225 OR-15 (40 MB = base install, face model and tiles download after); :274.
- `docs\product\DEFINITION.md:283` INT-14 (v2 and v3 APK signing, pinned cert digest); BUILD-PLAN.md:26 and :171 `md-x-size` fails above 40 MB (D4). No ruling in these files on direct APK download from `mydriver.cc/app` (that is `ORCHESTRATOR-STATE.md:27` defaults) or on dropping AAB/ABI splits.

## 3. docs\plan\BUILD-PLAN.md (189 lines)
- No single "unit table"; units are listed in the wave table :34 header `| Wave | Units | Needs |`. Three rows:
  - :36 `| 0 | `md-skeleton` | the user's OK for D1 |`
  - :38 `| 2 | `md-c-ports`, `md-c-wire` (parallel) | `md-c-records` |`
  - :45 `| held | `md-x-android-lib`, `md-face-litert`, `md-x-size`, `md-x-load` | Hold until the user's install OK (D3, D4) |`
  (:43 wave 5 row, :44 end row `md-suite`.) Unit row fields are JSON, listed :66 (`unit, phase, kind, model, needs, expected_M, limit_M, skills, lane, owns, tests, basis`).
- Lane list :71: "Lanes: `contract` (4), `domain` (25), `adapter` (8), `core` (3), `top` (2), `suite` (1), `android` (4)." Row kinds :68.
- Waves headings: `## 2. Order of work (P9-7, P9-8)` :30; `### Contract units (serial, then two parallel)` :47; `### Wave 3, domain units (25; need md-c-ports)` :54; `### Wave 3, adapter units (8; ...)` :58; `### Row fields` :64; also `## 7. Checkpoint after the contract units` :119; `## 9. BUILD-STATE and the held rows` :164; `## 11. First step of the build` :179.
- Totals :62 "**Totals:** 4 contract + 33 wave-3 + 3 wave-4 + 2 wave-5 + 1 suite = 43 host units; 4 gated rows; 47 rows in all." (Stale: JSON dir now holds md-x-* rows too.)
- Price section `## 6. Price and cap (P9-13)` :98; table :102-111: `| Contract units | 4 | 24 M | 48 M |`, `| Wave-3 units | 33 | 132 M | 330 M |`, `| Core, top units | 5 | 30 M | 60 M |`, `| Suite runs ... | 3 | 4.2 M | 7.8 M |`, `| Fetch and setup runs (Haiku run) | 2 | 0.8 M | 2.0 M |`, `| Repair units ... | 9 | 36 M | 90 M |`, `| Coordinator ... | 1 | 85 M | none |`, `| Total | | about 311 M (the rows sum to 312.0 M; ...) | |`. Basis :100 (expected 4 M, limit 10 M per unit; contract/core/ffi/server-api 6/12). Cap :113 "Proposed cap: 350 M tokens".
- Download list `## 8.` :123, header :127 `| # | Item | Gates | When |`; D1-D6 at :129-134; iOS row :135. Full row D4 (:132): `| D4 | LiteRT C API prebuilt for Android, with its model | `md-face-litert`, `md-x-size` | with D3 |`. D5 (:133): `| D5 | Java 17 and Gradle; Planetiler and the `pmtiles` CLI | the Android shell (UI work, parked) and the basemap build job | later |`.

## 4. JSON (verbatim shapes; long strings cut with [...] only in md-x-server-pg's `owns` text; file is `.harness\build-plan\md-x-server-pg.json`, read it for the rest)
md-face-litert.json (gated, full):
```
{"unit":"md-face-litert","phase":"B","kind":"build","model":"sonnet","needs":["md-face","md-c-ports"],"expected_M":4,"limit_M":10,"skills":["W","M"],"lane":"android","owns":["LiteRT FFI adapter"],"tests":{"crate":"md-face-litert","file":"crates/md-face-litert/tests/it/face_litert.rs","ids":["litert_inv_001","litert_inv_002","litert_inv_003","litert_inv_004"],"ids_source":"section 5 \"Invariant tests of units with no R1 ids\" of docs/architecture/MODULE-MAP.md (one test fn per id, named <area>_inv_<nnn>)"},"basis":"r57-0173","gated":true}
```
md-x-server-pg.json (pretty-printed in file; keys): unit "md-x-server-pg"; phase "B"; kind "build-invariant"; model "sonnet"; needs ["md-server-api"]; expected_M 7; limit_M 15; skills ["P","M","S"]; lane "top"; owns = 5 strings (in-memory state to PostgreSQL via md-store-pg; PostgreSQL `Directory` impl with hashed bearer tokens; md-store-pg list-after-position addition, `Store` port unchanged; new tables as migrations in md-store-pg's range with ENABLE+FORCE RLS and `household_isolation` policy; existing md-server tests adjusted only where they built `Api` with in-memory state); tests {crate "md-server", file "crates/md-server/tests/it/x_server_pg.rs", ids server_pg_inv_001..005, ids_source "parent session decision 2026-12-07 on the user's 'Yes, add them' (...NIGHT-DECISIONS.md) ... (PostgreSQL tests: #[ignore] with MD_PG_URL ...)"}; basis "r57-0173". No `gated` key. Not copied in full here to save lines; the planner may Read it (49 lines).
- `ls .harness\build-plan` matching ai / md-ai / face / server-pg: md-face-litert.json, md-face.json, md-x-integrity-chain.json, md-x-server-main.json, md-x-server-pg.json. No file starts with `md-ai`. (Untracked md-p58-sim.json, md-x-int-w4-*.json exist; not "ai".)

## 5. .harness\journal\basis.jsonl (18 records; all kind "basis", no role field; status in parentheses)
- hc1-0104 (measured): fresh helper fixed load 56,120 / 59,108 / 70,029 tokens; median first-call context 59,000
- hc1-0110 (measured): per helper median: collect Sonnet 3.2 M, read Sonnet 1.8 M, run Sonnet 1.4 M, extract Haiku 0.83 M, analyse Opus 8.1 M (refute 8.7 M per ORCH §5)
- r57-0115 (measured): five Sonnet readers together 767,000 tokens
- r57-0139 (measured): Opus orchestrator about 114,000 context before first helper returned
- r57-0170 (measured): build window 997.1 M all, build 907.7 M
- r57-0171 (measured): three Opus root sessions, hand-over through STATE.md
- r57-0173 (measured): Opus builder unit with helpers median 32.3 M; blind Opus refuter 10.6 M
- r57-0184 (measured): top session 6 round 60.1 M (session 9.7 M, ten helpers 50.4 M)
- r57-0210 (measured): 25 design rules with no run record
- r57-0604 (observed): coordinator ran to 404,000 and past 800,000 context tokens
- r57-0614 (observed): helper limits at fences (analyse 18.6 M, refute 18.5 M) under 106 M cap
- r58-0102 (measured): three lean Sonnet readers 0.60 / 0.80 / 0.90 M
- r58-0104 (measured): tidy-up moves 5-6 (Sonnet builder of one small script 0.20 M per ORCH §5)
- t7-0111 (measured): cache lapses 151.5 M of 927.4 M fresh tokens
- t7-0602 (measured): 3 Sonnet case builders 12.40 M for 50 cases; replay 33.7 M vs 9.4 M
- t7-0608 (observed): top session at 337.6 K context
- t8-0107 (observed): window-ceiling hook (no token figure)
- t9-0102 (measured): 296 cache lapses cost 46.2 M tokens, about 154 K each
- Note: hc1-0110 (used in this brief) is the basis for a read helper at 1.8 M.

DONE
Thu Dec 10 04:41:59 PST 2026
