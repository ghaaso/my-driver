# P45c backend facts (read, Sonnet). All verified-in-code on branch `work`. Paths relative to repo root; crates under `crates\`.

## A. md-owner pattern

File layout `crates\md-owner\src` (wc -l):
- `lib.rs` 164: K1/K2 entry points, VIEW_IDS, COMMAND_NAMES, CmdResult. `lib.rs:164 — pub mod cycle;` (declared after the code)
- `replica.rs` 465: `Replica`, `CommandCtx`, `from_records`.
- `cycle.rs` 322: after_sync / after_handle (signs and uploads command writes).
- `views\day.rs` 439, `views\home.rs` 409, `views\money.rs` 363.
- `commands\day.rs` 226, `commands\home.rs` 222, `commands\money.rs` 145.
- Tests `crates\md-owner\tests\it\`: int_owner_core.rs 500, int_skel.rs 103, int_views_day.rs 388, int_views_money.rs 290, main.rs 6.

K1 and K2:
- `lib.rs:138 — pub fn query(view: &str, params: &Value, replica: &Replica) -> Option<Value>`; `None` for an id outside the list (host answers 404 `unknown_view`, `lib.rs:136-137`); chain `lib.rs:142-145 — views::home::query(...).or_else(|| views::day::query(...)).or_else(|| views::money::query(...)).or_else(|| Some(json!({ "notBuilt": true })))`.
- `lib.rs:150 — pub fn handle(cmd: &str, args: &Value, replica: &Replica, ctx: &mut CommandCtx) -> Option<CmdResult>`; chain `lib.rs:154-157` same pattern, fallback `CmdResult::not_built()`.
- Answer shape K2: `lib.rs:95 — {"ok":bool,"error"?:string,"effects":[viewId...],"id"?:string}`; `CmdResult` at `lib.rs:97-103` (ok, error, effects, id); helpers `ok()` 106, `refused()` 110, `with_id()` 119, `to_json()` 124.
- Closed lists: `lib.rs:25 — pub const VIEW_IDS: [&str; 34]`, `lib.rs:63 — pub const COMMAND_NAMES: [&str; 29]` (owner ids only: "home", "day", "trip"...; commands "sign_up", "invite_driver", "request_errand"...). Any query/handle for an id not in these arrays returns `None` (`lib.rs:139`, `lib.rs:151`).
- Command name in a command object: `lib.rs:161-163 — fn command_name`, keys `cmd`, `type`, `name`, `command`.

Registration, one example each:
- View: `views\day.rs:30-39 — pub fn query(view, params, replica) -> Option<Value> { match view { "day" => Some(day_view(replica, params)), "month" => ..., "trip" => ..., "checklist-run" => ..., "errand" => ..., _ => None } }`. Module declared at `lib.rs:8-12`.
- Command: `commands\day.rs:38-47 — pub fn handle(cmd, args, replica, ctx) -> Option<CmdResult> { let outcome = match cmd { "request_errand" => request_errand(args, ctx), "cancel_errand" => cancel_errand(args, replica, ctx), "save_checklist" => ..., "save_shift" => ..., _ => return None }; Some(outcome.unwrap_or_else(|refusal| CmdResult::refused(&refusal.to_string()))) }`. Module declared `lib.rs:14-18`.
- Command contract: `commands\day.rs:3-6 — A command does not touch the replica: it checks its fields, appends the record write it asks the host to apply to ctx.writes (JSON, kind first) and answers with the views its write changes`; error codes `missing_field:<name>`, `bad_field:<name>`, `unknown_field:<name>` (`commands\day.rs:5-6`).
- Home commands are gated: `commands\home.rs:34-36 — if !replica.built { return None; }`; only `confirm_deduction` and `dismiss_flag` handled there (`home.rs:38-39`).
- NOT implemented in md-owner: `invite_driver` and `sign_up` appear only in COMMAND_NAMES (`lib.rs:64-65`); grep of `commands\*.rs` finds no handler, so they answer `not_built`.

`Replica` and `CommandCtx`:
- `replica.rs:100-101 — #[derive(Default)] pub struct Replica` fields (`replica.rs:102-135`): rules (RuleBook), sessions, trips, off (leave/holidays by date), pay (Option<PayReplica>), workflow (Option<WorkflowBook>), built, now_ms, household, owner, driver ("the first other device that wrote a record", 119-120), last_driver_record_ms, shift_plan_published, flags, pending_raises, notes, chain_ok, proposals.
- Builder: `replica.rs:253 — pub fn from_records(owner: DeviceId, household: HouseholdId, records: &[Vec<u8>], now: Timestamp) -> Result<Self, ReplicaError>`. Header `replica.rs:7-8`: owner-only kinds "are read only from the owner's own device, and duty records only from other devices".
- `replica.rs:139-144 — pub struct CommandCtx { pub now_ms: i64, pub writes: Vec<Value> }` ("Record writes the command requests, as JSON, in order").

