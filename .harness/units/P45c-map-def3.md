# P45c-map-def3: requirement coverage in the Android app, DEFINITION.md part 3 (slice 3)

Slice: `docs\product\DEFINITION.md` lines 471-716 (section 3 subsections 7 REWARDS, 8 PRIVACY, 9 EMS-GAP-SCAN, 10 DRIVER-PROFILE, 11 DRIVING, 12 WATCHDOG, 13 TRAFFIC, 14 FIND-MY-DRIVER; Counts; Unsettled; sections 4 and 5). Date 2026-12-09. Kind read, Sonnet. 128 requirement ids in the slice (RWD 24, PRV 31, G 34, PROF 11, DRIVE 8, WATCH 9, TRAF 5, FIND 6).

Legend (facts found; cited once here, short in the table):
- `L:<unit>` = domain unit landed on `build`: listed in `.harness\landings.jsonl` (kind recheck, 2026-12-08T22:39) and in `git log build`; its row `.harness\build-plan\<unit>.json` names the id in `tests.ids`; the test file is in `tests.file`. The id string appears in `crates\**\*.rs` for every id except PRV-014 and G-41 (row names them, no source hit).
- Owner views built in md-owner: 15 of 34 (home, setup, inbox, flag, evidence, day, month, trip, checklist-run, errand, money, ledger, balances, payments, record-payment; `crates\md-owner\src\views\home.rs:25-29`, `day.rs:32-36`, `money.rs:37-41`). The other 19 answer `{"notBuilt":true}` (`md-owner\src\lib.rs:138-145`): find, decision, live, driving, face-checks, payrun, payment, loan, rewards, household, hh-driver, hh-places, hh-car, vehicle, hh-rules, delegates, export, end-employment, spot-check. Owner commands built: 8 (`md-owner\src\commands\{day,home,money}.rs`: request_errand, cancel_errand, save_checklist, save_shift, confirm_deduction, dismiss_flag, record_payment, withdraw_deduction) plus sign_up and invite_driver (`md-ffi\src\x_app.rs:268-272`); the other 19 answer `not_built` (`lib.rs:148-157`). md-owner depends on md-flags, md-ledger, md-attendance, md-workflow, md-core only (`md-owner\Cargo.toml:9-15`): no md-notify, md-traffic, md-sensing, md-rewards, md-consent, md-identity.
- Owner pages = `prototype\owner-ui\js\pages\*.js` (43 pages, run on stand-in data; ids from `MD.registerPage`/`reg`).
- DrvB = driver backend missing: `DriverApp::query/handle` answer notBuilt/not_built (`md-ffi\src\x_app.rs:427-470`); no row adds driver views or commands (`orch-remaining-work.md` section 1b). md-ffi does export driver writers (`x_consent.rs`, `x_location.rs`, `x_pay.rs`, `x_fuel.rs`, `x_workflow.rs`).
- Driver pages = `docs\design\DRIVER-UI.md` section 3 (29 pages), built by rows md-x-dui-shell/join/duty/pay/me (`DRIVER-UI.md:126-130`): not landed, not started (need the user's go and Q1, `DRIVER-UI.md:116,132`).
- Shell = row md-x-int-android-shell (not landed): owns role choice, WebView, MDNative bridge, Keystore, transport, passkey, invite code and QR entry, WorkManager sync every 15 min, share sheet (`.harness\build-plan\md-x-int-android-shell.json`). Not in any row (`orch-remaining-work.md` section 1b; grep "foreground" over build-plan = 0): in-app camera, foreground location service with persistent notification, maps/dialer/WhatsApp intents, permission asks, local notifications, invite link App Links.
- Owner push by FCM is not planned (`INTEGRATION-PLAN.md:267`, D8 at :387); owner notices are polled (:280).
- gap? values may be joined with ` + ` when an id has more than one gap.

| id | text | backend: landed unit / row / crate:file | app: owner page / driver page / row | gap? |
|---|---|---|---|---|
| RWD-01 | Weekly score from recorded, checked events only | L:md-rewards (rewards.rs) | owner `rewards` money.js:932 (view not built); driver `progress` (DRIVER-UI.md:93), row md-x-dui-me | driver-backend + other: owner rewards view not wired |
| RWD-02 | Baseline = mean of best 8 of last 20 weeks | L:md-rewards | owner `rewards`; driver `progress`, row md-x-dui-me | driver-backend + other: owner rewards view not wired |
| RWD-03 | Goal exists only after driver accepts in app | L:md-rewards; md-core\src\x_pay.rs:29-31 (GoalProposed/GoalAccepted) | owner `rewards` goals money.js:142-151; driver `goal` (DRIVER-UI.md:92), row md-x-dui-me | driver-backend + other: owner goal command not wired |
| RWD-04 | Driver progress data: gap, goal progress, streak | L:md-rewards | driver `progress`, row md-x-dui-me | driver-backend |
| RWD-05 | Streak rule with off days, leave, monthly freeze | L:md-rewards | driver `progress`, `leave` (DRIVER-UI.md:93,95), row md-x-dui-me | driver-backend |
| RWD-06 | Reward is pending until week close plus flag window | L:md-rewards | owner `rewards`; driver `rewards` pending/payable/paid/cancelled (DRIVER-UI.md:94) | driver-backend + other: owner rewards view not wired |
| RWD-07 | Budget, cap, rules stored before period, readable | L:md-rewards | owner `rewards` budget locked money.js:154; driver reads on `rewards`/`progress` | driver-backend + other: owner rewards view not wired |
| RWD-08 | Reward paid by record-only payout from budget; step-up | L:md-rewards; md-owner\src\commands\money.rs:69 (reward payout kind) | owner `record-payment` built (views\money.rs:41, commands\money.rs:41); driver `details` payout_set (DRIVER-UI.md:97,104); step-up = BiometricPrompt in shell row | driver-backend |
| RWD-09 | Fixed notification set generated on device | L:md-rewards | driver `allow` notifications page (DRIVER-UI.md:43); no local-notification code in shell row | shell + driver-backend |
| RWD-10 | Employer queries return only own driver's progress | L:md-rewards; L:md-x-server-rls | owner `rewards` (view not built) | other: owner rewards view not wired |
| RWD-11 | League opt-in, handles, cohorts, tiers | none (later) | none | parked (DEFINITION.md:485 later UR-6; section 5 :698) |
| RWD-12 | League value, shrink, rank by mean minus spread | none (later) | none | parked (DEFINITION.md:486 UR-6; :698) |
| RWD-13 | League display data: band, tier, neighbours | none (later) | none | parked (DEFINITION.md:487 UR-6; :698) |
| RWD-14 | Week-to-week rise steps, review hold | none (later) | none | parked (DEFINITION.md:488 UR-6; :698) |
| RWD-15 | League screening, withdrawal on repeat hits | none (later) | none | parked (DEFINITION.md:489 UR-6; :698) |
| RWD-16 | Quarterly soft tier reset | none (later) | none | parked (DEFINITION.md:490 UR-6; :698) |
| RWD-17 | Weekly relay of handle and league value | none (later) | none | parked (DEFINITION.md:491 UR-6; :698) |
| RWD-18 | Reward records 90 days on phone, then archive | L:md-archive (archive.rs:139 test) | no phone-to-archive move job found in md-client, md-ffi (grep archive: only md-core\src\x_pay.rs) | other: phone-to-archive move not wired |
| RWD-19 | Every score/reward/eligibility rule readable by driver | L:md-core-driver | driver `rewards`/`progress`, row md-x-dui-me | driver-backend |
| RWD-20 | Daily earned/owed shown to driver, gross and net apart | L:md-core-driver | driver `pay` figures (DRIVER-UI.md:86), row md-x-dui-pay | driver-backend |
| RWD-21 | Reward proposal module; only employer approval writes money | L:md-rewards; md-core\src\x_pay.rs:30 (EmployerApproval) | owner `rewards` (view not built; no approve command in built list) | other: owner reward approval not wired |
| RWD-22 | Goal thresholds reachable in 3-5 weeks | L:md-rewards (check_threshold, md-core\src\x_pay.rs:29) | owner `rewards` goals money.js:142-151 | other: owner goal command not wired |
| RWD-23 | Threshold window rolling, resets on award | none (later) | none | parked (DEFINITION.md:497 later D-11) |
| RWD-24 | Push only on increase of day's gross figure | none (later) | none | parked (DEFINITION.md:498 later D-11) |
| PRV-001 | Household isolated domain, own keys | L:md-server-edge; L:md-x-server-rls (RLS) | none needed | no |
| PRV-002 | Three roles; delegate sees only named record types | L:md-identity-roles (delegates.rs) | owner `delegates` household.js:985 (view and commands invite_delegate, set_delegate_access, revoke_delegate not built); driver own-data views = DrvB | driver-backend + other: owner delegates not wired |
| PRV-003 | Balancing record per data stream | none | none | parked (DEFINITION.md:506 out, UR-9) |
| PRV-004 | Versioned hashed notice, English and Urdu, before each permission | L:md-consent (notices.rs) | driver `allow` x3, `consent` (DRIVER-UI.md:43-44,72); K-D3 `ask_permission` (:105) | driver-backend + shell |
| PRV-005 | Granular append-only hash-chained consent log on both phones | L:md-consent (log.rs); ffi consent_decide x_consent.rs:87 | driver `consent`, `details` consents; owner `hh-driver` "Phones and consent" household.js:402 (view not built) | driver-backend + other: owner hh-driver view not wired |
| PRV-006 | Monitoring consent condition; withdrawal at next duty end | L:md-consent (monitoring.rs); ffi monitoring_withdraw x_consent.rs:109 | driver `details` consent_withdraw (DRIVER-UI.md:97,104), `duty` "consent needed" state (:75); owner sees flag in `inbox` (built) | driver-backend |
| PRV-007 | Location only between shift start and end, except find | L:md-attendance-duty | driver `duty` Start/End (DRIVER-UI.md:49); capture needs foreground location service (no row) | driver-backend + shell |
| PRV-008 | Persistent notification while capture runs | L:md-core-driver | foreground service notification "My Driver · On duty" (DRIVER-UI.md:49,110); not in shell row | shell |
| PRV-009 | No microphone, screen, messages, contacts access | none (out) | none | parked (DEFINITION.md:512 out UR-9; section 5 :703) |
| PRV-010 | No third-party analytics or advertising SDK | L:md-skeleton; crates\xtask\tests\it\skeleton.rs:34 | Android dependency list not yet built (shell row not landed) | no |
| PRV-011 | Pay deducted only on employer confirmation; driver gets evidence | L:md-ledger-book | owner `confirm_deduction` built (commands\home.rs:38); driver `pay-notice` (DRIVER-UI.md:87), row md-x-dui-pay | driver-backend |
| PRV-012 | Flags carry evidence, never act alone | L:md-flags-engine | owner `flag`, `evidence`, `inbox` built (views\home.rs:25-29) | no |
| PRV-013 | Anonymous league opt-in, minimum group size | none (later) | none | parked (DEFINITION.md:516 later UR-6; :698) |
| PRV-014 | Face matching on device only, separate consent, fallback | L:md-face (md-face-litert not landed, face model D5 open, INTEGRATION-PLAN.md:384) | driver `face-enrol`, `face-check` (DRIVER-UI.md:45,83); owner `setup-face` (built page), `face-checks` (view not built); camera = K-D3 `face_frames` | driver-backend + shell + other: face model D5 undecided |
| PRV-015 | Automatic deletion at 90 days, 2 years | none | none | parked (DEFINITION.md:518 out UR-9) |
| PRV-016 | Trail compaction at shift close | none | none | parked (DEFINITION.md:519 out UR-9, OA-9) |
| PRV-017 | Driver self-export JSON, CSV, summary | L:md-consent (exports.rs); ffi driver_export x_consent.rs:139 | driver `details` Export (DRIVER-UI.md:97,104); share = K-D3 `share_file` (not in shell row) | driver-backend + shell |
| PRV-018 | Employer export of household data | L:md-consent; ffi household_export x_consent.rs:148 | owner `export` household.js:1037 (view and export_records not built); shell row hands Blob to share sheet | other: owner export view/cmd not wired |
| PRV-019 | Breach notice within 72 hours, breach record | L:md-consent; ffi breach_record x_consent.rs:129 | no page on either side (grep breach in owner-ui = 0; none in DRIVER-UI.md) | ui |
| PRV-020 | No CNIC stored unless workflow needs it | none | none | parked (DEFINITION.md:523 out UR-9; UR-20 stores NIC under PROF-001) |
| PRV-021 | Play monitoring-app package complete | L:md-consent (notices.rs:148 five-item checklist) | Play listing deferred; APK download now (INTEGRATION-PLAN.md:385 D6) | other: Play package deferred by D6 |
| PRV-022 | Coarse location first, fine justification | none | none | parked (DEFINITION.md:525 out UR-9) |
| PRV-023 | Server hosted in Pakistan | none | none | parked (DEFINITION.md:526 out UR-9) |
| PRV-024 | Driver contract record carries monitoring clause | L:md-consent | owner setup step "Driver accepts the contract" (views\home.rs:278, built); driver `contract` (DRIVER-UI.md:44) | driver-backend |
| PRV-025 | Driver under 18 refused or limited | L:md-consent (minors.rs); ffi join_age_check x_consent.rs:157 | no date-of-birth input on driver `profile` (DRIVER-UI.md:41; grep birth over DRIVER-UI, owner-ui = 0) | ui |
| PRV-026 | EU/UK DPIA, private-use pause | none (later) | none | parked (DEFINITION.md:529 later UR-7) |
| PRV-027 | Household archive readable by household roles | L:md-archive; md-x-server-archive landed | no archive read in md-client/md-ffi (grep) | other: no client archive read found |
| PRV-028 | US state notice laws | none (later) | none | parked (DEFINITION.md:531 later) |
| PRV-029 | Consent ordering guard, replayed given ignored | L:md-consent | none needed | no |
| PRV-030 | Deletion anonymises PII rows | none | none | parked (DEFINITION.md:533 out UR-9) |
| PRV-031 | Delegate minimised view | none | none | parked (DEFINITION.md:534 out UR-9) |
| G-01 | Pay period chosen by employer, explicit cut time | L:md-ledger-pay (ledger_pay.rs) | owner `payrun` money.js:926 and `edit-rule` pay group household.js:854 (views and run_pay not built) | other: owner payrun/pay rule not wired |
| G-02 | Pay document carries evidence flags | L:md-ledger-pay | owner `payrun`, `payment` (views not built) | other: owner payrun view not wired |
| G-03 | hours = minutes/60 one decimal, not ported | none | none | parked (DEFINITION.md:544 "not ported", replaced by WF-12) |
| G-04 | One pay file per period, numbered revisions | L:md-ledger-pay | owner `payrun` (view not built) | other: owner payrun view not wired |
| G-05 | Late-sync audit, stale pay export | L:md-ledger-pay | owner `payrun` (view not built) | other: owner payrun view not wired |
| G-06 | Five ledger kinds, deduction only after confirmation | L:md-ledger-book | owner `ledger` built (views\money.rs:38); `confirm_deduction` built (commands\home.rs:38) | no |
| G-07 | occurred_on vs created_at | L:md-ledger-book | owner `record-payment`, `ledger` built (views\money.rs:38,41) | no |
| G-08 | Mandatory note on every row, shown to worker | L:md-ledger-book | owner `record-payment` built; driver `pay-book` (DRIVER-UI.md:91), row md-x-dui-pay | driver-backend |
| G-09 | Void and re-log, first reason kept | L:md-ledger-book | owner `payment` void_payment (view and command not built); driver `pay-book` struck rows | driver-backend + other: owner void_payment not wired |
| G-10 | Balance = signed sum of non-voided rows, one function | L:md-ledger-book | owner `balances` built (views\money.rs:39) | no |
| G-11 | Advance availability formula, cooldown, policy off | L:md-ledger-book | driver `advance` (DRIVER-UI.md:89), row md-x-dui-pay; owner side `decide` not built | driver-backend + other: owner decide cmd not wired |
| G-12 | One open advance request, frozen snapshot | L:md-ledger-book | driver `advance` shows open request (DRIVER-UI.md:89) | driver-backend |
| G-13 | Approval re-checks only balance owed | L:md-ledger-book | owner approval command `decide` not built (md-owner\src\lib.rs:62-90 vs handlers) | other: owner decide cmd not wired |
| G-14 | Exactly-once disbursement, idempotency key | L:md-ledger-pay | owner `record-payment` built, record_payment built (commands\money.rs:41) | no |
| G-16 | One writer per household ledger | L:md-store-pg (store_pg.rs) | none needed | no |
| G-17 | Hash chain format | L:md-c-records (c_records.rs) | none needed | no |
| G-18 | Verify = recompute + reconcile | L:md-records-log (records_log.rs) | none needed | no |
| G-20 | Cut tail detected by kept head hash | L:md-records-log | none needed | no |
| G-21 | Migrations never rebuild chain | L:md-records-log (architecture-owned) | none needed | no |
| G-23 | Payment void stamps, trust window, reason | L:md-ledger-book | none beyond owner `payment` (view not built) | other: owner payment view not wired |
| G-24 | Rates snapshotted onto document | L:md-ledger-pay | owner `payrun` (view not built) | other: owner payrun view not wired |
| G-25 | One integer rounding rule | L:md-ledger-pay | none needed | no |
| G-36 | Constant-time compare on bytes | L:md-server-edge | none needed | no |
| G-38 | Selfie pointer pending to uploaded | none (later) | none | parked (DEFINITION.md:565 later, LT-3 D-08) |
| G-39 | Evidence flags in one function | L:md-flags-engine | owner `flag`, `evidence` built | no |
| G-40 | Arrival gate warns with distance; map deep link | L:md-attendance-duty | driver `trip` Directions K-D3 `open_maps` (DRIVER-UI.md:50,105); map intent not in shell row | driver-backend + shell |
| G-41 | Client pre-check; stable outbox ids, repeat tap one event | L:md-sync row lists id (no source hit) | driver `duty` offline "Saved · sends when online" (DRIVER-UI.md:32) | driver-backend |
| G-42 | Fuel form rules | none | none | parked (DEFINITION.md:569 out, FUEL-036 D-06) |
| G-43 | Auto fuel under 1 km prompts manual entry | none | none | parked (DEFINITION.md:570 out, FUEL-037 D-06) |
| G-44 | Payment before negotiation (customer billing) | none | none | parked (DEFINITION.md:571 out; section 5 :715) |
| G-45 | Late payment accepted and flagged | L:md-ledger-book | none needed | no |
| G-48 | Server near users, few round trips | L:md-server-edge | none needed | no |
| G-49 | Jobs single-replica, idempotent | L:md-server-edge | none needed | no |
| G-52 | Pay periods, rates, release, deduction on top of G-06..G-25 | L:md-ledger-pay | owner `payrun`, `payments`; `run_pay`, `release_pay` not built | other: owner payrun/run_pay not wired |
| PROF-001 | Driver join request: photos, NIC, licence, selfie, in-app camera | L:md-identity-roles; L:md-x-int-storage (media upload) | driver `profile` five tiles (DRIVER-UI.md:41); K-D3 `photo` act; camera not in shell row | driver-backend + shell |
| PROF-002 | Employer accepts or declines profile; versioned record | L:md-identity-roles (profile.rs) | owner `decision` home.js:888 (accept_profile not built; view not built), `hh-driver`; driver `status` (DRIVER-UI.md:42) | driver-backend + other: owner accept_profile not wired |
| PROF-003 | Licence expiry drives watchdog 30 days and on the day | L:md-notify-watchdog | owner `hh-driver` licence mark household.js:313,378,417; `edit-rule` alert kind licenceExpiry :865 (views not built; md-owner has no md-notify); driver `details` licence expiry (DRIVER-UI.md:97) | driver-backend + other: owner licence alert not wired |
| PROF-004 | One-tap call and WhatsApp both ways via phone's own apps | L:md-core-employer (employer.rs:218 call, :223 whatsapp_link) | owner home.js:402, household.js:421 (simulated toast `openingWa`); driver `details`, `emergency` (DRIVER-UI.md:55,97); K-D3 `call_owner`/`whatsapp_owner`; not in shell row | shell + driver-backend |
| PROF-005 | In-app calling and chat | none (later) | none | parked (DEFINITION.md:587 later UR-26; section 5 :706) |
| PROF-006 | Professional profile across households | none (later) | none | parked (DEFINITION.md:588 later UR-27; :709) |
| PROF-007 | One Android app, role chosen at sign-up | L:md-identity-roles | shell row role choice, test int_android_shell_004 (md-x-int-android-shell.json) | no |
| PROF-008 | Owner passkey sign-up, no SMS, recovery codes | L:md-identity-enrol | owner `setup-signup`, `recovery` pages; sign_up built (md-ffi\src\x_app.rs:268); passkey in shell row | no |
| PROF-009 | Driver joins by invite code or QR, 10 min, single use | L:md-identity-enrol; server create_invite routes.rs:1891 | owner `setup-invite` + invite_driver built (x_app.rs:272) but page draws own code (setup.js:131-136); driver `join` (DRIVER-UI.md:40); QR scan in shell row; typed-code lookup across households and invite link have no row (orch-remaining-work.md section 1b) | driver-backend + backend + shell |
| PROF-010 | New driver phone only by owner in-person approval | L:md-identity-enrol (revocation.rs) | driver `status` new-phone state (DRIVER-UI.md:71); owner `hh-driver` "Phones" (view not built) | driver-backend + other: owner hh-driver view not wired |
| PROF-011 | Paid SMS sign-in | none (later) | none | parked (DEFINITION.md:593 later UR-28; section 5 :708) |
| DRIVE-001 | Record speeding, harsh events on duty from phone sensors | L:md-sensing-detect (harsh.rs); ffi write_harsh_driving x_location.rs:113 | driver: no page needed; sensor/location capture service not in any row | shell |
| DRIVE-002 | Speeding rule: limit, tolerance, 10 s, labels | L:md-sensing-detect (speeding.rs) | same as DRIVE-001 | shell |
| DRIVE-003 | Per-trip and weekly metrics beside own 4-week average | L:md-sensing-score; md-core\src\employer.rs:228 driving_score | owner `driving` day.js:987 (view not built); driver `driving` (DRIVER-UI.md:96), row md-x-dui-me | driver-backend + other: owner driving view not wired |
| DRIVE-004 | Severe events and speeding over margin raise a flag | L:md-sensing-detect (harsh.rs:34, speeding.rs:49 raises_flag); md-notify tiers.rs:20 DrivingFlag | owner `flag`/`inbox` built, but owner flag words list has no driving kind (views\home.rs, grep speeding/harsh = 0; md-flags\src has no driving kind) | other: owner flag list lacks driving kind |
| DRIVE-005 | Battery cost of capture measured against 5 points | L:md-sensing-detect | field measurement on reference phone; no row | shell |
| DRIVE-006 | Driving metrics into score/goals | none (later) | none | parked (DEFINITION.md:604 later UR-22 D-36) |
| DRIVE-007 | Weekly driving score 0-100 for owner | L:md-sensing-score (score.rs:111); md-core\src\employer.rs:228 | owner `driving` day.js:987 weekScore (view not built) | other: owner driving view not wired |
| DRIVE-008 | Phone-handling detection | none (later) | none | parked (DEFINITION.md:606 later OA-11) |
| WATCH-001 | Three tiers urgent/daily/record; flags always in list | L:md-notify-watchdog; owner inbox tier order views\home.rs:184-185 | owner `inbox` built; urgent "pushed at once" has no push (no FCM, INTEGRATION-PLAN.md:267; polling 15 min :280); no local-notification code in shell row | shell |
| WATCH-002 | Default urgent list; employer may move kinds | L:md-notify-watchdog (tiers.rs) | owner `edit-rule` alerts group household.js:854-866 (view not built); notifications as WATCH-001 | shell + other: owner alert-tier rule not wired |
| WATCH-003 | Group urgent items of one kind within 30 min | L:md-notify-watchdog; server routes.rs:2364 (grouped per kind and driver) | none needed | no |
| WATCH-004 | Own-pattern daily notices, not flags | L:md-notify-watchdog | owner `inbox` daily tier (built) | no |
| WATCH-005 | Deterministic rules, no cloud AI, stores kind/tier/action | L:md-notify-watchdog | none needed | no |
| WATCH-006 | Urgent item reaches owner within 2 minutes | L:md-notify-outbox (outbox.rs); server outbox route routes.rs:1114 | owner polling every 15 min (INTEGRATION-PLAN.md:280), FCM not planned (:267, D8 :387) | other: polling 15 min against 2 min target |
| WATCH-007 | Learned AI ranking | none (later) | none | parked (DEFINITION.md:618 later D-32; section 5 :710) |
| WATCH-008 | Owner sees each driver phone's last sync; 24 h silence daily item | L:md-notify-watchdog | owner `home` lastSyncMin built (views\home.rs:386) | no |
| WATCH-009 | Driver one-tap emergency, urgent to every owner | L:md-notify-watchdog; ffi write_emergency x_location.rs:131 | driver `emergency` (DRIVER-UI.md:55), row md-x-dui-duty; owner `home` emergency card home.js:384 but view returns `"emergency": null` (views\home.rs:402); call via dialer not in shell row | driver-backend + shell + other: owner home emergency null |
| TRAF-001 | Server collects traffic news from public sources | L:md-traffic; md-server\src\feeds.rs:29; L:md-x-server-feeds | none needed (apps call no traffic service) | no |
| TRAF-002 | Item reaches household only when relevant to car | L:md-traffic (relevance.rs); md-server\src\feeds.rs:29-34 | none needed | no |
| TRAF-003 | Owner alert worded by trip it may delay; driver gets item | L:md-traffic (wording.rs) | owner `edit-rule` alert kind traffic household.js:866 (view not built); no traffic item in md-owner; driver `duty` notices row (DRIVER-UI.md:77) | driver-backend + other: owner traffic alert not wired |
| TRAF-004 | Expired items dropped, duplicates shown once | L:md-traffic (expiry.rs, dedupe.rs) | none needed | no |
| TRAF-005 | Fleet speed summaries from driver phones mark a jam | L:md-traffic (aggregation.rs:24 detect_jams); no caller in md-server, md-core, md-ffi (grep) | driver phone summary upload: no route, no client code found | other: edge-summary upload and jam ingest not wired |
| FIND-001 | Find my driver: direction and distance range, offline basemap | L:md-maps-match (maps_match.rs) | owner `find` home.js:698 (view and start_find not built); compass and map in phone: not in shell row | shell + other: owner find view/cmd not wired |
| FIND-002 | Find session samples every 5 s, 15 min cap | L:md-location (location.rs); md-core\src\x_location.rs:3 | driver phone sampling = location service (no row); driver `duty` notice "finding you" (DRIVER-UI.md:56) | shell + driver-backend |
| FIND-003 | Find session only off-duty collection, driver notified | L:md-relay; server find_open routes.rs:1247-1248; md-ffi write_find_record x_location.rs:98 | driver notification during session = shell notification (no row); `duty` notices row | shell + driver-backend |
| FIND-004 | On-phone direction math, tiles self-hosted, own location permission | L:md-maps-match; L:md-mapbuild; md-maps-pack | owner `find` page; location permission and map in shell: not in shell row | shell |
| FIND-005 | Close mode within 50 m with parked fix, call, WhatsApp | L:md-maps-match | owner `find` page home.js:698; call/WhatsApp intents not in shell row | shell + other: owner find view not wired |
| FIND-006 | Parked fix saved at last stop, optional photo | L:md-maps-match; ffi write_parked_fix x_location.rs:83 | driver `trip` "Add a parking photo" (DRIVER-UI.md:50); photo via in-app camera (no row) | driver-backend + shell |

## Gaps

- RWD-01: driver-backend + other: owner rewards view not wired (Weekly score from recorded, checked events only)
- RWD-02: driver-backend + other: owner rewards view not wired (Baseline = mean of best 8 of last 20 weeks)
- RWD-03: driver-backend + other: owner goal command not wired (Goal exists only after driver accepts in app)
- RWD-04: driver-backend (Driver progress data: gap, goal progress, streak)
- RWD-05: driver-backend (Streak rule with off days, leave, monthly freeze)
- RWD-06: driver-backend + other: owner rewards view not wired (Reward is pending until week close plus flag window)
- RWD-07: driver-backend + other: owner rewards view not wired (Budget, cap, rules stored before period, readable)
- RWD-08: driver-backend (Reward paid by record-only payout from budget; step-up)
- RWD-09: shell + driver-backend (Fixed notification set generated on device)
- RWD-10: other: owner rewards view not wired (Employer queries return only own driver's progress)
- RWD-18: other: phone-to-archive move not wired (Reward records 90 days on phone, then archive)
- RWD-19: driver-backend (Every score/reward/eligibility rule readable by driver)
- RWD-20: driver-backend (Daily earned/owed shown to driver, gross and net apart)
- RWD-21: other: owner reward approval not wired (Reward proposal module; only employer approval writes money)
- RWD-22: other: owner goal command not wired (Goal thresholds reachable in 3-5 weeks)
- PRV-002: driver-backend + other: owner delegates not wired (Three roles; delegate sees only named record types)
- PRV-004: driver-backend + shell (Versioned hashed notice, English and Urdu, before each permission)
- PRV-005: driver-backend + other: owner hh-driver view not wired (Granular append-only hash-chained consent log on both phones)
- PRV-006: driver-backend (Monitoring consent condition; withdrawal at next duty end)
- PRV-007: driver-backend + shell (Location only between shift start and end, except find)
- PRV-008: shell (Persistent notification while capture runs)
- PRV-011: driver-backend (Pay deducted only on employer confirmation; driver gets evidence)
- PRV-014: driver-backend + shell + other: face model D5 undecided (Face matching on device only, separate consent, fallback)
- PRV-017: driver-backend + shell (Driver self-export JSON, CSV, summary)
- PRV-018: other: owner export view/cmd not wired (Employer export of household data)
- PRV-019: ui (Breach notice within 72 hours, breach record)
- PRV-021: other: Play package deferred by D6 (Play monitoring-app package complete)
- PRV-024: driver-backend (Driver contract record carries monitoring clause)
- PRV-025: ui (Driver under 18 refused or limited)
- PRV-027: other: no client archive read found (Household archive readable by household roles)
- G-01: other: owner payrun/pay rule not wired (Pay period chosen by employer, explicit cut time)
- G-02: other: owner payrun view not wired (Pay document carries evidence flags)
- G-04: other: owner payrun view not wired (One pay file per period, numbered revisions)
- G-05: other: owner payrun view not wired (Late-sync audit, stale pay export)
- G-08: driver-backend (Mandatory note on every row, shown to worker)
- G-09: driver-backend + other: owner void_payment not wired (Void and re-log, first reason kept)
- G-11: driver-backend + other: owner decide cmd not wired (Advance availability formula, cooldown, policy off)
- G-12: driver-backend (One open advance request, frozen snapshot)
- G-13: other: owner decide cmd not wired (Approval re-checks only balance owed)
- G-23: other: owner payment view not wired (Payment void stamps, trust window, reason)
- G-24: other: owner payrun view not wired (Rates snapshotted onto document)
- G-40: driver-backend + shell (Arrival gate warns with distance; map deep link)
- G-41: driver-backend (Client pre-check; stable outbox ids, repeat tap one event)
- G-52: other: owner payrun/run_pay not wired (Pay periods, rates, release, deduction on top of G-06..G-25)
- PROF-001: driver-backend + shell (Driver join request: photos, NIC, licence, selfie, in-app camera)
- PROF-002: driver-backend + other: owner accept_profile not wired (Employer accepts or declines profile; versioned record)
- PROF-003: driver-backend + other: owner licence alert not wired (Licence expiry drives watchdog 30 days and on the day)
- PROF-004: shell + driver-backend (One-tap call and WhatsApp both ways via phone's own apps)
- PROF-009: driver-backend + backend + shell (Driver joins by invite code or QR, 10 min, single use)
- PROF-010: driver-backend + other: owner hh-driver view not wired (New driver phone only by owner in-person approval)
- DRIVE-001: shell (Record speeding, harsh events on duty from phone sensors)
- DRIVE-002: shell (Speeding rule: limit, tolerance, 10 s, labels)
- DRIVE-003: driver-backend + other: owner driving view not wired (Per-trip and weekly metrics beside own 4-week average)
- DRIVE-004: other: owner flag list lacks driving kind (Severe events and speeding over margin raise a flag)
- DRIVE-005: shell (Battery cost of capture measured against 5 points)
- DRIVE-007: other: owner driving view not wired (Weekly driving score 0-100 for owner)
- WATCH-001: shell (Three tiers urgent/daily/record; flags always in list)
- WATCH-002: shell + other: owner alert-tier rule not wired (Default urgent list; employer may move kinds)
- WATCH-006: other: polling 15 min against 2 min target (Urgent item reaches owner within 2 minutes)
- WATCH-009: driver-backend + shell + other: owner home emergency null (Driver one-tap emergency, urgent to every owner)
- TRAF-003: driver-backend + other: owner traffic alert not wired (Owner alert worded by trip it may delay; driver gets item)
- TRAF-005: other: edge-summary upload and jam ingest not wired (Fleet speed summaries from driver phones mark a jam)
- FIND-001: shell + other: owner find view/cmd not wired (Find my driver: direction and distance range, offline basemap)
- FIND-002: shell + driver-backend (Find session samples every 5 s, 15 min cap)
- FIND-003: shell + driver-backend (Find session only off-duty collection, driver notified)
- FIND-004: shell (On-phone direction math, tiles self-hosted, own location permission)
- FIND-005: shell + other: owner find view not wired (Close mode within 50 m with parked fix, call, WhatsApp)
- FIND-006: driver-backend + shell (Parked fix saved at last stop, optional photo)

Notes on the gaps (facts found):
- driver-backend (38 ids): one cause for all, `DriverApp` answers notBuilt (`crates\md-ffi\src\x_app.rs:427-470`) and no row adds driver views K-D1 or commands K-D2 (`docs\design\DRIVER-UI.md:103-104,109`; `orch-remaining-work.md` section 1b). The driver pages themselves are rows md-x-dui-* (not landed, waiting for the user's go and Q1).
- shell (22 ids): the shell row does not list in-app camera, foreground location service with persistent notification, maps/dialer/WhatsApp intents, permission asks, local notifications, invite link (`orch-remaining-work.md` section 1b; `md-x-int-android-shell.json`).
- owner wiring: 15 of 34 owner views and 10 of 29 commands exist; the owner pages for rewards, driving, find, decision, payrun, payment, household (hh-*), delegates, export are prototype pages whose view/command answer notBuilt, and md-owner does not depend on md-notify, md-traffic, md-sensing, md-rewards, md-consent, md-identity (`md-owner\Cargo.toml:9-15`). No row in `.harness\build-plan\` names these owner views (rows md-x-int-owner-core, -views-day, -views-money landed with the 15).
- backend (PROF-009): typed invite code has no household, server must look the code up across households; no row (`DRIVER-UI.md:111`, `orch-remaining-work.md` section 1b). Also the owner `setup-invite` page draws its own code (`setup.js:131-136`).
- ui: PRV-019 (breach notice) and PRV-025 (date-of-birth input for the under-18 check) have logic in md-consent and ffi exports, and no page on either side.
- Face model D5 undecided (`INTEGRATION-PLAN.md:384`): PRV-014 waits on row md-face-litert (wave E).

## Non-goals of section 5 (excluded; they make the ids named `parked`)

Section 4 lists the R1 feature groups per domain; every id it names is in the table above or in other slices. Section 5 (DEFINITION.md:693-715) excludes: UI/UX design and the "three things per page" rule (X1); car hardware (A4: INT-18, FUEL-021); the product holding money (UR-2: PAY-016, PAY-018, PAY-022); the league (UR-6: RWD-11..17, PRV-013); driver explanation, reply, note, voice (A8); automatic deduction or status change from a flag (UR-10); third-party cloud APIs (A7, UR-1); location pause on duty and off-duty tracking except the find session (UR-7, MOV-002, FIND-003); microphone, screen, messages, contacts access; on-device OCR, accelerometer cross-check, OSNMA, second time anchor, face-model certification, screen-light challenge (FUEL-020, PAY-045, INT-30, INT-20, INT-19, FACE-19, FACE-18); payment gateway and QR confirmation between phones (PAY-040, PAY-046); in-app calling or chat (PROF-005); in-app turn-by-turn navigation (MOV-050); SMS sign-in (PROF-011); driver network across households (PROF-006); learned watchdog (WATCH-007); NADRA or licence-authority check; car tracking off duty; per-km auto fuel and tank model (FUEL-033, FUEL-035..037); statutory deductions, multi-currency, other countries (PAY-023, PAY-024, WF-36, PRV-026, PRV-028); customer billing (G-44).

Counts and Unsettled (DEFINITION.md:643-669): Counts table totals 358 rows (292 R1, 49 later, 16 out, 1 other); this slice's sections list 24, 31, 34, 11, 8, 9, 5, 6 rows, equal to the ids tabled (128). Unsettled: "none".

## Not found

All 128 ids placed. Ids with a row naming them but no hit in crate source: PRV-014, G-41 (listed only in `tests.ids` of md-face and md-sync). Ids whose evidence is thin (judged from absence in grep): RWD-18 (no archive move job in md-client/md-ffi), PRV-027 (no client archive read), TRAF-005 (no caller of `detect_jams`). The owner pages cite page ids and lines of the prototype, not backend ids (the pages carry no requirement ids).
DONE 21:58
