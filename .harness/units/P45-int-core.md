# P45-int-core: what the phone-side core offers the owner screens (discovery only)

Paths are repo-relative to `crates\`. Marks: V = verified-in-code (read in this run). All line numbers are from the working tree on branch `build`, 2026-12-08. Orchestration document read in full first (hook gate). No cargo run (reading only).

Extra files read beyond the brief's named crates: `md-sync\src\message.rs`, `md-sync\src\cursor.rs` (the client-side sync pieces md-core imports), `md-wire\src\dto.rs` (UploadRequest/PullResponse), `md-server\src\routes.rs` (route table and config only), `md-server\src\main.rs`, `md-flags\src\engine.rs`, `md-flags\src\x_record_kinds.rs`, `md-flags\src\packages.rs`, `md-ledger\src\book.rs`, `md-ledger\src\pay.rs`, `md-ledger\src\pay_run.rs`, `md-attendance\src\hours.rs`, `trips.rs`, `places.rs`, `md-workflow\src\instances.rs`, `errands.rs`, `md-consent\src\exports.rs`, `md-records\src\projections.rs`, `Cargo.toml`, `.cargo\config.toml`, `rust-toolchain.toml`, test headers in `md-ffi\tests\it\` and `md-server\tests\it\`.

## 0. The ADR-001 shape: does `query(viewId, params)` / `handle(command)` / `ingest(batch)` exist?

No (V). A search of `crates\**\*.rs` for `fn query`, `fn handle`, `fn ingest`, `fn view`, `viewId`, `view_id` found only `WorkflowBook::ingest(&mut self, bytes: &[u8])` at `md-core\src\x_workflow.rs:381` (one record, not a batch, not an FFI export) and a test helper `view()` at `md-server\tests\it\x_core_workflow.rs:272`. md-ffi has no function that takes a view id or returns view state. The nearest equivalents:
- ingest of a batch: `Session::replay(records: Vec<Vec<u8>>) -> Result<u64, FfiError>` (`md-ffi\src\bindings.rs:290`) rebuilds the read model `CorrectionIndex` only, returns a count (V: `md-core\src\session.rs:130-136`, `md-records\src\projections.rs:26-30`).
- pulled page: `md_core::session::Session::pull(cursor, page)` (`md-core\src\session.rs:112`) is NOT exported by md-ffi (not in `bindings.rs`).
- commands: one exported writer per record kind (section 3); no generic `handle`.
- owner reads: Rust functions over Rust domain structs in md-core (`EmployerData`, `PayReplica::book`, `WorkflowBook`), none exported through md-ffi (section 2).

## 1. md-ffi exports (`#[uniffi::export]` and `uniffi::Object/Record/Enum`)

Crate: `md-ffi\Cargo.toml:9` `crate-type = ["lib", "cdylib", "staticlib"]`; `lib.rs:8-17` declares modules `bindings, bridge, errors, x_consent, x_fuel, x_location, x_pay, x_workflow` and `uniffi::setup_scaffolding!()`. All ids cross as 16 big-endian bytes (`bindings.rs:3`). Every call is wrapped in `guard` (errors -> `FfiError`; `errors.rs`).

### 1a. Setup / enrol
| Export | Args | Returns | path:line |
|---|---|---|---|
| `Store::new` (constructor) | none | `Arc<Store>`, an IN-MEMORY `Mutex<BTreeMap<RecordId, Vec<u8>>>` | `bindings.rs:94-103` ("In memory: the SQLite adapter (md-store-sqlite) replaces it in the shell build") |
| `Store::record_count` | none | `u64` | `bindings.rs:105` |
| `Core::new` (constructor) | `clock: Arc<dyn ClockFfi>`, `store: Arc<Store>`, `household: Vec<u8>` | `Result<Arc<Core>>` | `bindings.rs:139-149` |
| `Core::register_device` | `device: Vec<u8>`, `public_key: Vec<u8>` (SEC1 P-256, max 65 bytes) | `Result<()>`; records from an unregistered device are refused | `bindings.rs:152-162` |
| `Core::session` | `self: Arc<Core>` | `Arc<Session>` | `bindings.rs:164` |
| `Workflow::new` (constructor) | `zone: String`, `window_hour: i8`, `window_minute: i8`, `horizon_days: u32` (capped 31) | `Result<Arc<Workflow>>` (workflow read model, one per phone) | `x_workflow.rs:51-60` |
| `Workflow::set_role` | `device: Vec<u8>`, `role: FfiDeviceRole` | `Result<()>` | `x_workflow.rs:63` |
| `FuelDesk::new` | none | `Arc<FuelDesk>` (driver phone fuel state) | `x_fuel.rs:179-184` |
No invite/enrol/sign-up export exists in md-ffi (V: absent from all files above). Enrol/invite are server routes only (`md-server\src\routes.rs:1840-1846`).