`cycle.rs`:
- `cycle.rs:5-10`: `after_sync` writes every `Replica::pending_raises` entry as a `FlagRaised` record; `after_handle` signs and uploads every write on `CommandCtx::writes`: `pay_transaction`, `flag_closed`, `shift_plan_published`, `errand_transition`, `template_published`.
- `cycle.rs:63-74 — pub trait CycleDevice { device_id, household, own_records, append_record, upload }`; `cycle.rs:157 — pub fn after_sync<D: CycleDevice, K: SecureKeyStore>(dev, keys, register, replica, now_ms)`; `cycle.rs:170 — pub fn after_handle<...>(dev, keys, register, replica, ctx: &CommandCtx)`; `cycle.rs:55 CycleReport {written, uploaded}`.
- `cycle.rs:12-13`: "md-owner has no P-256 dependency, md-ffi has" (register fn passed in). Owner-only write kinds only; no driver write kinds in the cycle.

Driver-side domain logic a driver command would call (crate, fn, path:line):
- Duty start/end: md-attendance `DutySession::start` `md-attendance\src\duty.rs:109`, `::stop` `duty.rs:124`, `check_cap` `duty.rs:186`; md-core `live_tap` `md-core\src\driver.rs:39`, `start_sampler` `driver.rs:74`, `duty_badge` `driver.rs:92`; records `md-core\src\x_records.rs:130 duty_started_kind`, `:143 build_duty_started`, `:155 duty_started`, `:167 duty_ended`; consent gate `md-core\src\x_consent.rs:187 check_duty_start`, `:194 build_duty_started_checked`. FFI today: `md-ffi\src\bindings.rs:268 Session::write_duty_started`.
- Trip: md-attendance `TripAuthority::start` `md-attendance\src\trips.rs:129`, `finish` `:173`, `add_waypoint` `:105`, `add_waiting` `:109`, `set_passengers` `:114`, `set_purpose` `:118`; harsh event record `md-core\src\x_location.rs:330 harsh_driving`.
- Errand/workflow/checklist: md-workflow (files `md-workflow\src\errands.rs, instances.rs, templates.rs, transitions.rs`); md-core `x_workflow.rs:528 build_instance_answer`, `:543 instance_answer`, `:568 build_instance_finished`, `:581 instance_finished`, `:603 build_errand_transition`, `:618 errand_transition`, `WorkflowBook` `:233` (`merge` `:372`, `ingest` `:381`, `materialise` `:390`, `errand_state` `:278`).
- Fuel/odometer: md-core `x_fuel.rs:313 FuelPhone::plan_fill`, `:396 commit`, `:407 record_fill`, `:207 gps_distance`; md-fuel `odometer.rs:63 OdometerHistory::record`, `:105 compare_with_gps`. FFI today: `md-ffi\src\x_fuel.rs` (293 lines).
- Face check: md-core `x_records.rs:179 face_check_result`; md-face `flow.rs:69 Enrolment::start`.
- Emergency: md-core `x_location.rs:350 pub fn emergency(... kind: EmergencyKind, latest: Option<&Fix>)` (enum `x_location.rs:342`).
- Pay notices/answers: md-core `x_pay.rs:462 answer_statement`, `:723/:732 DailyFigure/daily_figure`, `:779 balances`; driver notice `md-core\src\driver.rs:252 daily_notice`.
- Advance: md-ledger `advances.rs:111 Advances::request` (also `approve` 139, `reject` 152); no md-core wrapper found in `md-core\src` by grep.
- Expense: no expense write fn found; md-ledger `book.rs:127 Expense`, `:135 ReimbursedExpense`, `:144 ExpenseFloat(DriverRef)` (account kinds only).
- Goals/rewards: md-core `x_pay.rs:762 propose_goal`, `:770 accept_goal`, `:668 plan_reward`; md-rewards `goals.rs:117 goals()`.
- Leave: md-attendance `leave.rs:51 request`, `:70 approve`, `:74 decline`, `:83 is_leave_day`.
- Consent: md-core `x_consent.rs:121 consent_state`, `:138 build_consent`, `:171 withdraw_monitoring`, `:226 join_request`; FFI `md-ffi\src\x_consent.rs`.
- Export: md-core `x_consent.rs:236 export_for_driver`, `:245 export_for_household`; server routes `md-server\src\x_consent.rs:74,82`.
- Driver app glue: md-core `driver.rs` (254 lines): `Onboarding` `:111`, `battery_prompt` `:174`, `navigate_intent` `:190`, `driver_rules` `:233`.

