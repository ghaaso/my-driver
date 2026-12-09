# P45c-map-def1: requirement map, slice DEFINITION.md lines 29-303 (section 1 rulings; section 2; section 3 subsections 1 LOCATION-PRESENCE and 2 INTEGRITY), 2026-12-09

Method: ids taken from the DEFINITION.md tables; backend cells from `.harness\build-plan\*.json` (id grep), `.harness\landings.jsonl` (all units named below have landed unless marked), `crates\*\src` and `tests` (id grep); owner app from `prototype\owner-ui\js\pages\*.js` and `crates\md-owner\src` (VIEW_IDS and COMMAND_NAMES are declared at `lib.rs:20-85`; only these arms are implemented: views day, month, trip, checklist-run, errand (`views\day.rs:32-36`); home, setup, inbox, flag, evidence (`views\home.rs:25-29`); money, ledger, balances, payments, record-payment (`views\money.rs:37-41`); commands confirm_deduction, dismiss_flag (`commands\home.rs:38-39`), request_errand, cancel_errand, save_checklist, save_shift (`commands\day.rs:42-43`), record_payment, withdraw_deduction (money); everything else the pages ask for answers `not_built`, `lib.rs:115`); driver app from `docs\design\DRIVER-UI.md` (pages, section 3 and 4) and rows `md-x-dui-*` (all five unlanded; no `prototype\driver-ui\` exists).

Cross-cutting findings used in the table (cited once here):
- **S1 (shell):** the Kotlin implementations of the phone ports are in no row. The ports exist as Rust traits (`LocationSourceFfi`, `ActivitySourceFfi`, `GeofenceSourceFfi`, `WifiSourceFfi`, `MotionSensorSourceFfi`, `NotifierFfi`, `CameraFramesFfi`, `MediaCaptureFfi`, `ClockFfi`, `TelephonyFfi`; grep `pub trait` in `crates\md-core\src`, `crates\md-ffi\src`). Row `md-x-int-android-shell` (`.harness\build-plan\md-x-int-android-shell.json:15`) owns role choice, WebView, MDNative, Keystore key, HttpURLConnection transport, passkey, QR entry, WorkManager sync, signing, share sheet; its text has no foreground service, location, activity, geofence, Wi-Fi, notification, camera, permission or attestation (grep "attest" = 0). `DRIVER-UI.md:110` lists them as shell needs; `.harness\units\orch-remaining-work.md` section 1b lists them "not yet planned".
- **S2 (driver backend):** `DriverApp` answers `not_built` (`crates\md-ffi\src\x_app.rs:430`; `DRIVER-UI.md:109`); no row adds driver views or commands.
- **S3 (owner views):** the owner pages exist on stand-in data, but md-owner has no view or command for: decision, find, live, driving, face-checks, payrun, payment, loan, rewards, household, hh-driver, hh-places, hh-car, vehicle, hh-rules, delegates, export, end-employment, spot-check; commands sign_up/invite_driver are named only in effect lists, accept_profile, decide, start_find, approve_hours, run_pay, release_pay, post_without_ack, void_payment, change_loan_plan, save_place, save_vehicle, save_rule, add_service, set_delegate_access, revoke_delegate, invite_delegate, export_records, end_employment, save_spot_check have no handler. No build row names save_place, hh-places, live, payrun, rewards views or run_pay (grep of `.harness\build-plan` = no hit). Called "owner-view" below.
- Landed units are not repeated as "landed" in each cell; a row listed with a crate path is landed (all md-* and md-x-* rows except md-face-litert, md-suite, md-x-size, md-x-dui-*, md-x-int-android-shell, md-x-int-android-checks).

Table (ids in my slice; section 1 rows first, then MOV, then INT):

| id | text (short) | backend: landed unit / row / crate:file | app: owner page / driver page / row | gap? |
|---|---|---|---|---|
| A1 | Pakistan; English primary, Urdu available | `docs\product\DEFINITION.md:39` ; owner pages carry en/ur text (`household.js:340`, `home.js:73`) | owner: all pages en+ur; driver: switch on `join` and `me` (`DRIVER-UI.md:25`), row md-x-dui-shell/join | no |
| A2 | Driver Android; owner Android and iPhone | `docs\plan\INTEGRATION-PLAN.md:245-267` items 7, 19 | one Android app both roles, row md-x-int-android-shell (unlanded); iPhone parked "by the user, 2026-12-08" (INTEGRATION-PLAN item 19; `DRIVER-UI.md:5`) | parked |
| A3 | Driver's own phone only | no device code anywhere; `DRIVER-UI.md:13` phone key is identity | driver install of the one app | no |
| A4 | No in-car device; room for hardware later | INT-18 later (`DEFINITION.md:287`) | none | parked |
| A5 | App records pay; rewards employer-funded | md-ledger-book, md-ledger-pay, md-rewards (crates\md-ledger\src\pay.rs) | owner money/payments/record-payment/ledger/balances views built (`views\money.rs:37-41`); owner payrun, payment, loan, rewards views not built; driver `pay`, `payment`, `rewards` pages (`DRIVER-UI.md:58-59`) | other: owner payrun/payment/loan/rewards views not built (S3) |
| A6 | Own-past progress; opt-in league later | md-rewards (crates\md-rewards\src\progress.rs); league later UR-6 | driver `progress`, `rewards` pages; owner `rewards` page | driver-backend |
| A7 | Data on phones, no third-party cloud APIs, no Play Integrity | md-skeleton xtask check (crates\xtask\src\source.rs); INT-03 | none | no |
| A8 | No driver explanation; employer confirms deduction; driver gets evidence | md-flags-engine, md-flags-evidence (crates\md-flags\src\packages.rs) | owner `flag`, `evidence`, `decision` pages (decision view not built, S3); driver `pay-notice` (`DRIVER-UI.md:87`, no reply field) | driver-backend |
| A9 | Selfies and face recognition in scope | md-face (crates\md-face\src\flow.rs); md-face-litert row (unlanded, needs D5) | owner `face-checks`, `setup-face` pages (face-checks view not built); driver `face-enrol`, `face-check` pages | shell |
| A10 | Retention: trails 90 d; records 2 y; server archive | md-archive, md-x-server-archive (crates\md-archive\tests\it\archive.rs) | none | no |
| A11 | Core in Rust, architects choose tech | md-ffi, md-x-android-lib | one app: Kotlin shell + WebView (INTEGRATION-PLAN:271-282) | no |
| A12 | Google Play listing as monitoring app; direct download fallback | md-x-int-public (APK page `/app/`, crates\md-server\src\public.rs); PRV-021 md-consent (crates\md-consent\src\notices.rs) | Play listing needs the user's developer account (INTEGRATION-PLAN D6, section 14); release APK link is the planned path | other: Play listing needs user account |
| UR-1 | Phone location services yes; Google Maps cloud APIs no | MOV-046 md-skeleton | none | no |
| UR-2 / UR-14 | R1 records payouts only; no payments partner | md-ledger-book (crates\md-ledger\src\advances.rs) | owner `record-payment` page + view built (`views\money.rs:41`) | no |
| UR-3 | Employer sets deduction floor (zero allowed) | md-ledger-pay (crates\md-ledger\src\pay.rs, PAY-010) | owner page `edit-rule` (`views\home.rs:312`); command save_rule not built (S3) | other: owner save_rule not built |
| UR-4 | Face-check photos deleted 30 d after flag closes | md-face (crates\md-face\src\retention.rs, FACE-12) | none | no |
| UR-5 | Failed face check goes to employer as a flag | md-face (crates\md-face\src\attempts.rs, FACE-08) | owner `face-checks` page (view not built); owner `flag` built | other: owner face-checks view not built |
| UR-6 | League not in R1; room kept | md-rewards seam (RWD-01/02) | "Next release" (`DRIVER-UI.md:61`) | parked (UR-6) |
| UR-7 | No pause of location on duty | no pause path in md-core driver | no pause control in any driver page (`DRIVER-UI.md:16`) | no |
| UR-8 | Long-term storage on own server, readable | md-archive, md-x-int-storage, md-x-int-storage-fix (crates\md-storage) | owner `export` page (view not built) | no |
| UR-9 | Full transparency, everyone consents (except UR-4) | md-consent, md-x-core-consent (crates\md-consent\src\notices.rs) | driver `consent`, `contract` pages | driver-backend |
| UR-10 | Every flag to employer; pay cut only on employer confirm | md-flags-engine (crates\md-flags\src\engine.rs); md-owner `confirm_deduction` (`commands\home.rs:38`) | owner `flag`, `decision` pages; `decision` view and `decide` command not built | other: owner decision view/decide not built |
| UR-15 | Server fetches Google revoked-keys list daily | md-integrity (INT-03); md-x-server-feeds | none | no |
| UR-18 | Payment by receipt; both sides see record; driver confirms | md-ledger-book (PAY-032/033), md-x-core-pay | owner `record-payment` built; owner `payment` view not built; driver `payment` page (`DRIVER-UI.md:88`); receipt photo/PDF picker | shell |
| UR-19 | Advances/loans ledger; final pay netted | md-ledger-book (crates\md-ledger\src\advances.rs, PAY-035) | owner `loan` page, `change_loan_plan` not built (S3); driver `advance`, `pay-book` pages | other: owner loan view/change_loan_plan not built |
| UR-20 | Onboarding: photos, NIC, licence, selfie | md-identity-roles (PROF-001), md-x-int-storage (media upload) | owner `decision` page (profile accept; `views\home.rs:307`, view not built); driver `profile` page with in-app camera act | shell |
| UR-21 | Owner first | process/principle PR-13; no row | all owner pages | no |
| UR-22 | Driving performance metrics for owner | md-sensing-detect, md-sensing-score (crates\md-sensing\src\speeding.rs, score.rs) | owner `driving` page (view not built); driver `driving` page; sensor feed = S1 (MotionSensorSource) | other: owner driving view not built; S1 |
| UR-23 | Owner watchdog notifications, ranked | md-notify-watchdog (crates\md-notify\src\tiers.rs, watchdog.rs) | owner `home`, `inbox` built (`views\home.rs:25-27`); local notification display = S1 | shell |
| UR-24 | Traffic alerts for owner and driver | md-traffic (crates\md-traffic\src\aggregation.rs); md-x-server-feeds | owner `home`/`inbox`; driver `duty` notices row (`DRIVER-UI.md:77`) | driver-backend |
| UR-25 | Find my driver (owner guided to driver) | md-relay (crates\md-relay), md-x-server-relay (crates\md-server\src\routes.rs:1305), md-x-core-location | owner `find` page (`home.js:403`); view `find` and command `start_find` not built; driver notice "Your owner is finding you" on `duty` | other: owner find view/start_find not built; S1 |
| UR-26 | One-tap call and WhatsApp to driver | md-core-employer (crates\md-core\src\employer.rs, `Telephony` port) | driver acts `call_owner`, `whatsapp_owner` (`DRIVER-UI.md:105`); owner side page not located | shell |
| UR-27 | Driver professional network later | none | none | parked (UR-27) |
| UR-28 | Owner passkey; driver invite code/QR; no SMS | md-identity-enrol (crates\md-identity\src\invite.rs, passkey.rs), md-x-server-signin | owner `setup-signup`, `setup-invite` (setup.js:131-136 draws its own code, `DRIVER-UI.md:112`); driver `join`; shell row md-x-int-android-shell (passkey, QR); typed-code lookup across households not in a row (`DRIVER-UI.md:111`) | other: typed invite code lookup not in a row |
| OA-1 | One Android app; user picks driver or owner | md-identity-roles (crates\md-identity\src\roles.rs) | row md-x-int-android-shell (role choice) | no |
| OA-2 | Owner sees last sync of driver phone | md-notify-watchdog (WATCH-008, crates\md-notify\src\watchdog.rs) | owner `home` (view built) | no |
| OA-3 | QR payment confirmation later | none | none | parked (OA-3) |
| OA-4 | Navigation handed to phone maps app | MOV-049 crates\md-core\src\driver.rs:189 | driver `trip` Directions (`DRIVER-UI.md:50`), act open_maps | shell |
| OA-5 | Parked location auto-saved with optional photo | md-x-core-location (crates\md-core\src\x_location.rs, FIND-006) | driver `trip` "Add a parking photo"; owner `find` | driver-backend |
| OA-6 | Fleet slow-speed reports feed traffic alerts | md-traffic (crates\md-traffic\src\aggregation.rs, TRAF-005) | none | no |
| OA-7 | Money movement R1 rows MNY-01..09; pay instructions; period statement | md-x-core-pay (PAY-044, crates\md-core\src\x_pay.rs); MNY-xx id found nowhere in rows or crates | owner `payments`, `payment` pages; driver `statement`, `pay` | other: MNY-01..09 ids not in any row |
| OA-8 | Offline map matching, polygon places, offline place index | md-maps-match, md-maps-pack, md-mapbuild | see MOV-012, 018, 038, 048 | other: see MOV-018, 038, 048 |
| OA-9 | Server archive R1; photos upload to our storage; 90 d on phone | md-archive, md-x-int-storage, md-x-server-media | none | no |
| OA-10 | Selfies, face photos, documents on our server, employer sees them | md-x-server-media, md-x-int-storage; md-face (retention) | owner `decision`, `face-checks` (views not built); driver camera act | shell |
| OA-11 | GPS 1 s moving; weekly driving score 0-100 for owner | md-location sampler.rs; md-sensing-score (crates\md-sensing\src\score.rs) | owner `driving` (view not built) | other: owner driving view not built |
| OA-12 | One key per device; evidence not verdicts; no Play Integrity | md-integrity, md-identity-enrol; md-x-integrity-chain | see INT rows; Keystore in row md-x-int-android-shell | no |
| D-02 | Deduction floor must be set before first deduction posts | md-ledger-pay (PAY-010) | owner `edit-rule`; save_rule not built | other: owner save_rule not built |
| D-03 | Chain heads to other party and relay | md-c-records (INT-07), md-x-integrity-chain | none | no |
| D-18 | Place radius default 150 m, under 100 refused | MOV-047 crates\md-attendance\src\places.rs | owner `edit-place` stepper 20-500 m, default 100 (`household.js:659,684`) | other: page min 20 m, default 100 m |
| D-28 | Expired licence told 30 days before and on the day | md-identity-roles (PROF-003 not in my slice; not traced) | driver `details` (licence expiry, `DRIVER-UI.md:97`) | driver-backend |
| D-29 / D-42 | Payment and statement handshake: two taps, no free text | md-x-core-pay (PAY-044), md-ledger-pay | driver `payment`, `statement` pages (`DRIVER-UI.md:88`) | driver-backend |
| D-30 | Driving defaults: 10 km/h over for 10 s; 100 km/h; battery target | md-sensing-detect (crates\md-sensing\src\speeding.rs) | owner `edit-rule` (save_rule not built) | other: owner save_rule not built |
| D-32 | Watchdog: 3 tiers, 30-min grouping | md-notify (crates\md-notify\src\tiers.rs) | owner `home`, `inbox` built | no |
| D-33 / D-46 | Find session max 15 min; driver notification for whole length | md-x-core-location (crates\md-core\src\x_location.rs), md-relay | owner `find` (view not built); driver persistent notification = S1 | shell |
| D-47 | Polygon three-state verdict | see MOV-018 | see MOV-018 | ui |
| D-48 | Invite code single use, 10 min, >= 8 chars, 5 tries | md-identity-enrol (crates\md-identity\src\invite.rs); `crates\md-wire\src\dto.rs:64-69` | owner `setup-invite` draws 6 digits itself (`setup.js:131-136`); driver `join` | other: owner page shows own code; typed lookup |
| D-49 | Driver emergency one-tap urgent item (WATCH-009) | md-x-core-location (crates\md-ffi\src\x_location.rs, WATCH-009) | driver `emergency` page (`DRIVER-UI.md:55`); owner `home` | driver-backend |
| D-50 | No "car moving outside duty" alert (not added) | none | none | parked (D-50) |
| P-INT-1 | Soft flag alone never prompts deduction | rejected, UR-10 (`DEFINITION.md:182`) | none | parked (P-INT-1 rejected) |
| P-a / P-b / P-c | Dwell rule, BLE beacon, family share | none | none | parked (`DEFINITION.md:179-181`: later) |
| X3-2 | Driver "seen" receipt on deduction notices | md-ledger-book (crates\md-ledger\src\pay.rs, PAY-012) | driver `pay-notice` ("seen" recorded, `DRIVER-UI.md:85`), command notice_seen | driver-backend |
| MOV-001 | Duty starts/stops only by driver tap; record fix, BSSID | md-attendance-duty (crates\md-attendance\src\duty.rs); md-core driver.rs; md-x-core-location | driver `duty` Start duty (`DRIVER-UI.md:49`); commands duty_start/duty_end (`DRIVER-UI.md:104`); fix and BSSID from S1 | driver-backend |
| MOV-002 | No location off duty except find session | md-attendance-duty (crates\md-attendance\src\duty.rs) | service stop at duty end = S1 | no |
| MOV-003 | Open duty past shift cap not auto-closed; flag | md-attendance-duty (duty.rs); md-flags-engine (ShiftCapPassed `views\home.rs:74`) | owner `flag`; driver `duty` "open too long" state (`DRIVER-UI.md:75`) | no |
| MOV-004 | Persistent on-duty notification | md-core-driver (crates\md-core\src\driver.rs:56; tests core_driver.rs) | driver `duty` expects notification (`DRIVER-UI.md:49`); Kotlin notification in no row (S1) | shell |
| MOV-005 | Location foreground service started at tap | md-core-driver (crates\md-core\src\driver.rs:67) | driver `duty`; service in no row (S1; `DRIVER-UI.md:110`) | shell |
| MOV-006 | Moving: HIGH priority 1 s; trail ~5 s | md-location (crates\md-location\src\sampler.rs); md-x-core-location | FusedLocation source in no row (S1) | shell |
| MOV-007 | Stopped/waiting: BALANCED every 5 min | md-location (sampler.rs; tests\it\location.rs) | S1 | shell |
| MOV-008 | Activity Recognition transitions, stop timer, 200 m exit | md-location (sampler.rs) | ActivitySourceFfi Kotlin in no row (S1) | shell |
| MOV-009 | Stop recorded after 5 min within ~100 m | md-attendance-duty (crates\md-attendance\src\stops.rs) | owner `day`, `trip` built (`views\day.rs:32-34`) | no |
| MOV-010 | Trip record: start, stop, waypoints, purpose, passengers, waiting | md-attendance-duty (crates\md-attendance\src\trips.rs) | owner `trip` built; driver `trip` page | driver-backend |
| MOV-011 | Stop away from home on duty = waiting state | md-attendance-duty (stops.rs) | owner `day` built | no |
| MOV-012 | Trip distance: matched edges plus haversine fallback | md-maps-match (crates\md-maps\src\matcher.rs, geometry.rs; tests\it\maps_match.rs) | owner `trip` built | no |
| MOV-013 | Sampling gap over 2x cadence marks trip partial, flags gap | md-maps-match (matcher.rs) | owner `trip` built | no |
| MOV-014 | One trip-state authority, no double start | md-attendance-duty (crates\md-attendance\src\trips.rs) | driver `trip` page, command trip_answer | driver-backend |
| MOV-015 | Arrival time = first confirmed inside verdict | md-attendance-duty (trips.rs) | owner `trip` built | no |
| MOV-016 | Leaving a place on duty prompts trip start by local notification | md-attendance-duty (crates\md-attendance\src\presence.rs) | driver banner "Leaving Home / Start a trip?" (`DRIVER-UI.md:50`); Kotlin notification in no row (S1) | shell |
| MOV-017 | Employer defines many named circular places | md-attendance-duty (crates\md-attendance\src\places.rs); md-core-employer (crates\md-core\src\employer.rs:65) | owner `hh-places`, `edit-place` pages (`household.js:657`); view hh-places and command save_place not built (S3) | other: owner hh-places/save_place not built |
| MOV-018 | Places can be polygons with holes | md-attendance-duty, md-x-core-workflow (crates\md-attendance\src\places.rs) | owner `edit-place` is a circle with one pin (`household.js:663-690`, 0 "polygon" hits in owner pages) | ui |
| MOV-019 | Register OS geofences only on duty; re-register on events | md-attendance-duty (crates\md-attendance\src\geofence.rs) | GeofencingClient Kotlin in no row (S1) | shell |
| MOV-020 | OS geofence event confirmed by fresh HIGH fix; three-state verdict | md-integrity (crates\md-integrity\src\geofence.rs; tests\it\integrity.rs); md-attendance presence.rs | none | no |
| MOV-021 | BSSID match promotes unknown to inside on crossings | md-integrity (crates\md-integrity\src\wifi.rs) | BSSID read = WifiSourceFfi (S1) | no |
| MOV-022 | Departure threshold, 3 min debounce, 20 s re-check | md-attendance-duty (presence.rs) | none | no |
| MOV-023 | Presence event time = confirming fix time | md-attendance-duty (presence.rs) | none | no |
| MOV-024 | Place radius defaults to 150 m | md-attendance-duty (places.rs) | owner `edit-place` default radiusM 100 (`household.js:659`) | other: owner page default 100 m, rule 150 m |
| MOV-025 | Arrival check warns, never blocks | md-attendance-duty (crates\md-attendance\src\geofence.rs) | driver `trip` warns on far arrival (`DRIVER-UI.md:79`) | driver-backend |
| MOV-026 | Employer places and edits places on a map | md-core-employer (crates\md-core\src\employer.rs:65-99; tests\it\core_employer.rs) | owner `edit-place` (svg map, tap to move pin, `household.js:657-690`); view/command not built (S3) | other: owner hh-places/save_place not built |
| MOV-027 | Shift: start, end, weekday mask, grace; overnight/split | md-attendance-hours (crates\md-attendance\src\rules.rs); md-owner `save_shift` (`commands\day.rs:43`) | owner `edit-shift` page (`household.js:702`) | no |
| MOV-028 | Shift day classified present/late/no-show | md-attendance-hours (crates\md-attendance\src\classify.rs) | owner `day`, `month` built (`views\day.rs:32-33`) | no |
| MOV-029 | Nothing tracked on rest day unless duty started | md-attendance-hours (rules.rs) | driver `duty` "rest day" state (`DRIVER-UI.md:75`) | no |
| MOV-030 | Corrections are new events with reason | md-attendance-hours (crates\md-attendance\src\revisions.rs) | owner `day` built | no |
| MOV-031 | duty_intervals and sampler_state ported from EMS | md-attendance-duty (duty.rs) | none | no |
| MOV-032 | Time outside home reconciled against trips | md-attendance-duty (trips.rs) | none | no |
| MOV-033 | Gaps, stale sampler, permission changes, mock fixes raised as flags | md-flags-engine (crates\md-flags\src\engine.rs); md-owner `views\home.rs` (kinds at :46-76); md-server routes.rs | owner `flag`, `inbox` built | no |
| MOV-034 | Duty badge neutral when offline or loading | md-core-driver (crates\md-core\src\driver.rs:91) | driver `duty` neutral state (`DRIVER-UI.md:75`) | driver-backend |
| MOV-035 | Owner sees live position via relay only on duty or find | md-relay (crates\md-relay\src\duty.rs; tests\it\relay.rs); md-x-server-relay | owner `live` page (`day.js` registerPage live); view `live` not built (S3) | other: owner live view not built |
| MOV-036 | Trail 90 d on phone, then archive after hash ack | md-archive (crates\md-archive\tests\it\archive.rs); md-x-server-relay; md-location compress.rs | none | no |
| MOV-037 | captured_at and received_at; ordered by elapsed time | md-location (crates\md-location\src\clean.rs) | none | no |
| MOV-038 | Map tiles from self-hosted or bundled offline source | md-maps-pack (crates\md-maps\tests\it\maps_pack.rs); md-mapbuild tiles.rs | no page renders map tiles (grep "tile" in owner-ui js = 0; owner `edit-place` svg only; driver `trip` "map", `DRIVER-UI.md:50`, no tile row) | other: no tile renderer in any page row |
| MOV-039 | Onboarding asks notifications, location, battery; never blocks | md-core-driver (crates\md-core\src\driver.rs:109) | driver `allow` x3 pages (`DRIVER-UI.md:43`); act ask_permission; dialogs in shell (S1) | shell |
| MOV-040 | Battery exemption re-offered while on duty with vendor guidance | md-core-driver (crates\md-core\src\driver.rs:173) | driver `duty` phone row (`DRIVER-UI.md:78`); act open_vendor_battery | shell |
| MOV-041 | Local notification at shift start | md-notify-outbox (crates\md-notify\src\message.rs) | Kotlin notification in no row (S1) | shell |
| MOV-042 | Employer: today, monthly grid, day detail, trip detail with provenance | md-core-employer (employer.rs, provenance field :130,138); md-owner views day/month/trip (`views\day.rs:32-34`) | owner `day`, `month`, `trip`; "provenance" 0 hits in `views\day.rs` and `day.js` | other: provenance caption not in owner view |
| MOV-043 | Presence events stored arrive/depart with confirmed | md-attendance-duty (presence.rs) | none | no |
| MOV-044 | Real dwell rule | none | none | parked (`DEFINITION.md:258`: later, P-a) |
| MOV-045 | Late-synced data marks pay windows | md-ledger-pay (crates\md-ledger\tests\it\ledger_pay.rs) | owner `payrun` page (view not built) | other: owner payrun view not built |
| MOV-046 | No Google Maps cloud API called | md-skeleton (crates\xtask\src\source.rs; tests\it\skeleton.rs) | WebView assets only (INTEGRATION-PLAN:274) | no |
| MOV-047 | Place radius default 150 m; under 100 m refused | md-attendance-duty (places.rs); md-core employer.rs:75 | owner `edit-place` stepper min 20 m (`household.js:684`) | other: owner page min 20 m, rule 100 m |
| MOV-048 | Offline place index: reverse lookup and name search | md-maps-pack (crates\md-maps\src\place_index.rs; tests\it\maps_pack.rs) | no page or md-core code uses it (grep `place_index` only in md-maps, md-mapbuild) | ui |
| MOV-049 | Navigate via phone maps app (geo: intent) | md-core-driver (crates\md-core\src\driver.rs:189) | driver `trip` Directions, act open_maps (`DRIVER-UI.md:105`); row md-x-dui-duty | shell |
| MOV-050 | In-app turn-by-turn | none | none | parked (`DEFINITION.md:264`: later) |
| INT-01 | Enrolment: attested P-256 key, single-use challenge, StrongBox/TEE | md-identity-enrol (crates\md-identity\src\device.rs; tests\it\identity_enrol.rs) | driver `join` enrols (`DRIVER-UI.md:13`); shell row has Keystore P-256 but no attestation challenge ("attest" 0 hits in `md-x-int-android-shell.json`) | shell |
| INT-02 | Attestation verifier in Rust core, on relay and employer app | md-integrity (crates\md-integrity\src\attestation.rs) | none | no |
| INT-03 | Roots pinned; relay fetches revoked-keys list daily | md-integrity (attestation.rs); md-x-server-feeds | none | no |
| INT-04 | Integrity level stored; shown to employer | md-integrity (crates\md-integrity\src\assurance.rs); md-flags engine.rs | owner `flag`/`evidence` show level (`home.js:530,591`) | no |
| INT-05 | Per-shift attested key | none | none | parked (`DEFINITION.md:274`: out, OA-12) |
| INT-06 | Every record signed and chained; Merkle head per shift/day | md-c-records (crates\md-records\tests\it\c_records.rs); md-x-integrity-chain | none | no |
| INT-07 | Heads pushed to employer and relay; consistency proof | md-c-records; md-x-server-witness | none | no |
| INT-08 | Record carries elapsedRealtime, boot id, wall, GNSS time, anchor | md-c-records (crates\md-records\src\envelope.rs) | values come from phone clock/GNSS = ClockFfi/LocationSourceFfi Kotlin, in no row (S1) | shell |
| INT-09 | Relay signs time anchors over head hash | md-server-api, md-x-server-idem (crates\md-server\src\signing.rs, routes.rs; tests\it\server_api.rs) | none | no |
| INT-10 | Reboot/clock gaps recorded; unanchored time device-claimed | md-integrity (crates\md-integrity\src\clock_trust.rs); md-x-record-kinds-2 | none | no |
| INT-11 | Each fix captures raw signals incl. GNSS measurements | md-location (crates\md-location\src\clean.rs) | signal capture = Kotlin LocationSourceFfi (S1) | shell |
| INT-12 | One flag engine in Rust core; phone makes evidence only | md-flags-engine (crates\md-flags\src\engine.rs); md-x-flags-binding | owner `flag` built; owner flag raising by md-owner cycle (INTEGRATION-PLAN:396) | no |
| INT-13 | Evidence package per flag, offline-verifiable, sent to driver on deduction | md-flags-evidence, md-x-flags-proofs (crates\md-flags\src\packages.rs) | owner `evidence` built (`views\home.rs:29`); driver `pay-notice` page (`DRIVER-UI.md:87`) | driver-backend |
| INT-14 | Release APK v2/v3 signed; verifier pins cert SHA-256 | md-integrity (crates\md-integrity\src\release_pin.rs) | release signing in shell row (`md-x-int-android-shell.json:15`, unlanded) | no |
| INT-15 | Root, hook, emulator checks give soft signals only | md-integrity (assurance.rs); md-x-record-kinds-2 | Java/native check code in no row (`md-x-int-android-checks` is emulator end-to-end checks, `orch-remaining-work.md` section 1) | shell |
| INT-16 | Re-enrolment creates linked new chain; owner approval | md-identity-enrol (device.rs); md-x-record-kinds-2 | driver `status` "new phone waiting" (`DRIVER-UI.md:71`); owner approval page `decision` (view not built) | driver-backend |
| INT-17 | No ID attestation or uniqueId | md-integrity (assurance.rs, attestation.rs) | none | no |
| INT-18 | Car hardware as signer | none | none | parked (`DEFINITION.md:287`: later) |
| INT-19 | Second time-anchor operator | none | none | parked (`DEFINITION.md:288`: later) |
| INT-20 | Galileo OSNMA signal | none | none | parked (`DEFINITION.md:289`: later) |
| INT-21 | One Rust three-state verdict with cross-runtime vectors | md-integrity (crates\md-integrity\src\geofence.rs); md-x-core-workflow (tests\it\x_core_workflow.rs) | none | no |
| INT-22 | BSSID promotes unknown to inside, never demotes | md-integrity (crates\md-integrity\src\wifi.rs) | BSSID read = S1 | no |
| INT-23 | Fix over 100 m accuracy or zero cannot claim inside | md-integrity (geofence.rs) | none | no |
| INT-24 | No check blocks field action; each yields a flag | md-integrity (assurance.rs, attestation.rs) | none | no |
| INT-25 | Passive crossings logged and lined up against punches | md-attendance-duty (crates\md-attendance\src\presence.rs) | passive crossing source = GeofenceSourceFfi (S1) | no |
| INT-26 | Clock-trust windows; >= 120 s drift flag | md-integrity (clock_trust.rs) | none | no |
| INT-27 | Mock fix gives unknown, excluded from fuel path-sum | md-integrity (geofence.rs) | none | no |
| INT-28 | Gaps no_data; unjudged unknown; stale sampler visible | md-integrity (geofence.rs; tests\it\integrity.rs) | none | no |
| INT-29 | Records never edited; corrections are new signed events | md-records-log (crates\md-records\src\log.rs; tests\it\records_log.rs) | none | no |
| INT-30 | Accelerometer cross-check | none | none | parked (`DEFINITION.md:299`: later) |
| INT-31 | Per-day evidence query for employer and driver views | md-flags-evidence (crates\md-flags\src\packages.rs) | owner `evidence`, `day` built; driver `records` page (`DRIVER-UI.md:97`) | driver-backend |
| INT-32 | Every consumer takes flags from the one engine | md-flags-engine (engine.rs) | none | no |
| INT-33 | Mock-location flag: hard on L-hardware, soft otherwise | md-flags-engine (crates\md-flags\src\engine.rs; md-integrity assurance.rs) | owner `flag` built; mock signal capture = S1 | no |

Process rulings skipped (no app or server content): UR-11, UR-12, UR-13, UR-16, UR-17, UR-29, A11-process parts, OA-9 build mechanics, X1-X3, D-01, D-04..D-06, D-07..D-09 (superseded by OA-10, covered above), D-10..D-17, D-19..D-27, D-31, D-34..D-45 (their app effects belong to the PROF, PAY, WATCH, TRAF, FIND, DRIVE, FACE, FUEL slices).

## Gaps

- MOV-004, MOV-005, MOV-006, MOV-007, MOV-008, MOV-016, MOV-019, MOV-041, INT-08, INT-11, A9 (shell, S1): the Kotlin implementations of the phone ports (location, activity, geofence, notification, camera, clock) and the duty foreground service are in no row; `md-x-int-android-shell.json:15` does not name them; `DRIVER-UI.md:110` lists them as shell needs.
- MOV-039, MOV-040, MOV-049, UR-18, UR-20, UR-26, OA-4, OA-10, D-33/D-46 (shell): need permission dialogs, vendor battery page, maps/dialer/WhatsApp intents, in-app camera, receipt picker, persistent notification: acts K-D3 (`DRIVER-UI.md:105`) are stub-only (row md-x-dui-shell) with no Kotlin counterpart in a row.
- INT-01 (shell): hardware attestation chain from the Keystore key (challenge, StrongBox/TEE) not named in the shell row.
- INT-15 (shell): root, hook and emulator checks in Java/native not in a row.
- A6, A8, UR-9, UR-24, OA-5, D-28, D-29/D-42, D-49, X3-2, MOV-001, MOV-010, MOV-014, MOV-025, MOV-034, INT-13, INT-16, INT-31 (driver-backend, S2): driver page exists; `DriverApp` views/commands missing, no row.
- MOV-018 (ui): polygon places with holes; owner `edit-place` is a circle with one pin.
- MOV-048 (ui): offline place index (reverse lookup, search) has no page or core caller.
- A5, UR-3, UR-5, UR-10, UR-19, UR-22, UR-25, OA-11, D-02, D-30, MOV-017, MOV-026, MOV-035, MOV-045 (other: owner views/commands not built, S3): decision, find, live, driving, face-checks, payrun, payment, loan, rewards, hh-places, hh-rules; commands decide, start_find, save_place, save_rule, change_loan_plan; no row.
- MOV-024, MOV-047, D-18 (other): owner `edit-place` default 100 m and minimum 20 m against rule default 150 m, minimum 100 m (`household.js:659,684`).
- MOV-038 (other): no page row renders offline map tiles.
- MOV-042 (other): owner day/month/trip views carry no provenance caption (0 grep hits in `views\day.rs`, `day.js`).
- UR-28, D-48 (other): typed invite code lookup across households not in a row; owner `setup-invite` shows its own code (`setup.js:131-136`).
- A12 (other): Play listing needs the user's developer account; APK download is the planned path.
- OA-7 (other): ids MNY-01..MNY-09 appear in no row or crate.

## Not found

MNY-01 to MNY-09 (OA-7 names them; no row, crate or DEFINITION table row in this slice). PROF-003 (D-28) not traced (outside slice).

DONE 21:56:31
