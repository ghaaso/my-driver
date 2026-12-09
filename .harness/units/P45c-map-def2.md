# P45c-map-def2: requirement map, DEFINITION.md section 3 subsections 3-6 (FUEL-MILEAGE, FACE-CHECKS, WORKFLOW, PAY-LEDGER)

Slice: DEFINITION.md section 3 subsections 3 FUEL-MILEAGE, 4 FACE-CHECKS, 5 WORKFLOW, 6 PAY-LEDGER (file lines 308-469 by grep; the brief's 304-470 are the Read tool's line numbers). Date 2026-12-09. Ids: 147.

Basis: landed units from .harness/landings.jsonl (through md-x-dui-me; md-x-dui-duty and md-x-dui-join are branches, not landed; md-face-litert and md-x-int-android-shell not landed). Owner views built in md-owner: 15 of 34 (crates/md-owner/src/lib.rs:25 list; INTEGRATION-PLAN.md:165-168 slice; the rest answer notBuilt, with "later rows" and no row id). Driver pages: designed in docs/design/DRIVER-UI.md, rows md-x-dui-*; no driver views or commands in the backend yet (DRIVER-UI.md:17, 109). Face checks are off by default D5 (INTEGRATION-PLAN.md:384). Backend cells give the build-plan rows whose text names the id, the first source hit and first test hit (grep of the id; a hit is evidence the id is named there, not a test verdict). Gap cell "a; b" means both kinds apply. "parked" = DEFINITION.md Release column later or out (the ruling is the definition row itself, with its Changed-by decision).