## B. md-ffi

Files `crates\md-ffi\src` (wc -l): bindings.rs 312, bridge.rs 299, errors.rs 85, lib.rs 18, x_app.rs 486, x_consent.rs 162, x_fuel.rs 293, x_location.rs 145, x_pay.rs 46, x_workflow.rs 156.
- `lib.rs:8-18` mod list: `bindings, bridge, errors, x_consent, x_fuel, x_location, x_pay, x_workflow`, then `uniffi::setup_scaffolding!();` (`lib.rs:16`), then `pub mod x_app;` (`lib.rs:18`, after the macro).
- `x_app.rs:216 — pub struct OwnerApp`; exported impl `x_app.rs:370-426`: `new(net, keys, data_dir)` 374, `sign_up(passkey)` 384, `invite()` 402 ("A new driver invite code (`mdinv1.<household>.<code>`, the text of the QR code)", calls `lock(&self.device).invite()`), `query(view_id, params_json) -> String` 408, `handle(command_json) -> String` 414, `sync() -> String` 420.
- `x_app.rs:429-430 — pub struct DriverApp { device: Mutex<Dev> }` (no replica field). Exported impl `x_app.rs:434-486`:
  - `new(net, keys, data_dir)` 438 ("A folder that holds an owner's device is refused", 436; `open_device(..., Role::Driver)`).
  - `enrol(code: String) -> Result<String, FfiError>` 443: calls `device.enrol_driver(&code)` and returns household hex.
  - `query` 453: `x_app.rs:454 — if view_id.len() > MAX_VIEW_ID_BYTES || !md_owner::VIEW_IDS.contains(&view_id.as_str()) { UNKNOWN_VIEW }`, else `BAD_PARAMS` for non-JSON params, else `NOT_BUILT_VIEW`. Doc `x_app.rs:452 — K1 for the driver: nothing is built yet.` It uses the OWNER's 34 view ids.
  - `handle` 466: any parsed command name answers `CmdResult::not_built().to_json()`; unparsable gives `refused("bad_command")`.
  - `sync` 474: if no household returns `{"ok":false,"error":"auth_needed"}`, else `device.upload()` and `{"ok":true,"uploaded":n,"pulled":0,"notices":0}`. Never pulls.
  - Struct doc `x_app.rs:426-428 — The driver's phone. The driver's screens are not designed yet: every view answers notBuilt and every command not_built; enrolment and the upload of the driver's own records work.`