### 1b. Sync / ingest
| Export | Args | Returns | path:line |
|---|---|---|---|
| `Session::apply` | `record: Vec<u8>` (max 1 MiB) | `Result<bool>` true = new, upload queued | `bindings.rs:244-264` |
| `Session::replay` | `records: Vec<Vec<u8>>` (max 100,000) | `Result<u64>` count | `bindings.rs:290-299` |
| `Session::take_uploads` | none | `Vec<FfiUpload>` = `{device: Vec<u8>, seq: u64, bytes: Vec<u8>, queued_at_unix_ms: i64}` | `bindings.rs:228-233, 302-304` |
| `Workflow::merge` | `session: Arc<Session>`, `record: Vec<u8>` | `Result<bool>`; the only exported way to take another device's record (pull) into a book | `x_workflow.rs:75-81` |
| `FuelDesk::acknowledge` | `device`, `next_seq: u64` | `Result<u32>` fills cleared | `x_fuel.rs:192` |
| `FuelDesk::set_stations` | `Vec<FfiFuelStation>` (max 1,000) | `Result<()>` | `x_fuel.rs:200` |
| `FuelDesk::pending` | none | `Result<u32>` | `x_fuel.rs:187` |
| `location_find_notice` (free fn) | `tier: String`, `body: String` | `Option<FfiFindNotice{open: bool, session: Vec<u8>}>` | `x_location.rs:43-49` |
The core does not make HTTP calls: the shell moves bytes (section 4).

### 1c. Owner queries (views)
None exported (V). The only read-ish exports are `Store::record_count` (`bindings.rs:105`), `Session::take_uploads`, `FuelDesk::pending` (driver), and the pure functions below.
Owner-oriented pure functions: `employer_whatsapp_link(number: String, installed: bool) -> Result<Option<String>>` (`bindings.rs:80-83`); `employer_call(phone: Arc<dyn TelephonyFfi>, number: String) -> Result<()>` (`bindings.rs:86-92`); `household_export(household: Vec<u8>, records: Vec<Vec<u8>>) -> Result<FfiExport{json, csv, summary}>` (`x_consent.rs:147-153`; caps `MAX_REPLAY_RECORDS`/`MAX_RECORD_BYTES`, `x_consent.rs:50-58`).

### 1d. Owner commands (exported writers; detail in section 3)
`Session::write_pay_transaction` (`x_pay.rs:32`); `Workflow::write_template_published` (`x_workflow.rs:93`); `Workflow::write_errand_transition` (`x_workflow.rs:131`, owner for states requested/cancelled); `Workflow::materialise` (`x_workflow.rs:84`); `FuelDesk::mark_station` (`x_fuel.rs:278`); `breach_record` (`x_consent.rs:129`).

### 1e. Driver-only
`Session::write_duty_started` (`bindings.rs:268`), `write_duty_event` (`x_location.rs:71`), `write_parked_fix` (`:83`), `write_find_record` (`:98`), `write_harsh_driving` (`:113`), `write_emergency` (`:131`); `consent_decide` (`x_consent.rs:87`), `contract_sign` (`:97`), `terms_accept` (`:103`), `monitoring_withdraw` (`:109`), `duty_start_check` (`:120`), `driver_export` (`:139`), `join_age_check` (`:157`); `Workflow::write_instance_answer` (`x_workflow.rs:106`), `write_instance_finished` (`:119`); `FuelDesk::record_fill` (`x_fuel.rs:215`); `driver_navigate_intent` (`bindings.rs:68`); `echo_id128` (`bindings.rs:56`, boundary test).

### 1f. Shell-implemented foreign traits (`bridge.rs:97-146`, `with_foreign`)
`LocationSourceFfi`, `MotionSensorSourceFfi`, `ClockFfi{now_unix_ms}`, `SecureKeyStoreFfi{public_key, sign(message, require_user_auth)}`, `NotifierFfi`, `NetTransportFfi{send(request: Vec<u8>) -> Vec<u8>}`, `MediaCaptureFfi`, `TelephonyFfi{dial}`, `GeofenceSourceFfi`, `ActivitySourceFfi`, `WifiSourceFfi`, `CameraFramesFfi` (12). Shared records: `FfiActor{role, device, household, author, key_id: u32, rule_version: u32}`, `FfiTimes{elapsed_realtime_ms, boot_id, wall_unix_ms}` (`bindings.rs:176-192`), `FfiPlatform`, `FfiDeviceRole{Driver, Owner}`, `FfiPosition{lat_e7, lon_e7}` (`bridge.rs:21`).