| id | text (short) | backend: landed unit / row / crate:file | app: owner page / driver page / row | gap? |
|---|---|---|---|---|
| FUEL-001 | The core records each fuel event with litres, amount, fuel type, full | md-fuel (landed); md-fuel/src/events.rs:2 | D:fuel (DRIVER-UI.md:52, md-x-dui-duty); camera | shell; driver-backend |
| FUEL-002 | Each fuel event carries an elapsed-realtime stamp, a location, its accuracy radius | md-fuel (landed); md-fuel/src/events.rs:2 | D:fuel (fuel_record, DRIVER-UI.md:104) | driver-backend |
| FUEL-003 | The core records an odometer photo reading at each shift start, shift | md-fuel (landed); md-fuel/src/odometer.rs:2 | D:duty odometer card, D:fuel (DRIVER-UI.md:49,52); camera | shell; driver-backend |
| FUEL-004 | The vehicle profile holds tank capacity, fuel type, rated economy, and plate/dashboard | md-fuel (landed); md-fuel/src/vehicles.rs:2 | O:edit-vehicle, hh-car (owner-ui pages/household.js); view and save_vehicle not wired (INTEGRATION-PLAN.md:168) | other: owner vehicle views/commands not wired |
| FUEL-005 | The core computes phone trip distance from fixes passing an accuracy gate, | md-maps-match (landed); md-maps/src/geometry.rs:142; test md-maps/tests/it/maps_match.rs:1 | automatic on phone; background location needs shell (DRIVER-UI.md:15) | shell |
| FUEL-006 | For each interval the core compares odometer distance with GPS distance and | md-fuel (landed); md-fuel/src/odometer.rs:3 | O:flag, evidence (views built, md-owner views/home.rs:28-29) | no |
| FUEL-007 | The core keeps a per-vehicle consumption baseline from full-to-full intervals (median, MAD), | md-fuel (landed); md-fuel/src/baseline.rs:2 | O:vehicle baseline (view vehicle not wired); flags carry baseline in evidence | no |
| FUEL-008 | The core computes a fuel gap only between full fills, as the | md-fuel (landed); md-fuel/src/gaps.rs:2 | O:flag, evidence (built) | no |
| FUEL-009 | The core raises the D6 rule flags: tank capacity, double fill, odometer | md-fuel (landed); md-fuel/src/gaps.rs:2; test md-fuel/tests/it/fuel.rs:933 | O:flag, evidence (built; FlagKind::FuelBundle views/home.rs:76) | no |
| FUEL-010 | The core raises statistical flags with a modified z-score per interval (label | md-fuel (landed); md-fuel/src/gaps.rs:3 | O:flag, evidence (built) | no |
| FUEL-011 | Statistical flags reach the employer with the confirm option from the first | md-fuel (landed), md-x-core-fuel (landed); md-core/src/x_fuel.rs:5; test md-server/tests/it/x_core_fuel.rs:1 | O:flag with confirm (built, commands/home.rs:38) | no |
| FUEL-012 | Each flag produces an immutable evidence bundle with readings, photos and hashes, | md-fuel (landed), md-x-core-fuel (landed), md-x-record-kinds-2 (landed); md-core/src/x_fuel.rs:5; test md-server/tests/it/x_core_fuel.rs:1 | O:evidence (built, views/home.rs:29); D:pay-notice (DRIVER-UI.md:87) | no |
| FUEL-013 | The employer receives a confirm-to-deduct prompt for a bundle, and a confirmation | md-flags-engine (landed); md-flags/src/engine.rs:70 | O:flag confirm_deduction (commands/home.rs:38, built) | no |
| FUEL-014 | After confirmation the driver is notified with the full bundle, and the | md-notify-outbox (landed); md-notify/src/message.rs:65 | D:pay-notice, no reply field (DRIVER-UI.md:87, md-x-dui-pay landed) | driver-backend |
| FUEL-015 | The employer app (Android and iOS) can take an odometer spot-check photo | md-fuel (landed); md-fuel/src/odometer.rs:2 | O:spot-check page (owner-ui household.js); view spot-check and save_spot_check not wired; camera | shell; other: owner spot-check view/command not wired |
| FUEL-016 | The fuel log is hash-chained and append-only and is replicated to the | md-fuel (landed), md-x-core-fuel (landed), md-x-record-kinds-2 (landed); md-core/src/x_fuel.rs:4; test md-server/tests/it/x_core_fuel.rs:1 | none needed (replication, no page) | no |
| FUEL-017 | Nothing is purged: fuel events, interval results, raw traces and photos stay | md-archive (landed); test md-archive/tests/it/archive.rs:1 | O:month fetch_archive (stand-in); D:records (DRIVER-UI.md:97) | no |
| FUEL-018 | The price check uses an official notified fuel-price list that the employer | md-fuel (landed); md-fuel/src/price.rs:2 | O:hh-car fuelPrices (view not wired); server job landed (md-x-server-feeds) | no |
| FUEL-019 | The core map-matches traces on the driver's phone (HMM/Viterbi) over the offline | md-maps-match (landed); md-maps/src/matcher.rs:52; test md-maps/tests/it/maps_match.rs:1 | O:hh-rules mapPack (view not wired); phone road-pack download: no wiring found in md-client/md-ffi | other: road pack delivery to phone not wired |
| FUEL-020 | The core reads the pump display, receipt and odometer by on-device OCR. | none | none | parked: Release later (DEFINITION.md:327) |
| FUEL-021 | An OBD-II source adapter plugs in behind the distance and fuel source | none | none | parked: Release later (DEFINITION.md:328) |
| FUEL-022 | The location check takes station locations learned on the phone or from | none | none | parked: Release later (DEFINITION.md:329) |
| FUEL-023 | The core computes trace distance in-house, as matched edge lengths plus a | md-maps-match (landed); md-maps/src/matcher.rs:265; test md-maps/tests/it/maps_match.rs:1 | none needed (computation) | no |
| FUEL-024 | The path-sum needs 5 trusted samples and excludes mock fixes, fixes over | md-maps-match (landed); md-maps/src/geometry.rs:142; test md-maps/tests/it/maps_match.rs:1 | none needed (computation) | no |
| FUEL-025 | The trace sampler runs for the whole shift (no 4-hour cap), and | md-location (landed), md-x-core-fuel (landed); md-core/src/x_fuel.rs:3; test md-server/tests/it/x_core_fuel.rs:1 | whole-shift recording needs foreground service (DRIVER-UI.md:15, 110) | shell |
| FUEL-026 | The core holds several vehicles per household, the driver-to-vehicle assignment, and per-vehicle | md-fuel (landed); md-fuel/src/vehicles.rs:3 | O:edit-vehicle, hh-car (views/save_vehicle not wired) | other: owner vehicle views/commands not wired |
| FUEL-027 | The vehicle entity keeps its own odometer history, service history and fuel | md-fuel (landed); md-fuel/src/vehicles.rs:3 | O:vehicle (view not wired) | other: owner vehicle view not wired |
| FUEL-028 | A photo counts as evidence only after its stored bytes are checked: | md-fuel (landed); md-fuel/src/events.rs:3 | none needed (server check) | no |
| FUEL-029 | A fuel entry logged offline is held as pending and counted in | md-fuel (landed), md-x-core-fuel (landed); md-core/src/x_fuel.rs:6; test md-server/tests/it/x_core_fuel.rs:1 | D:fuel 'Saved, sends when online' (DRIVER-UI.md:32) | driver-backend |
| FUEL-030 | Leg ladder: breadcrumb sum if at least straight line, else straight line | none | none | parked: Release later (DEFINITION.md:337) |
| FUEL-031 | Origin fallbacks and origin sanity: fence centre for a missing or far | none | none | parked: Release later (DEFINITION.md:338) |
| FUEL-032 | Round trip: outbound + measured return, else outbound x 2; rounded once | none | none | parked: Release later (DEFINITION.md:339) |
| FUEL-033 | Route fuel at a per-km rate, with the rate snapshotted onto each | none | none | parked: Release out (DEFINITION.md:340) |
| FUEL-034 | The media pipeline for receipt and odometer photos: photos upload to the | md-sync (landed) | none needed; phone camera upload via shell | no |
| FUEL-035 | A fuel-tank model derived from fills and distance, flagging a negative tank | none | none | parked: Release later (DEFINITION.md:342) |
| FUEL-036 | Completion-form rules: rupees to integer paisa at the boundary, rows need a | none | none | parked: Release out (DEFINITION.md:343) |
| FUEL-037 | Auto fuel resolving under 1 km prompts manual entry. | none | none | parked: Release out (DEFINITION.md:344) |
| FUEL-038 | The employer can mark a named place (MOV-017) as a fuel station, | md-fuel (landed), md-x-core-fuel (landed); md-core/src/x_fuel.rs:3; test md-server/tests/it/x_core_fuel.rs:1 | O:edit-place fuelStation switch (view/save_place not wired) | other: owner save_place/edit-place not wired |
| FACE-01 | The employer sets, per driver, the face-check mode (off / selfie evidence | md-face (landed); md-face/src/records.rs:2 | O:hh-driver face, setup-face, edit-rule face (views not wired); D5 default off (INTEGRATION-PLAN.md:384) | other: owner face settings not wired |
| FACE-02 | Before enrolment the driver gives separate, explicit, recorded consent; withdrawal is as | md-consent (landed); md-consent/src/monitoring.rs:2 | D:consent, face-enrol (DRIVER-UI.md:44-45; md-x-dui-join) | driver-backend |
| FACE-03 | Enrolment starts only after the employer confirms with a one-time code shown | md-face (landed); md-face/src/flow.rs:2 | O:setup-face (view setup built, step face views/home.rs:271); D:face-enrol (DRIVER-UI.md:45); camera | shell; driver-backend |
| FACE-04 | Face detection and landmarks run on the phone with BlazeFace short-range and | md-face (landed) | row md-face-litert (wave E; crate md-face-litert exists, not landed); D5 (INTEGRATION-PLAN.md:384) | other: md-face-litert not landed, D5 off |
| FACE-05 | Matching is 1:1 on the phone with one quantised MobileFaceNet-class embedding (<= | md-face (landed); md-face/src/flow.rs:116 | row md-face-litert (wave E); D5 | other: md-face-litert not landed, D5 off |
| FACE-06 | A check passes liveness only if both a random 2-3 landmark-action sequence | md-face (landed); md-face/src/flow.rs:168 | D:face-check (DRIVER-UI.md:54); camera | shell; driver-backend |
| FACE-07 | The enrolment template is encrypted with an Android Keystore key, stays on | md-face (landed); md-face/src/records.rs:36 | Keystore in row md-x-int-android-shell (INTEGRATION-PLAN.md:313) | shell |
| FACE-08 | A transaction is at most 3 attempts within 30 s; a window | md-face (landed); md-face/src/attempts.rs:2 | O:inbox, flag (built); D:face-check locked state (DRIVER-UI.md:83) | driver-backend |
| FACE-09 | The employer resolves a flagged check with a manual presence confirmation, recorded | md-face (landed); md-face/src/records.rs:103 | O:face-checks (view not wired, INTEGRATION-PLAN.md:119,168) | other: owner face-checks view not wired |
| FACE-10 | A failed face check is a flag sent to the employer for | md-face (landed); md-face/src/flow.rs:131 | O:flag with confirm (built) | no |
| FACE-11 | Each check writes a local record (time, mode, liveness result, match score | md-face (landed); md-core/src/x_records.rs:107 | none needed (record) | no |
| FACE-12 | An evidence photo (one low-resolution probe frame) is kept only for a | md-face (landed); md-face/src/retention.rs:2 | O:evidence photos (view built); deletion job no page | no |
| FACE-13 | Frames come only from the app's camera pipeline, the nonce is bound | md-face (landed), md-x-record-kinds-2 (landed); md-face/src/flow.rs:168 | none needed (flags) | no |
| FACE-14 | The model bundle is no more than about 15 MB and the | md-face (landed); md-face/src/flow.rs:233 | row md-x-size (wave E, release APK) | other: md-x-size row planned, wave E |
| FACE-15 | Before launch, threshold and presentation-attack model are calibrated on a launch-population crew, | md-face (landed); md-face/src/flow.rs:238 | none; launch-population calibration with real crew, no row found | other: calibration crew run, no row |
| FACE-16 | Every template and check record carries the model version, and a model | md-face (landed); md-face/src/records.rs:6 | D:face-enrol re-enrol (DRIVER-UI.md:45) | driver-backend |
| FACE-17 | Further attestation of the face-check path, if P09 adds it; Play Integrity | none | none | parked: Release later (DEFINITION.md:367) |
| FACE-18 | A screen-light challenge is added as an extra indoor liveness signal. | none | none | parked: Release later (DEFINITION.md:368) |
| FACE-19 | Presentation-attack detection is tested for certification (ISO/IEC 30107-3 at an accredited lab). | none | none | parked: Release later (DEFINITION.md:369) |
| FACE-20 | When the employer enables selfies for a driver, missing selfies are listed | md-face (landed); md-face/src/records.rs:132 | O:face-checks gaps14 (view not wired) | other: owner face-checks view not wired |
| FACE-21 | The employer's phone and the server compute a no selfie flag and | md-flags-engine (landed); md-flags/src/engine.rs:70 | O:inbox/flag (FlagKind::NoSelfie views/home.rs:75); 14-day report on face-checks (view not wired) | other: 14-day report view face-checks not wired |
| LT-1 | Selfie per punch "uploaded later" (ledger S6-05); the flag_no_selfie and 14-day selfie-gaps | none | none | parked: Release later (DEFINITION.md:372) |
| LT-2 | Selfie storage path, 5 MiB cap, verified on complete, 24 h grace | none | none | parked: Release later (DEFINITION.md:373) |
| LT-3 | Selfie pending/uploaded pointer, oversize purged, retry re-mints URL, 24 h grace over | none | none | parked: Release later (DEFINITION.md:374) |
| WF-01 | Every workflow fact is stored as an append-only event; no event is | md-records-log (landed), md-x-core-workflow (landed), md-x-record-kinds-2 (landed); md-core/src/x_workflow.rs:2; test md-records/tests/it/records_log.rs:242 | none needed | no |
| WF-02 | Each event carries a device-made unique id, and re-applying an event with | md-records-log (landed); md-records/src/log.rs:142; test md-records/tests/it/records_log.rs:295 | none needed | no |
| WF-03 | Each event records device time, monotonic elapsed offset, author, rule/template version, and | md-c-records (landed), md-x-record-kinds (landed); md-attendance/src/x_record_kinds.rs:192; test md-records/tests/it/c_records.rs:24 | none needed | no |
| WF-04 | A correction is a new event with a required reason that references | md-records-log (landed); md-attendance/src/revisions.rs:2; test md-records/tests/it/records_log.rs:315 | O:day 'Correct this day' (pages/day.js:26-31); no correction command in the 29 names (md-owner lib.rs:55-90) | other: owner day-correction command not found |
| WF-05 | Duty rule sets are versioned with valid_from, and an edit never changes | md-attendance-hours (landed); md-attendance/src/hours.rs:208 | O:edit-shift, save_shift built (commands/day.rs:43) | no |
| WF-06 | A rule set supports a 7-day working mask, one or more segments | md-attendance-hours (landed); md-attendance/src/rules.rs:2 | O:edit-shift, save_shift built (commands/day.rs:43) | no |
| WF-07 | Hours of a session are attributed to the duty day on which | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day, month (built) | no |
| WF-08 | A forgotten duty end is never auto-punched; the session is computed to | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day, home (built) | no |
| WF-09 | classify_day returns rest, holiday, leave, absent, half or present plus late and | md-attendance-hours (landed); md-attendance/src/classify.rs:2 | O:month (built) | no |
| WF-10 | Waiting time is counted as working time unless the employer's rule set | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day (built) | no |
| WF-11 | Overtime and rest checks come from a data preset; R1 ships the | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day, payrun flags (day built; payrun not wired) | no |
| WF-12 | Hours computation carries minutes and never rounds; rounding happens once in pay. | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day (built) | no |
| WF-13 | Hours computation raises flags (over_daily, over_weekly, over_cap, short_rest, no_rest_day, late, absent, open_duty) | md-attendance-hours (landed); md-attendance/src/hours.rs:2 | O:day, inbox (built) | no |
| WF-14 | The employer approves hours per pay period; a later correction produces a | md-attendance-hours (landed); md-attendance/src/revisions.rs:3 | O:payrun approve (view payrun and approve_hours not wired, INTEGRATION-PLAN.md:168) | other: owner payrun/approve_hours not wired |
| WF-15 | The driver requests leave and the employer approves; approved leave and rest | md-attendance-hours (landed), md-x-core-workflow (landed); md-attendance/src/leave.rs:2; test md-server/tests/it/x_core_workflow.rs:353 | D:leave (md-x-dui-me landed, DRIVER-UI.md:95); owner approval O:decision (view not wired) | driver-backend; other: owner decision view not wired |
| WF-16 | Employers define checklist templates with ordered steps of type check, choice, number, | md-workflow-checklists (landed); md-workflow/src/templates.rs:2 | O:edit-checklist (view not wired); save_checklist built (commands/day.rs:42) | other: owner edit-checklist view not wired |
| WF-17 | A published template version is immutable, and each instance records the version | md-workflow-checklists (landed); md-workflow/src/instances.rs:2 | none needed | no |
| WF-18 | Starter templates for morning vehicle check, school run, office drop, wait, evening | md-workflow-checklists (landed); md-workflow/src/templates.rs:150 | O:edit-checklist templates (view not wired) | other: owner edit-checklist view not wired |
| WF-19 | A template is bound to a pause point (duty start, before trip, | md-workflow-checklists (landed); md-workflow/src/instances.rs:2 | O:edit-checklist pausePoint (view not wired); D:checklist (DRIVER-UI.md:53) | driver-backend; other: owner edit-checklist view not wired |
| WF-20 | Schedules support DAILY, WEEKLY with weekdays, MONTHLY by day (incl. last day) | md-workflow-checklists (landed); md-workflow/src/schedules.rs:2 | O:edit-checklist schedule (view not wired); save_checklist built | other: owner edit-checklist view not wired |
| WF-21 | Scheduled instances are created a configurable horizon ahead (default 7 days) and | md-workflow-checklists (landed), md-x-core-workflow (landed); md-core/src/x_workflow.rs:2; test md-server/tests/it/x_core_workflow.rs:317 | D:duty task card, checklist (DRIVER-UI.md:76,82) | driver-backend |
| WF-22 | Instance and errand transitions follow a transition table; a forbidden transition is | md-workflow-errands (landed), md-x-core-workflow (landed); md-core/src/x_workflow.rs:2; test md-server/tests/it/x_core_workflow.rs:377 | none needed (rule); D:errand (DRIVER-UI.md:80) | no |
| WF-23 | A driver can always finish an instance; unanswered required steps make it | md-workflow-checklists (landed); md-core/src/x_workflow.rs:420 | D:checklist Finish (DRIVER-UI.md:82) | driver-backend |
| WF-24 | The checklist wizard resumes after process death, moves forward only, and never | md-workflow-checklists (landed); md-workflow/src/wizard.rs:2 | D:checklist (DRIVER-UI.md:82) | driver-backend |
| WF-25 | A photo step is satisfied only when the photo bytes are in | md-workflow-checklists (landed); md-workflow/src/instances.rs:2 | D:checklist photo step (DRIVER-UI.md:82); camera | shell; driver-backend |
| WF-26 | Photo steps can require a minimum count and camera-only capture. | md-workflow-checklists (landed); md-workflow/src/instances.rs:2 | D:checklist photo step; camera-only | shell; driver-backend |
| WF-27 | Distance and accuracy thresholds used on the device and in the record | md-skeleton (landed), md-x-core-workflow (landed); md-integrity/src/geofence.rs:3; test md-server/tests/it/x_core_workflow.rs:424 | none needed | no |
| WF-28 | Errands follow requested, accepted, en_route, at_place, waiting, done / abandoned / cancelled, | md-workflow-errands (landed); md-workflow/src/errands.rs:2 | O:errand (built; request_errand, cancel_errand built commands/day.rs:40-41); D:errand (DRIVER-UI.md:80) | driver-backend |
| WF-29 | No step, errand or flag accepts free text or voice from the | md-workflow-errands (landed); md-ledger/src/rules.rs:470; test md-ledger/tests/it/ledger_book.rs:513 | driver pages carry no free text (DRIVER-UI.md:16) | no |
| WF-30 | A duty day can be closed offline, and the close event lists | md-flags-evidence (landed); md-flags/src/evidence_gap.rs:2 | D:duty end duty (DRIVER-UI.md:57) | driver-backend |
| WF-31 | The evidence-gap report lists every closed day, instance or errand whose required | md-flags-evidence (landed); md-flags/src/evidence_gap.rs:2 | O:day evidenceCount, inbox (built); D:records (DRIVER-UI.md:97) | driver-backend |
| WF-32 | Evidence cited by a flag cannot be deleted by either party. | md-flags-evidence (landed); md-flags/src/citations.rs:2 | none needed | no |
| WF-33 | Each flag reaches the employer with its evidence and a confirm-deduction prompt; | md-flags-engine (landed); md-flags/src/engine.rs:277 | O:flag (built); D:pay-notice (DRIVER-UI.md:87) | driver-backend |
| WF-34 | A per-day "needs attention" digest groups open flags for the employer. | md-flags-evidence (landed); md-flags/src/digest.rs:2 | O:home, inbox (built) | no |
| WF-35 | WF hands P26 approved hours records, day classifications and evidence flags per | md-ledger-pay (landed); md-ledger/src/handover.rs:2; test md-ledger/tests/it/ledger_pay.rs:1 | O:payrun hours (view not wired) | no |
| WF-36 | Additional hours presets (UAE, Saudi) and averaged-cap rules over a reference period. | none | none | parked: Release later (DEFINITION.md:415) |
| WF-37 | Scan step type (barcode/QR) and signature step. | none | none | parked: Release later (DEFINITION.md:416) |
| WF-38 | Employer can waive an instance or step with a reason, excluding it | md-workflow-errands (landed); md-server/src/routes.rs:785 | O:decision waiver (home.js:345; view and decide not wired) | other: owner decision view/decide not wired |
| WF-39 | Items a driver adds are stored as pending_review until the employer approves | md-workflow-errands (landed); md-workflow/src/review.rs:2 | D:trip 'Save this place' (DRIVER-UI.md:50); O:decision (view not wired) | driver-backend; other: owner decision view not wired |
| PAY-001 | Each household has a double-entry pay book whose accounts are typed (asset, | md-ledger-book (landed); md-ledger/src/book.rs:3; test md-ledger/tests/it/ledger_book.rs:162 | none needed | no |
| PAY-002 | Every balance is derived from entries; no writable balance exists. | md-ledger-book (landed); md-ledger/src/book.rs:409; test md-ledger/tests/it/ledger_book.rs:193 | none needed | no |
| PAY-003 | Posted entries are never edited or deleted; a correction is a reversal | md-ledger-book (landed); md-ledger/src/book.rs:286; test md-ledger/tests/it/ledger_book.rs:213 | O:ledger voided rows (built, views/money.rs) | no |
| PAY-004 | Amounts are unsigned 64-bit integers in paisa with a currency code, and | md-ledger-book (landed); md-ledger/src/book.rs:56; test md-ledger/tests/it/ledger_book.rs:238 | none needed | no |
| PAY-005 | Transactions carry client-made 128-bit time-based ids; a replay returns exists and counts | md-ledger-book (landed); md-core/src/x_pay.rs:59; test md-ledger/tests/it/ledger_book.rs:257 | none needed | no |
| PAY-006 | The pay book is replicated on the employer's devices and the driver's | md-sync (landed), md-x-core-pay (landed), md-x-record-kinds-2 (landed); md-core/src/x_pay.rs:3; test md-server/tests/it/x_core_pay.rs:325 | none needed | no |
| PAY-007 | One designated posting device per household enforces no-overdraft, resolve-once and the period | md-ledger-book (landed); md-ledger/src/book.rs:441; test md-ledger/tests/it/ledger_book.rs:281 | none needed | no |
| PAY-008 | A pay run per period produces payslip lines from the ledger, is | md-ledger-pay (landed); test md-ledger/tests/it/ledger_pay.rs:1 | O:payrun (view not wired); run_pay not wired | other: owner payrun/run_pay not wired |
| PAY-009 | Release reserves the net as a pending payable record that is then | md-ledger-pay (landed), md-x-core-pay (landed); md-core/src/x_pay.rs:5; test md-ledger/tests/it/ledger_pay.rs:1 | O:payrun release (view, release_pay not wired); O:payments (built) | other: owner payrun/release_pay not wired |
| PAY-010 | Gross-to-net follows the D9 order, applies a configurable deduction floor to advance | md-ledger-pay (landed); md-ledger/src/pay.rs:2; test md-ledger/tests/it/ledger_pay.rs:1 | O:edit-rule pay (hh-rules; save_rule not wired) | other: owner edit-rule/save_rule not wired |
| PAY-011 | Advances follow D10 (limits and recovery terms) and are booked as a | md-ledger-book (landed); md-ledger/src/advances.rs:2; test md-ledger/tests/it/ledger_book.rs:303 | O:balances (built); D:advance (DRIVER-UI.md:89, md-x-dui-pay landed) | driver-backend |
| PAY-012 | A flag creates a proposed deduction with evidence; only the employer's confirmation | md-ledger-book (landed); md-ledger/src/book.rs:264; test md-ledger/tests/it/ledger_book.rs:328 | O:flag confirm_deduction (built); D:pay-notice (DRIVER-UI.md:87) | driver-backend |
| PAY-013 | Withdrawing a confirmed deduction posts a reversal and notifies the driver. | md-ledger-book (landed); md-ledger/src/rules.rs:142; test md-ledger/tests/it/ledger_book.rs:360 | O:withdraw_deduction built (commands/money.rs:42); D:pay-notice withdrawn (DRIVER-UI.md:87) | driver-backend |
| PAY-014 | The employer funds an expense float; expenses are recorded with evidence and | md-ledger-book (landed); md-ledger/src/rules.rs:215; test md-ledger/tests/it/ledger_book.rs:386 | D:expense (DRIVER-UI.md:90); O:balances float (built); owner approval O:decision (not wired) | driver-backend; other: owner decision view not wired |
| PAY-015 | Rewards are booked as employer Rewards expense and paid in the run | md-ledger-book (landed); md-ledger/src/rules.rs:215; test md-ledger/tests/it/ledger_book.rs:413 | O:rewards (view not wired); D:rewards (DRIVER-UI.md:94) | driver-backend; other: owner rewards view not wired |
| PAY-016 | A wallet book of employer and driver wallets is backed by a | none | none | parked: Release later (DEFINITION.md:439) |
| PAY-017 | Payouts go through a rail-neutral payout interface (the PaymentRail port) that forwards | md-ledger-pay (landed); md-ledger/src/pay_run.rs:3; test md-ledger/tests/it/ledger_pay.rs:1 | none needed | no |
| PAY-018 | The wallet book is reconciled daily: wallets + suspense + in-flight = | none | none | parked: Release later (DEFINITION.md:441) |
| PAY-019 | Each household's pay book is checked for balance, for the age of | md-ledger-book (landed); md-ledger/src/book.rs:400; test md-ledger/tests/it/ledger_book.rs:432 | none needed (watchdog items) | no |
| PAY-020 | Every transaction records actor, device, source event id, reason code, evidence references, | md-ledger-book (landed); md-ledger/src/book.rs:304; test md-ledger/tests/it/ledger_book.rs:450 | none needed | no |
| PAY-021 | Each period close posts a carried-forward balance; pay records stay 90 days | md-ledger-pay (landed), md-x-core-pay (landed); md-core/src/x_pay.rs:5; test md-ledger/tests/it/ledger_pay.rs:1 | O:month fetch_archive; D:records | no |
| PAY-022 | No wallet goes below zero counting pending items, and a payout never | none | none | parked: Release later (DEFINITION.md:445) |
| PAY-023 | Statutory deductions (tax, social security) are a pluggable rule set. | none | none | parked: Release later (DEFINITION.md:446) |
| PAY-024 | Ledgers support more than one currency. | none | none | parked: Release later (DEFINITION.md:447) |
| PAY-025 | The pay records' server copy lives on the household archive with no | md-archive (landed), md-x-core-pay (landed); md-core/src/x_pay.rs:5; test md-archive/tests/it/archive.rs:1 | none needed | no |
| PAY-026 | Posted pay-book transactions are hash-chained per household in EMS's pinned form, with | md-records-log (landed), md-x-core-pay (landed), md-x-record-kinds-2 (landed); md-core/src/x_pay.rs:3; test md-records/tests/it/records_log.rs:360 | none needed | no |
| PAY-027 | A chain verify recomputes the chain and reconciles it with the pay | md-records-log (landed); md-records/src/log.rs:28; test md-records/tests/it/records_log.rs:401 | none needed | no |
| PAY-028 | Verification compares the current chain with an earlier kept head hash, weekly | md-records-log (landed); md-records/src/log.rs:30; test md-records/tests/it/records_log.rs:488 | none needed | no |
| PAY-029 | The chain head is anchored outside the posting device through a channel | md-records-log (landed); md-records/src/log.rs:6; test md-records/tests/it/records_log.rs:516 | none needed (relay to non-posting phone) | no |
| PAY-030 | Daily-wage (dehari) drivers earn through either EMS's per-day accrual or the pay | none | none | parked: Release later (DEFINITION.md:453) |
| PAY-031 | A pay run snapshots the rates it used onto its lines; a | md-ledger-pay (landed); md-ledger/src/pay.rs:57; test md-ledger/tests/it/ledger_pay.rs:1 | O:payrun lines (view not wired) | no |
| PAY-032 | Every money movement made outside the app, in either direction, is one | md-ledger-book (landed); md-ledger/src/advances.rs:205; test md-ledger/tests/it/ledger_book.rs:473 | O:record-payment (built, commands/money.rs:41); receipt from camera, gallery or share sheet | shell |
| PAY-033 | A record saying the recorder paid the other party is pending until | md-ledger-book (landed); md-ledger/src/advances.rs:212; test md-ledger/tests/it/ledger_book.rs:512 | O:payments (built), payment (view not wired); D:payment (DRIVER-UI.md:88) | driver-backend; other: owner payment detail view not wired |
| PAY-034 | A "Not received" answer reaches the employer as an urgent watchdog item | md-notify-watchdog (landed); md-notify/src/watchdog.rs:173 | O:inbox (built); daily reminder to driver needs notifications | shell |
| PAY-035 | Each driver has an advances-and-loans book, advances and loans each with their | md-ledger-book (landed); md-ledger/src/advances.rs:2; test md-ledger/tests/it/ledger_book.rs:566 | O:balances (built), loan (view not wired); D:pay-book (DRIVER-UI.md:91) | driver-backend; other: owner loan view not wired |
| PAY-036 | A loan has a repayment plan the employer configures at grant: an | md-ledger-book (landed); md-ledger/src/advances.rs:197; test md-ledger/tests/it/ledger_book.rs:604 | O:loan (view not wired); grant via record_payment built | other: owner loan view not wired |
| PAY-037 | The employer may change a loan's plan (instalment amount or count, start, | md-ledger-book (landed); md-ledger/src/loans.rs:2; test md-ledger/tests/it/ledger_book.rs:624 | O:loan (view not wired); change_loan_plan not wired | other: owner loan view/change_loan_plan not wired |
| PAY-038 | Each pay run computes the amount due with one pure function in | md-ledger-pay (landed), md-x-core-pay (landed), md-x-record-kinds-2 (landed); md-core/src/x_pay.rs:6; test md-ledger/tests/it/ledger_pay.rs:1 | O:payrun, money paySoFar (money built, payrun not wired); D:pay figures (DRIVER-UI.md:86) | driver-backend; other: owner payrun not wired |
| PAY-039 | When the employer ends a driver's employment, the final settlement uses the | md-ledger-pay (landed); md-ledger/src/final_pay.rs:2; test md-ledger/tests/it/ledger_pay.rs:1 | O:end-employment (view/end_employment not wired) | other: owner end-employment not wired |
| PAY-040 | A payment gateway: a push payout (Raast or IBFT through a bank | none | none | parked: Release later (DEFINITION.md:463) |
| PAY-041 | A payment record's allocation lines name exactly which open items it settles | md-ledger-book (landed); md-ledger/src/rules.rs:237; test md-ledger/tests/it/ledger_book.rs:655 | O:record-payment has no allocation field (commands/money.rs:83 args; money.js) | other: allocation lines not on owner page |
| PAY-042 | Every pay run, grant, instalment and approved reimbursement opens an expected item | md-ledger-book (landed); md-ledger/src/rules.rs:512; test md-ledger/tests/it/ledger_book.rs:681 | O:inbox daily items (built) | no |
| PAY-043 | Pay instructions: the driver's payout details (IBAN, Raast ID, wallet number) are | md-ledger-book (landed); md-ledger/src/rules.rs:683; test md-ledger/tests/it/ledger_book.rs:714 | D:details payout_set (DRIVER-UI.md:97); O:record-payment payTo (built); step-up auth | driver-backend |
| PAY-044 | One-tap period statement: the employer sends the driver the period's statement (payslip | md-ledger-pay (landed), md-x-core-pay (landed), md-x-record-kinds-2 (landed); md-core/src/x_pay.rs:6; test md-ledger/tests/it/ledger_pay.rs:1 | O:money statement (built) but no send_statement in the 29 commands; D:statement (DRIVER-UI.md:88) | driver-backend; other: owner send_statement command not found |
| PAY-045 | Receipt reading: amount and date pre-filled from the receipt by on-device OCR | none | none | parked: Release later (DEFINITION.md:468) |
| PAY-046 | Confirming a payment by QR code between two offline phones. | none | none | parked: Release later (DEFINITION.md:469) |

## Gaps

- FUEL-001: shell; driver-backend
- FUEL-002: driver-backend
- FUEL-003: shell; driver-backend
- FUEL-004: other: owner vehicle views/commands not wired
- FUEL-005: shell
- FUEL-014: driver-backend
- FUEL-015: shell; other: owner spot-check view/command not wired
- FUEL-019: other: road pack delivery to phone not wired
- FUEL-025: shell
- FUEL-026: other: owner vehicle views/commands not wired
- FUEL-027: other: owner vehicle view not wired
- FUEL-029: driver-backend
- FUEL-038: other: owner save_place/edit-place not wired
- FACE-01: other: owner face settings not wired
- FACE-02: driver-backend
- FACE-03: shell; driver-backend
- FACE-04: other: md-face-litert not landed, D5 off
- FACE-05: other: md-face-litert not landed, D5 off
- FACE-06: shell; driver-backend
- FACE-07: shell
- FACE-08: driver-backend
- FACE-09: other: owner face-checks view not wired
- FACE-14: other: md-x-size row planned, wave E
- FACE-15: other: calibration crew run, no row
- FACE-16: driver-backend
- FACE-20: other: owner face-checks view not wired
- FACE-21: other: 14-day report view face-checks not wired
- WF-04: other: owner day-correction command not found
- WF-14: other: owner payrun/approve_hours not wired
- WF-15: driver-backend; other: owner decision view not wired
- WF-16: other: owner edit-checklist view not wired
- WF-18: other: owner edit-checklist view not wired
- WF-19: driver-backend; other: owner edit-checklist view not wired
- WF-20: other: owner edit-checklist view not wired
- WF-21: driver-backend
- WF-23: driver-backend
- WF-24: driver-backend
- WF-25: shell; driver-backend
- WF-26: shell; driver-backend
- WF-28: driver-backend
- WF-30: driver-backend
- WF-31: driver-backend
- WF-33: driver-backend
- WF-38: other: owner decision view/decide not wired
- WF-39: driver-backend; other: owner decision view not wired
- PAY-008: other: owner payrun/run_pay not wired
- PAY-009: other: owner payrun/release_pay not wired
- PAY-010: other: owner edit-rule/save_rule not wired
- PAY-011: driver-backend
- PAY-012: driver-backend
- PAY-013: driver-backend
- PAY-014: driver-backend; other: owner decision view not wired
- PAY-015: driver-backend; other: owner rewards view not wired
- PAY-032: shell
- PAY-033: driver-backend; other: owner payment detail view not wired
- PAY-034: shell
- PAY-035: driver-backend; other: owner loan view not wired
- PAY-036: other: owner loan view not wired
- PAY-037: other: owner loan view/change_loan_plan not wired
- PAY-038: driver-backend; other: owner payrun not wired
- PAY-039: other: owner end-employment not wired
- PAY-041: other: allocation lines not on owner page
- PAY-043: driver-backend
- PAY-044: driver-backend; other: owner send_statement command not found

## Counts

{"shell":12,"driver-backend":32,"other":36,"no":56,"parked":27}

Not found: none; every id has an app and gap cell. Ids with no grep hit in crates or rows are the 27 parked later/out ids only; FACE-04 and FUEL-034 have a row hit (md-face, md-sync) but no source-file hit.

DONE 22:02:34