- Threads/locks: `x_app.rs:8-11` two locks `device` then `replica` (OwnerApp); DriverApp has `device` only.
- Surface snapshot: `crates\md-ffi\tests\it\surface.snap` (83 lines); test `ffi.rs:79 — assert_eq!(got, include_str!("surface.snap"), "the binding surface changed: review it, then update tests/it/surface.snap")`. The scan (`ffi.rs:55-76`) keeps lines marked `#[uniffi::export...]`/`#[derive(...uniffi::...)]` and, in exported impls, every `    pub fn ` line, per file. Grep of surface.snap for `DriverApp|OwnerApp` finds nothing in the first 30 lines read and in tests/it grep; so whether x_app.rs is scanned is not established (the scanned file list is set before `ffi.rs:55`, not read). Any new exported `pub fn` or `uniffi::Object` in a scanned file changes the snapshot.
- Tests `crates\md-ffi\tests\it\`: ffi.rs 180, int_ffi_app.rs 604, main.rs 6, surface.snap 83, x_android_lib.rs 301, x_core_consent.rs 98, x_core_records.rs 126, x_core_workflow.rs 128.
- `main.rs` mod lines: `mod ffi; mod x_core_consent; mod x_core_records; mod x_core_workflow; mod int_ffi_app; mod x_android_lib;` (6 lines, not sorted: the last two appended).
- DriverApp tests in `int_ffi_app.rs`: helper `driver_app` `:325`, doc `:357 — The driver's screens do not exist yet, so the test is the driver's writer`, `int_ffi_app_002` `:450 — a DriverApp enrols with that code (once), refuses a wrong one, and sync uploads the driver's own record`; `:433` and `:603` refuse a driver folder/owner folder mixups.
- Fake server in that test: `int_ffi_app.rs:204 — let wanted = s.invite.as_ref().map(|code| format!("mdinv1.{}.{code}", household_hex()));` (single invite, `invite_used`).

## C. md-client (`crates\md-client\src`: device.rs 590, envelope.rs 118, error.rs 27, folder.rs 197, lib.rs 15, scenario.rs 155)
- `device.rs:76 — pub struct Device<T: NetTransport, K: SecureKeyStore>`; `open(folder, transport, keys)` `:161`.
- `enrol_driver`: `device.rs:363 — pub fn enrol_driver(&mut self, invite_code: &str) -> Result<(), ClientError>`. Refuses if already enrolled (`:364`), code over `MAX_INVITE_CHARS` (`:367`), parses with `parse_qr` (`:370`), POSTs `/v1/enrol/driver` with `EnrolDriverRequest { device_id, device_public_key, invite_code: invite_code.to_owned(), attestation: None }` (`:371-382`), then rejects an answer whose household differs from the one the invite names (`:376-380`, `got != invited`).
- `enrol_owner` `:346`, `begin_owner_enrolment` `:306`.
- `append_record(&self, bytes) -> Result<RecordId>` `:392` (adds a signed record of the device's own chain to `records.db`).
- `upload(&mut self) -> Result<usize>` `:407`.
- `pull` `:448`: `device.rs:445 — Pulls the other devices' records after the stored cursor (owner only)`; `:450-452 — if role != Role::Owner { return Err(ClientError::Refused("only the owner pulls the household's records")) }`. A driver cannot pull via this fn.
- `outbox(&mut self) -> Result<Vec<Notice>>` `:528`: GET `/v1/households/{h}/outbox` with access token (`:530`), then POST `.../outbox/ack` (`:544`); no role check seen in the lines read.
- `invite(&mut self) -> Result<String>` `:550`: owner only (`:552-553`), POST `/v1/households/{household}/invites` body `{}`, returns `answer.qr_payload` (`mdinv1.<household>.<code>`); checks it names this household.
- `get_json` `:577`, `post_json` `:584`; `known_devices` `:502`, `records_of(device)` `:512`.
- Local store: yes. `device.rs:174 records_path()`, `folder.rs:22 — pub const RECORDS_FILE: &str = "records.db"`; `folder.rs:3 — records.db (the records themselves) is opened by Device through md-store-sqlite`; the driver's device holds its own chain there plus `FolderState` (tokens, ids, cursor) saved by `folder.rs:156`. It is a record log, not a read model; there is no driver `Replica` type in the repo (grep: `Replica` is md-owner's, `replica.rs:101`).