### 1g. Snapshot check
`md-ffi\tests\it\surface.snap` (83 lines, V) lists only `bindings.rs`, `bridge.rs`, `errors.rs`, `x_location.rs`. Its source list `SRC` in `tests\it\ffi.rs:10-16` has the same 5 files. The exports of `x_consent.rs`, `x_fuel.rs`, `x_pay.rs`, `x_workflow.rs` are not in the snapshot.

## 2. Owner views: what the core can answer (all are Rust-only, none exported through md-ffi)

All in `md-core\src\employer.rs` take `install: &Install` and refuse unless `CommandKind::OwnerOnly` (`employer.rs:48-50`). Input is `EmployerData{rules: &RuleBook, sessions: &[Session], trips: &[Trip], off: &BTreeMap<Date, DayOff>}` (`employer.rs:143-149`), "records already replayed by the caller": the core has no function that builds `EmployerData` from the record store (V: no such constructor in md-core src).

| Owner read | Function | Returned shape (fields) | path:line |
|---|---|---|---|
| Day / duty timeline | `EmployerData::day(install, Date)` | `DayView{day, hours: DayHours, trips: Vec<TripView>, provenance: Provenance}` | `employer.rs:134-139, 159-170` |
| Today | `EmployerData::today(install, clock)` | `DayView` | `employer.rs:173-177` |
| Month grid | `EmployerData::month(install, any_day)` | `Vec<DayView>` | `employer.rs:180-190` |
| Trip | `EmployerData::trip(install, TripId)` | `TripView{trip: Trip, provenance}` | `employer.rs:128-131, 192-195` |
| `DayHours` | (md-attendance) | `{day, sessions: u32, worked, waiting, rest_break, planned, late, overtime: Minutes, class: DayClass, flags: BTreeSet<Flag>}` | `md-attendance\src\hours.rs:109-121` |
| `Trip` | (md-attendance) | `{id, start: TripPoint{at,pos}, stop: TripPoint, waypoints: Vec<LatLon>, purpose, passengers: u8, waiting}` | `md-attendance\src\trips.rs:35-38, 55-63` |
| `Provenance` | | `Punches` / `Breadcrumbs{samples}` / `Estimate` | `employer.rs:118-125` |
| Places | `EmployerPlaces::{create, edit, live, fences, shape}` | `Place{id,name,kind,shape,bssids}` private fields; `PlaceId`; `Vec<Fence>` | `employer.rs:60-113`; `md-attendance\src\places.rs:203-209` |
| Weekly driving score | `driving_score(install, &[TripDrivingSummary])` | `WeeklyScore` | `employer.rs:228-231` |
| Pay computation | `compute_pay(install, &PayInput)` | `PayResult{lines: Vec<PayLine>, gross, due: Money, carry: Vec<Term>}` | `employer.rs:240-243`; `md-ledger\src\pay.rs:176-182`; `PayInput{gross, terms, deductions, paid, floor}` at `pay.rs:146-153` |
| Evidence re-check | `check_evidence(install, &EvidencePackage)` | `Result<()>` | `employer.rs:234-237` |
| Evidence package | (md-flags) | `EvidencePackage{flag, kind, grade, level, at, reason: String, records: Vec<RecordId>, anchors: Anchors{before,after}, sent_to_driver, proofs}` | `md-flags\src\packages.rs:56-69` |
| Flag (raised) | `Flag<Raised>::employer_prompt()` | `ConfirmPrompt{kind, grade, evidence: &[RecordId]}`; getters `kind, grade, level, at, evidence` | `md-flags\src\engine.rs:226-240, 258-268` |
| Flag raised record | `FlagRaised` | `{flag: EventId, kind, grade, level, at, records: Vec<RecordId>, media: Vec<CitedMedia{content_id, kind}>}` | `md-flags\src\x_record_kinds.rs:20-37` |
| Flag closed record | `FlagClosed` | `{flag, close: CloseEvent{subject, closed_at, pending: Vec<EventId>}}` | `x_record_kinds.rs:40-43`; `md-flags\src\evidence_gap.rs:30-35` |
| Pay ledger / balance | `PayReplica::from_store(store, posting_device)` then `.book(driver)` | `Book<Trusted>`; `book.balance(Account)`, `.pending`, `.transactions()`, `.turnover_in` | `md-core\src\x_pay.rs:257, 325; md-ledger\src\book.rs:466-486` |
| All balances | `balances(&book, driver)` | `BTreeMap<u8 code, Money>` for codes 0..=11 | `x_pay.rs:779-787` |
| Transaction (ledger row) | `Transaction` | `{id, occurred_on, created_at, entries, actor, device, source, reason_code, note, evidence, legal_basis, reverses, signature}` | `md-ledger\src\book.rs:288-304` |
| Accounts | `Account` | WagesExpense, RewardsExpense, ReimbursedExpense, DeductionsRecovered, EmployerFunds, PaidOutside, OpeningEquity, WagesPayable(d), AdvancesReceivable(d), LoansReceivable(d), ExpenseFloat(d), UnallocatedCredit(d) | `book.rs:132-147` |
| Statement | `Statement` | `{household, period, revision, lines: Vec<PayLine>, payments, advance_balance, loan_balance}`; digest `statement_digest` | `md-ledger\src\pay_run.rs:359-367`; `x_pay.rs:451` |
| Daily money figure | `daily_figure(book, driver, day_start, day_end)` | `Option<DailyFigure{gross, net}>` | `x_pay.rs:723-744` |
| Period archive | `archive_closed(&mut PayRuns, now)` / `restore_archived` | `Vec<ArchiveItem{id: Hash, bytes, archived}>` | `x_pay.rs:585-622` |
| Rewards | `plan_reward(..)` / `post_reward` | `RewardPlan{transaction, record: RewardRecord, entry}` from `RewardInput{id, goal, kind, amount, events, week_close, flag_window}` | `x_pay.rs:647-699` |
| Checklists | `WorkflowBook::{instance, instance_ids, errand_state, gaps}` | `Instance{template, version, pause_point, date, window_open, created_at, status, answers: Vec<Option<Answer>>}`; `Vec<GapFlag{step: usize}>`; `Option<ErrandState>` | `x_workflow.rs:270-280, 421-425`; `md-workflow\src\instances.rs:71-87` |
| Errand | `Errand` (domain) | `{id, state, reason, updated_at}` | `md-workflow\src\errands.rs:64-70` |
| Fuel | `FuelPhone::{pending, log, sealed, stations}` (driver phone state) | `FuelLog` (hash-chained), `EvidenceBook`, `Vec<StationPlace>`; outcome `FillOutcome{event_record, bundle_records, flags, station_check, duplicate_warning}` | `md-core\src\x_fuel.rs:249-299, 239-246` |
| Consent | `consent_state(actor, store)` | `DeviceConsent{log: ConsentLog, contract: Option<ContractRecord>, terms_accepted: bool}` (reads the actor's OWN chain only: `own_chain` filters `a.device`) | `x_consent.rs:115-135, 102-112` |
| Consent records for owner | `breaches(&[Envelope])`, `withdrawals(&[Envelope])` | `Vec<BreachRecord>`, `Vec<(RecordId, MonitoringWithdrawal)>` | `x_consent.rs:250-268` |
| Exports | `export_for_household` / `export_for_driver` | `Export{json, csv, summary}` | `x_consent.rs:236-247`; `md-consent\src\exports.rs:17-21` |
| Settings / shift rules | `shift_plan_published(.., RuleSet)` writes; `RuleSet{valid_from, mask, segments, grace, zone, week_start, waiting, preset}` (private fields) | | `x_records.rs:191-200`; `md-attendance\src\rules.rs:162-171` |
| Household / driver identity | no read function in md-core or md-ffi (V: md-identity is a dependency only; `Install`/`CommandKind` used) | | `employer.rs:16` |
| Dismiss a flag | no function named or implementing "dismiss" (V: grep `dismiss` in md-core, md-ffi, md-flags src: no hits) | | |

Read-model summary: md-core keeps records in the `HouseholdStore` and `CorrectionIndex` (`session.rs:54-58`); every richer read model (`WorkflowBook`, `PayReplica`, `FuelPhone`, `EmployerData` inputs) is built by the caller from records, and `md-ffi` exports only `Workflow` (a book) and `FuelDesk` as objects.

## 3. Owner commands

Role rule in md-core: `refuse_unless(a, allowed, what)` lets Owner pass and refuses a Driver unless allowed (`x_records.rs:103-105`); `refuse_owner` refuses an Owner (`:108-110`). Each exported writer builds the next record of the actor's chain (seq, prev hash, lamport: `x_records.rs:78-101`), signs via the key store, then `Session::apply` (queues an upload).

| Command | Function | Exported through md-ffi? | Args | Records / signs | path:line |
|---|---|---|---|---|---|
| Post pay entry | `Session::write_pay_transaction(keys, actor_of, times, driver, id, occurred_unix_ms, entries: Vec<FfiPayEntry{account: u8, side: u8 (0 debit,1 credit), minor: i64}>, note)` | yes | | one `PayBookTransaction` record, `user_auth = true` ("Money asks for user authentication"); prechecks the whole book (balanced, no overdraft, new id) | `md-ffi\src\x_pay.rs:32-45`; `md-core\src\x_pay.rs:355-362, 390-405` |
| Post release moves | `post_release(.., driver, source, moves)` | no (core only) | | several `PayBookTransaction` | `x_pay.rs:433-438`; ffi note "stay md-core calls" `md-ffi\src\x_pay.rs:4-5` |
| Confirm flag / deduction | `x_records::flag_closed(a, store, keys, times, &FlagClosed)` | no | `FlagClosed{flag, close}` | `FlagClosed` record, `user_auth = true` ("a flag confirmation") | `x_records.rs:215-224` |
| Raise flag | `flag_raised` | no | `FlagRaised` | record | `x_records.rs:203-212` |
| Evidence package | `evidence_package` | no | `EvidencePackage` | record | `x_records.rs:227-236` |
| Final pay | `final_pay(.., FinalInput)` | no | | `FinalPayRecord{input, pay}`, pay = `settle(&input)`, `user_auth = true` | `x_records.rs:239-249` |
| Confirm deduction domain step | `Flag<Raised>::confirm(by, at)`, `Flag<Confirmed>::deduct(amount)` -> `DeductionEntry{kind, bundle, amount, confirmed_by, confirmed_at}`; `x_pay::confirmed_flag` | no | | not a record by itself | `md-flags\src\engine.rs:271-273, 322-338`; `x_pay.rs:703-706` |
| Approve errand / errand moves | `Workflow::write_errand_transition(session, keys, actor_of, times, errand, state: u8 0 requested..7 cancelled, reason: Option<u8>, at_unix_ms)` | yes | | `ErrandTransition` record; Owner may sign only requested/cancelled (`errand_owner`); replay refuses before signing | `md-ffi\src\x_workflow.rs:131-142`; `md-core\src\x_workflow.rs:428-430, 603-` |
| Publish checklist template | `Workflow::write_template_published(session, keys, actor_of, times, template, title, steps: Vec<FfiTemplateStep{kind: u8 0 check..5 photo, label}>, at_unix_ms)` | yes | | `TemplatePublished` (next version) | `x_workflow.rs:93-103` |
| Materialise instances | `Workflow::materialise(now_unix_ms, leave: Vec<FfiLeaveRange>)` | yes | | no record; returns instance ids | `x_workflow.rs:84-90` |
| Edit shift / rule | `x_records::shift_plan_published(.., RuleSet)` | no | | `ShiftPlanPublished(RuleSet)` record | `x_records.rs:191-200` |
| Edit / create place | `EmployerPlaces::{create, edit}` | no | | in-memory book only, no record | `employer.rs:66-99` |
| Reward budget / reward / goal | `publish_budget`, `post_reward`, `cancel_reward`, `propose_goal` | no | | `BudgetPublished`, `RewardRecord` (+ ledger tx), `GoalProposed` | `x_pay.rs:629, 694, 711, 762` |
| Mark fuel station | `FuelDesk::mark_station(session, keys, actor_of, times, place: FfiFuelStation{place, name, lat_e7, lon_e7, radius_m}, active)` | yes | | `FuelStationMarked` record; refuses a Driver | `md-ffi\src\x_fuel.rs:278-292` |
| Breach record | `breach_record(session, keys, actor_of, times_of, detected_unix_ms, notified_unix_ms)` | yes | | breach notice record (Owner only: `refuse(a, Owner, "a breach record")`) | `x_consent.rs:129-135`; `md-core\src\x_consent.rs:180-183` |
| Consent (owner side) | none: consent writers refuse Owner (`refuse(a, Driver, ...)`) | | | | `md-core\src\x_consent.rs:139, 149, 155, 162` |
| Invite / enrol driver | none in core or ffi | | | server routes `POST /v1/enrol/owner`, `/enrol/driver`, `/households/{h}/invites` | `md-server\src\routes.rs:1840-1846` |
| Approve a new device | `Core::register_device` registers a key only; no approval record builder exported | partial | | | `bindings.rs:152` |
| Call / WhatsApp driver | `employer_call`, `employer_whatsapp_link` | yes | | no record | `bindings.rs:80-92` |

## 4. Local store, keys, server link

Store (V):
- Port: `md_records::ports::Store{append(id, bytes)->Appended, get(id), last_seq(device)}` (implemented at `md-ffi\src\bindings.rs:112-132` and `md-store-sqlite\src\store.rs:39-70`).
- md-ffi's own `Store` object is in memory (`bindings.rs:94-96`). md-ffi has NO dependency on md-store-sqlite (`md-ffi\Cargo.toml:11-21`); md-core has none either (`md-core\Cargo.toml:11-30`). `md-store-sqlite` is only in the workspace table (`Cargo.toml:34`) and its own tests; grep of all `Cargo.toml` and `*.rs` finds no other user.
- `SqliteStore::open(path: &Path)` (`store.rs:34-36`); `records.db` DDL: `records(device BLOB, seq INTEGER, bytes BLOB, PRIMARY KEY(device, seq)) WITHOUT ROWID` and `chain_heads(device BLOB PRIMARY KEY, seq INTEGER, hash BLOB)` (`records_db.rs:10-11`); WAL, `synchronous FULL` (`records_db.rs:14`, `schema.rs:22-23`); schema `user_version` 1 (`schema.rs:7`); `telemetry.db` via `open_telemetry` (`telemetry_db.rs:13`, NORMAL). Bundled SQLite via `rusqlite` (`Cargo.toml:57`). `chain_heads` is created but `SqliteStore` never reads or writes it (V: `store.rs` uses only `records`).
- Encryption at rest: `schema.rs:20` `// TODO(ADR-007 encryption at rest)`.
- Core wrapper: `HouseholdStore<S>` holds the `EventLog` and a `BTreeMap<DeviceId, VerifyingKey>` (`md-core\src\store.rs:24-28`); `check` verifies household, signature, canonical encoding, chain link (`store.rs:49-82`).

Keys (V):
- Core signs only through the `SecureKeyStore` port `{public_key, sign(message, require_user_auth)}` (`md-core\src\ports.rs:163-166`), bridged from `SecureKeyStoreFfi` implemented by the shell (`md-ffi\src\bridge.rs:110-113, 203-213`). Key bytes limit 4096 (`bridge.rs:17`).
- Impls in the repo are test fakes only: `FakeSecureKeyStore` (`md-core\src\testkit.rs:84`, feature `testkit`, `md-core\Cargo.toml:8-9`), `md-identity\src\testkit.rs:18`, and per-test `Keys` structs backed by `p256::ecdsa::SigningKey` (e.g. `md-ffi\tests\it\x_core_workflow.rs:45-55`, `md-server\tests\it\x_core_pay.rs:129`). No `SecureKeyStore` impl exists for Windows/Linux/Android/iOS in non-test code (V: grep `impl .*SecureKeyStore.* for` over `crates`: all hits are bridge or testkit or tests).

Server link (V):
- md-core and md-ffi make no network call. `NetTransport{send(&[u8]) -> Vec<u8>}` exists as a port (`md-core\src\ports.rs:172-175`) and a bridge (`md-ffi\src\bridge.rs:221-226`, response cap 16 MiB `:15`), but no md-core/md-ffi source calls `.send(` (V: grep of `md-core\src`, `md-ffi\src`, `md-sync\src` outside testkit and bridge: no hits; `FakeNetTransport` only in testkit). No HTTP client and no server URL in md-core, md-ffi or md-sync (grep `https?://|server_url|base_url`: no hits). `reqwest` is used by `md-server`, `md-push`, `md-archive` only (`Cargo.toml:67`; their `Cargo.toml`).
- Upload path in the core: `Session::apply` queues `Effect::Upload{id, bytes, queued_at}` (`md-core\src\session.rs:98-108`; `effects.rs`), md-ffi turns it into `FfiUpload` (`bindings.rs:251-261`). The upload wire form is in `md-wire`: `UploadRequest{device_id: String, first_seq: u64, records: Vec<String>, seen_head: Option<TreeHeadDto>}` (`md-wire\src\dto.rs:116-122`), `codec::upload_to_wire` / `upload_from_wire` (`md-wire\src\codec.rs:213, 233`); md-core and md-ffi do not depend on md-wire (`Cargo.toml` of both).
- Download path in the core: `Session::pull(cursor: Cursor, page: Page) -> Result<Cursor>` verifies each item (signature, chain) and applies as one transaction (`session.rs:112-127`); `md_sync::cursor::{Cursor, Page{items: Vec<PulledItem{id, bytes}>, next: u64}}`, 500 items, 64 KiB per item (`md-sync\src\cursor.rs:8-9, 32-39, 52-74`). Not exported by md-ffi. md-ffi pull for workflow only: `Workflow::merge` (`x_workflow.rs:75`).
- Other client pieces in md-sync: `Upload{id, payload}` encode/decode with a 64 KiB cap, `Outbox<K>`, `PhotoUpload`, `VersionVector`, `backoff_ms` (`md-sync\src\message.rs:9-83`, `retry.rs:6`, `version_vector.rs`). None exported through md-ffi.
- Server routes a phone would call (for reference, `md-server\src\routes.rs`): `POST/GET /v1/households/{h}/records` (`:1110`), `GET tree-head`, `sync-status`, `POST chunks`, `GET outbox`, `POST outbox/ack`, `PUT /v1/devices/{d}/push-token`, `DELETE /v1/devices/{d}`, `GET /v1/fuel-prices`, `POST/GET media`, `GET cars/{c}/fix` (`:1111-1121`), `GET pay-book` (`:1124`, handler `md-server\src\x_pay.rs`), `GET fuel-stations` (`:1126`), `GET workflow` (`:1127`), `GET /v1/min-version` (`:1133`), live: `POST fix|duty|find|find/close`, `GET live` (WebSocket) (`:1245-1249`), enrol/auth (`:1840-1846`), `GET consent-flags`, `exports/driver`, `exports/household`, `breaches` (`md-server\src\x_consent.rs:114-117`). Server config is by environment (`MD_DATABASE_URL`, `MD_LISTEN_ADDR`, etc., `routes.rs:3791-3795`); there is no client-side server URL setting in the core.

## 5. Targets

- Host build: md-ffi is a workspace member (`Cargo.toml:3` `members = ["crates/*"]`), pinned toolchain `1.100.0` (`rust-toolchain.toml`), no target-specific config (`.cargo\config.toml` holds `[term]` only). Its tests run on the host (`md-ffi\tests\it\*.rs` use `md_ffi::bindings::*` directly). Whether `cargo build -p md-ffi --target x86_64-pc-windows-msvc` succeeds was not run (no cargo, per brief). `rusqlite` is `bundled`, `p256` with `getrandom` and `std` (`Cargo.toml:48, 57`).
- Android/iOS: `crate-type` includes `cdylib` and `staticlib` for the uniffi scaffolding (`md-ffi\Cargo.toml:9`); the Android rows `md-face-litert` exists as a crate; `UNSAFE_ALLOWED = ["md-ffi", "md-store-sqlite", "md-face-litert"]` (`xtask\src\workspace.rs:44`).
- wasm32: no `cfg(target_arch = "wasm32")` and no `wasm-bindgen` use anywhere in `crates\` source or manifests (V: grep `wasm32|wasm_bindgen|wasm-bindgen` over `*.rs`, `*.toml`, `*.json`, `*.mjs` outside archive/docs/.harness/target: only test strings). The wasm mentions are a dependency-graph tripwire: `md-core\tests\it\c_ports.rs:196-215` (`reachable_from_md_core`, `WASM_ONLY = ["js-sys","wasm-bindgen","wasm-bindgen-futures","web-sys"]`) and its synthetic-lock tests `md-core\tests\it\x_ports_wasm.rs:16, 33`. The comment says these crates "are never built for our host or Android targets" (`c_ports.rs:196`). md-core uses `uniffi` nowhere; md-ffi depends on `uniffi = "0.33"` with `macro-scaffolding` (`Cargo.toml:79`, `md-ffi\Cargo.toml:21`).
- Bindings generation: no `uniffi-bindgen` binary, no `uniffi.toml`, no `.udl`, no `[[bin]]` in md-ffi (V: `md-ffi\Cargo.toml` read in full; `find` for `*.udl`/`uniffi.toml`: none). Proc-macro (library mode) only (`lib.rs:17`). No generated Kotlin/Swift exists in the repo (find of `*.kt`, `*.swift` not run; `P42b-backend-surface.md` records none).
- CLI / demo binaries: only `md-server\src\main.rs` and `xtask\src\main.rs` (V: `find crates -name main.rs`). No phone-simulating CLI or demo binary.
- Host test harnesses that act as a phone (V, file-level):
  - `md-ffi\tests\it\ffi.rs` (ffi_inv_001..006), `x_core_consent.rs` (`core_consent_ffi`, `:66`), `x_core_records.rs` (`core_records_inv_005`, `:72`), `x_core_workflow.rs` (`core_workflow_inv_005`, `:74`): drive `Core`/`Session`/`Workflow` through the FFI types with a `Keys` stub implementing `SecureKeyStoreFfi`.
  - Phones against the real axum router in process (in-memory, no socket needed): `md-server\tests\it\x_core_pay.rs` (header: "written by md-core's own functions ... uploaded with `UploadRequest` to the running router and read back through its routes", `:1-3`; `core_pay_inv_001..006`), `x_core_workflow.rs`, `x_core_consent.rs`, `x_core_fuel.rs`, `x_core_location.rs`, `x_record_kinds_2.rs`, `x_server_evidence.rs`, `x_server_evidence_2.rs`. Each has a `Keys` impl of `SecureKeyStore` (e.g. `x_core_pay.rs:129`) and driver/owner tokens (`T_OWNER_A`, `T_DRIVER_B`, `x_core_pay.rs:356-445`). Postgres variants `core_*_pg` need a database.
  - md-core own tests: `md-core\tests\it\core_session.rs`, `core_driver.rs`, `core_employer.rs`, `x_core_records.rs`, `c_ports.rs`.
  - md-store-sqlite: `tests\it\store_sqlite.rs`.
  - No test drives an owner phone AND a driver phone through md-ffi against the server over HTTP; the server tests use md-core directly, the ffi tests have no server.

## 6. Gaps seen in code (owner paths)

- `todo!()`, `unimplemented!()`: none in `md-core\src`, `md-ffi\src`, `md-store-sqlite\src`, `md-sync\src` (V: grep, no matches).
- `TODO(ADR-007 encryption at rest)` at `md-store-sqlite\src\schema.rs:20`.
- `shortcut:` markers: `md-store-sqlite\src\schema.rs:29` (only schema version 1, no migrations); `md-core\src\x_records.rs:70` (unknown duty accuracy written as 65 535 m); `md-core\src\x_workflow.rs:246` (instance id derivation); `md-core\src\x_consent.rs:101, 215` (full chain read per call; age check on the UTC date); `md-core\tests\it\c_ports.rs:196`.
- Stub-like: md-ffi `Store` is an in-memory map, "the SQLite adapter ... replaces it in the shell build" (`bindings.rs:94`); the SQLite adapter is not wired into md-ffi or md-core.
- md-ffi `x_pay.rs:4-5`: "The other pay actions take domain structs (`Statement`, `PayInput`) that have no flat form here yet; they stay md-core calls." So pay run, release, statement answer, rewards, goals are not exported.
- Not exported through md-ffi although present in md-core: all owner reads (section 2), flag raise/confirm/close (`x_records.rs:203-236`), shift plan (`:191`), final pay (`:239`), reward and goal writers (`x_pay.rs:629-776`), `Session::pull` (`session.rs:112`), `consent_state`, `EmployerPlaces`.
- Absent in core and ffi: invite/enrol/sign-up/recovery calls, flag "dismiss", any server client (HTTP), key-store implementation for a real device, view-state/query layer, change notification to the UI (pull-style only; `take_uploads` polled).
- `md-ffi\tests\it\surface.snap` and the `SRC` list at `tests\it\ffi.rs:10-16` omit `x_consent.rs`, `x_fuel.rs`, `x_pay.rs`, `x_workflow.rs` (section 1g).
- `chain_heads` table created but unused by `SqliteStore` (`records_db.rs:11` vs `store.rs`).

## 7. Claims of `.harness\units\P42b-backend-surface.md` checked

| P42b claim | Result |
|---|---|
| A1: md-ffi has 3 src files plus errors.rs; lib.rs only declares modules (P42b:10) | changed: now 9 src files (`bindings, bridge, errors, x_consent, x_fuel, x_location, x_pay, x_workflow` + `lib.rs`); `lib.rs:8-17` |
| A1: 13 callable entries; "The only records the FFI can WRITE are duty-started" (P42b:36) | changed: writers added in x_location (5), x_consent (7 writing/check fns), x_fuel (`record_fill`, `mark_station`), x_pay (1), x_workflow (5); see section 1 |
| A1: no `handle(command)`, `query(view-id)`, `ingest(batch)` (P42b:38) | holds (section 0) |
| A1: no function returns a screen's view state (P42b:38) | holds |
| A1: `Store` in memory (P42b:21) | holds `bindings.rs:94-96` |
| A1: `Session::replay` returns only a count (P42b:110) | holds `bindings.rs:290` |
| A2: FfiActor, FfiTimes, FfiUpload etc. field lists | holds `bindings.rs:176-233`; new records added (`FfiPayEntry`, `FfiFuelFill`, ...) |
| A2: "no `uniffi::Record` outside the list above (surface.snap complete listing)" (P42b:54) | changed: records/objects in x_consent/x_fuel/x_pay/x_workflow are outside the snapshot |
| A2: twelve foreign traits | holds `bridge.rs:97-146` |
| A3: routes list (min-version, enrol, records, tree-head, sync-status, chunks, outbox, push-token, devices, fuel-prices, media, cars fix, waivers, anchors, live) | holds (`routes.rs:1110-1133, 1245-1249, 1840-1846`) |
| A3: evidence/flag data reaches the owner only through the records pull; no routes in `flags`/`evidence` modules (P42b:74) | changed in part: new owner-readable routes `pay-book`, `fuel-stations`, `workflow` (`routes.rs:1124-1127`) and `consent-flags`, `exports/*`, `breaches` (`x_consent.rs:114-117`); flags/evidence routes not re-checked |
| A4: no callbacks/listeners/event streams to the UI; take_uploads polled | holds |
| C: md-ffi has no `[[bin]]`; no uniffi-bindgen binary or generated binding | holds (`md-ffi\Cargo.toml`) |
| B1/B2 coverage table (OW-xx/DR-xx "none") | changed: OW-41 (pay entry, partly), OW-13/OW-40 (templates, errands), OW-35 (station mark), OW-19/OW-55 (consent mirror: breach record only), DR-04, DR-12, DR-13, DR-16, DR-19-21 area now have an FFI writer; reads still none |
| Cargo/rustc versions "1.100.0" (P42b:213) | holds `rust-toolchain.toml` (channel 1.100.0); not run |

DONE 2026-12-08 22:29