## D. Invite
Routes (all in `crates\md-server\src\routes.rs`, module `signin`, header `:1403`):
- Create: `routes.rs:1891 — .route("/v1/households/{household_id}/invites", post(create_invite))`; handler `routes.rs:1867 — async fn create_invite(State(cx), Extension(caller), Path(h))`: `owner_household(&caller, &h)?` (`:1868`), `random_code()` (`:1870`), `Invite::issue`, stores only the hash (`tx_put_invite`, `:1875`), answers `InviteResponse { code, qr_payload, expires_in_s: INVITE_TTL_S }` (`:1878`). Doc `:1866 — the household owner makes the one live invite (an older one stops working)`. Layers: idempotency key, `resolve_caller`, `require_bearer` (`:1892-1894`).
- Redeem: `routes.rs:1886 — .route("/v1/enrol/driver", post(enrol_driver))` (open route, idempotency layer only, no bearer); handler `routes.rs:1776 async fn enrol_driver`.
- Household is NOT looked up from the code; it is inside the typed text: `routes.rs:1781-1782 — // The invite code is the text of the QR (it names the household); a bare code cannot say which household it is for. let (household, code) = parse_qr(&req.invite_code).map_err(|_| INVITE_REFUSED)?;`. Then `tx_invite(tx, household)` (`:1793`) reads the household's single row.
- Storage: `md-store-pg\src\rls.rs:143-148 — md_invites ... household_id uuid NOT NULL PRIMARY KEY, code_hash bytea ... created_ms bigint, wrong_tries integer NOT NULL DEFAULT 0, used boolean NOT NULL DEFAULT false` (tenant table under row level security; migration 1011). `store.rs:471 tx_put_invite` (upsert on household_id, resets wrong_tries and used), `store.rs:483 tx_invite(tx, household)` selects `WHERE household_id = $1`, `store.rs:494 tx_invite_wrong`, `tx_invite_spend`. There is no index or query on `code_hash`; a lookup by code alone across households does not exist.
- Today a driver with only the typed code cannot reach a household: `parse_qr` (`md-identity\src\invite.rs:93-96`) requires exactly four parts `mdinv1` `.` 32 hex `.` code, else `InviteError::BadQr` and the server answers 403 `invite-refused` (`routes.rs:1458`); the client refuses first (`device.rs:370`).
- Format and limits (`crates\md-identity\src\invite.rs`): `:11 — const QR_PREFIX: &str = "mdinv1"`; `:68-69 — qr_payload: format!("{QR_PREFIX}.{:032x}.{}", household.as_u128(), self.code)`; `:7-8 MIN_CODE_LEN = 8, MAX_CODE_LEN = 64` (ASCII alphanumerics, `:30`); `:9 — VALIDITY: Minutes = Minutes::new(10)`; `:10 — MAX_WRONG_TRIES: u8 = 5`; `redeem` `:73-90`: checks used, locked (`wrong_tries >= 5`), expired, then constant-time compare; single use (`self.used = true`). Server code generated: `routes.rs:1625-1629 random_code`: 10 bytes mapped through `CODE_ALPHABET` (`:1454 — b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789"`, 32 symbols) = 10 characters. `routes.rs:1452 — const INVITE_TTL_S: u32 = 600`.
- Server enrol flow `routes.rs:1790-1810`: wrong code spends a try and commits (`tx_invite_wrong`, `:1797-1799`), all other failures answer `INVITE_REFUSED` (403, `:1458`), duplicate device id 409 `DEVICE_EXISTS` (`:1459`), then `tx_enrol_device(... "driver" ...)`, `tx_invite_spend`, tokens.
- Client signatures: `md-client\src\device.rs:363 enrol_driver(&mut self, invite_code: &str)`; `:550 invite(&mut self) -> Result<String, ClientError>`; FFI `x_app.rs:443 DriverApp::enrol(code: String) -> Result<String, FfiError>`, `x_app.rs:402 OwnerApp::invite()`.
- md-owner view/command that returns the code: none. `lib.rs:65 "invite_driver"` is a name only (no handler, `commands\*.rs` grep empty). The view `home` has a setup step `"invite"` (`views\home.rs:271, 276, 290 "Show the code to your driver. It works for 10 minutes.", 306 ("setup-invite", json!({}))`), whose state is `done` when `joined` (`:327`). The code itself is obtained through `OwnerApp::invite()` (FFI), not through K1/K2.

## E. 403 vs 404
ADR-007 D6: `docs\architecture\adr\ADR-007-identity-keys.md:156 — **D6. Roles and household isolation**`; `:164 — The server enforces on every request, deny by default, as close to the data as possible: query-level filtering by the caller's household ids, object-level checks against IDOR, and 404 (not 403) for cross-household access (#12). Client-side checks are for display only.` Also `:222 — IDK-13 | Household tenancy, roles, deny by default, 404 across households | PRV-001, PRV-002`; `:188 P-1 ... Households stay isolated from each other. Confirms D6.`

md-server FORBIDDEN sites (`crates\md-server\src\`):
- Definition `routes.rs:742 — const FORBIDDEN: ApiError = ApiError(StatusCode::FORBIDDEN, "forbidden", "Not allowed for this caller")`.
- CROSS-HOUSEHOLD (path household differs from caller's):
  - `routes.rs:773-777 — fn own_household(caller, hex): if household == caller.household { Ok(household) } else { Err(FORBIDDEN) }` (the central one; 24 uses of `own_household`/`owner_household` in routes.rs, e.g. `chunks` `:982`, `driver_household` `:1264`, `find_open` `:1303`, `create_invite` `:1868`, `member` `:3623`).
  - `routes.rs:780-783 owner_household` (own household, then role Owner else FORBIDDEN; role part is not cross-household).
  - `routes.rs:760 — LogError::WrongHousehold => FORBIDDEN` (a record belonging to another household in an upload).
  - `routes.rs:793-796 waive` (`caller.household != household || caller.role != Role::Owner`).
  - `x_consent.rs:35-37 — if household == caller.household && caller.role == role { Ok(household) } else { Err(refused()) }`, `refused()` = 403 (`x_consent.rs:30-32`).
  - `x_fuel.rs:121-122 — if household != caller.household { return Ok(problem(StatusCode::FORBIDDEN, ...)) }` (`stations`).
  - `x_pay.rs:110-111 — if household != caller.household || !matches!(caller.role, Role::Owner | Role::Driver) { ... FORBIDDEN }` (`pay_book`).
  - `x_workflow.rs:177-178 — if household != caller.household { return problem(StatusCode::FORBIDDEN, ...) }` (`workflow`).
- NOT cross-household (role/own-device 403s): `routes.rs:905` (upload device is not caller's), `:907` (no device key), `:984` (chunks: role not Driver), `:988` (chunk device id), `:1018` (push token for another device), `:1031` (revoke_device not owner), `:1043` (no key), `:1265` (driver_household role), `:1305` (`start_find` refused), `:3624` (delegate refused), `x_workflow.rs:201` (role other than Owner/Driver), `signin` invite refusals `:1458`.
- Note `x_location.rs` has no own FORBIDDEN grep hit; it relies on routes.rs helpers. Existing 404: `routes.rs` imports `NOT_FOUND` (`:1174`, `:3202`); unmatched own-household objects answer 404 (see media test below).

Tests asserting 403 on cross-household (`crates\md-server\tests\it\`):
- `server_api.rs:250-257 a_driver_and_another_household_are_refused`: tokens `[T_DRIVER_A, T_OWNER_B]` on household A `records`, `tree-head`, `sync-status`, `cars/ca/fix` expect FORBIDDEN (`:257`); `:262-263` chunks with `T_OWNER_A` and `T_OWNER_B` FORBIDDEN; `:267-272`, `:294`, `:301` others.
- `x_server_media.rs:252-253 — assert_eq!(s.read(T_OWNER_B, A, &id).await, (StatusCode::FORBIDDEN, None)); assert_eq!(s.read(T_OWNER_B, B, &id).await, (StatusCode::NOT_FOUND, None))` (comment `:251` "refused on A's path, and absent on its own path"); `:257` upload as owner B on A FORBIDDEN.
- `x_server_relay.rs:262-264` (`T_OWNER_B` find, fix, open on A: FORBIDDEN).
- `x_core_pay.rs:355-357` (`T_DRIVER_B` pay-book of A: FORBIDDEN), `x_core_workflow.rs:530-534 core_workflow_other_household_refused` (`T_OTHER_B`), `x_server_archive.rs:183-185` (`T_DRIVER_B` chunk on A), `x_server_signin.rs:410-411` (owner of another household POST invites on A: FORBIDDEN).
- Role (not household) 403 tests: `x_core_consent.rs:357, 438-439, 483`, `x_core_location.rs:427`, `x_server_idem.rs:198-199` (`g.t_owner` is another household's owner on a waiver path, line 199), `x_server_harden.rs:224, 347-373`, `x_server_signin.rs:297`.
- Enrol-driver 403s (invite): `x_server_signin.rs:300-318, 404`.
- No test file asserts 404 for a cross-household path except `x_server_media.rs:253` (its own path).

## F. Test harnesses and crate count
`main.rs` files under `crates\*\tests\it\` (33): md-archive, md-attendance, md-client, md-consent, md-core, md-face, md-ffi, md-flags, md-fuel, md-identity, md-integrity, md-ledger, md-location, md-mapbuild, md-maps, md-notify, md-owner-host, md-owner, md-push, md-records, md-relay, md-rewards, md-sensing, md-server, md-storage, md-store-pg, md-store-sqlite, md-sync, md-traffic, md-types, md-wire, md-workflow, xtask.
- The four named: `md-owner\tests\it\main.rs` mods `int_owner_core, int_skel, int_views_day, int_views_money` (sorted, "written by md-x-int-skel, edited by no other unit", `main.rs:1`); `md-ffi\tests\it\main.rs` (B above); `md-server\tests\it\main.rs` (40 lines, "one `mod` line per test file, sorted", alphabetical, `x_ops_scripts` and `x_server_metrics` carry `#[cfg(unix)]`); `md-client\tests\it\main.rs` mod `int_client` only; `md-owner-host\tests\it\main.rs` mods `int_host, int_loadsim`.
- Workspace: `Cargo.toml:3 — members = ["crates/*"]`, `Cargo.toml:4 — exclude = ["tools/kit-src"]`; `ls crates` count = 34 (md-archive, md-attendance, md-client, md-consent, md-core, md-face, md-face-litert, md-ffi, md-flags, md-fuel, md-identity, md-integrity, md-ledger, md-location, md-mapbuild, md-maps, md-notify, md-owner, md-owner-host, md-push, md-records, md-relay, md-rewards, md-sensing, md-server, md-storage, md-store-pg, md-store-sqlite, md-sync, md-traffic, md-types, md-wire, md-workflow, xtask). New crate directory is picked up automatically (glob).
- A new crate (e.g. md-driver) WOULD break `crates\xtask\tests\it\invariants.rs:18 — ensure!(names.len() == 34, "expected 34 crates, found {}", names.len());` (test `the_layer_lists_cover_every_crate`, `:15`), and it needs a layer: `:19-20 — let unlayered ... ensure!(unlayered == ["xtask"], ...)` and `:21 — ensure!(DOMAIN.len() == 17 && ADAPTERS.len() == 14, "layer lists changed size")`. Lists are in `crates\xtask\src\workspace.rs`: `DOMAIN: [&str; 17]` `:9`, `ADAPTERS: [&str; 14]` `:30` (md-owner at `:42`, md-owner-host `:43`, md-client `:41`). Adding a crate means editing all of: the `34`, the list size `17`/`14`, `workspace.rs` arrays, root `Cargo.toml` `[workspace.dependencies]` (md-owner entry style `md-owner = { path = "crates/md-owner" }`).
- Other count lines in invariants.rs that may move with a domain crate: `:130 — ensure!(checked == 19, "expected 19 domain-side crates, checked {checked}")` (md-types + 17 domain + md-core); `:172 — files.len() > 150`; `:174` every src file needs one `Owner unit:` header line (new files need that header, as in each file above); `:185-186` 18 `ports.rs` and 18 `testkit.rs` files (a new DOMAIN crate with ports/testkit would break these counts). Adapter-layer placement avoids `:130`, `:185-186`. `xtask\tests\it\skeleton.rs` grep for 34/35 found nothing.
- Adding a module to md-ffi means a new `pub mod` in `md-ffi\src\lib.rs` and possible `surface.snap` change; adding mods to md-owner means `lib.rs` module lists (`lib.rs:8-18`) which the header calls "fixed here" (`lib.rs:4`).

DONE 21:58
