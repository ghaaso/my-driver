# P45-int-ui: what each owner UI page uses from the stand-in data

Discovery only. Paths are relative to the repo root; `prototype\owner-ui\` is written `OU\`. Field lists marked (scan) come from a regex scan of `x.field` reads inside each render function (a superset of what is rendered, may include DOM properties such as `appendChild`; those are named only to say they are noise); the documented view shapes are in `OU\data\stand-in.js:20-98`.

## 1. How the UI loads

- Script order (`OU\index.html:25-34`): `data/ffi-stub.js`, `data/stand-in.js`, `js/shell.js`, `js/components.js`, `js/pages/home.js`, `setup.js`, `day.js`, `money.js`, `household.js`, then inline `MD.start();`. It matches `docs\design\UI-PLAN.md:400-408` (B4.3). CSS: `css/tokens.css`, `css/base.css` (`index.html:7-8`). Classic scripts, no modules.
- Globals: `window.MD_FFI` (`ffi-stub.js:367`), `window.MD_STANDIN` (resolved lazily, `ffi-stub.js:20-23`), `window.MD` (shell; `MD.registerPage`, `MD.go/back/tab/rerender/t/confirm/notice/toast/push/ui`, `UI-PLAN.md:410-428`).
- How a page gets data: the shell builds `ctx = { data: window.MD_FFI, lang, state }` (`shell.js:136`) and passes it to `render(params, ctx)`. Each page file wraps the two calls itself: home `q`/`cmd` (`home.js:203-214`), day `query` (`day.js:243-248`, falls back to `window.MD_FFI`), money `q`/`act` (`money.js:237-243`, `302-305`), setup `q`/`cmd` using the global `MD_FFI` directly (`setup.js:107-121`), household `FFI`/`Q`/`cmd` (`household.js:62-79`), shell `safeQuery` (`shell.js:266-268`). Every wrapper swallows exceptions and returns null/`{}`/`{ok:false}`.
- Calls used on `MD_FFI` by pages: `query(viewId, params)` and `handle(command)` only. No page calls `ingest`, `Core`, `Store`, `Session`, `echo_id128`, `driver_navigate_intent`, `employer_whatsapp_link`, `employer_call`, `register_device` or `proto.*` (grep over `js\` found none). The shell calls `MD_FFI.setState` (`shell.js:543`, `606`).
- Command envelope: pages put the command name under several keys because the contract fixes only the name: home `{command, cmd, type, name}` (`home.js:207`), setup `{type, cmd, name}` (`setup.js:115`), household `{type, cmd, command}` (`household.js:68`), money `{type, command}` (e.g. `money.js:519`). The stub reads `c.cmd || c.type || c.name || c.command` (`ffi-stub.js:344`). Result `{ok, error?, effects, id}` (`ffi-stub.js:351`); no page reads `effects` (grep `effects` in `js\`: none); pages call `MD.rerender()` or navigate instead.
- Routing: in-memory page stack in the shell (`MD.go/back/tab`, `shell.js:233`, `250`, `540-546`); no `location`/`hashchange` use found. Start: `MD.start()` -> `MD_FFI.setState('ordinaryDay')` (`shell.js:605-607`).
- `fetch`, XHR, WebSocket, EventSource, localStorage: none in `js\` (grep). The only network-like items are none.
- Pages registered: 43 (home 7, setup 4, day 7, money 9, household 16). Each page file registers with `MD.registerPage` (`home.js:881-891`, `setup.js:614-617`, `day.js:983-989`, `money.js:925-933`, `household.js:300-301` and the `reg(...)` lines 368-1171).

## 2. The call contract in use

### 2a. Queries (34 distinct view ids queried by pages)

Stub label for all: `query` is `// ADR-001 planned` (`ffi-stub.js:127-134`); the view function is in `MD_STANDIN.views` (line given as `stand-in.js:N`).

| view id | pages (call site) | result fields read (scan, from render function) | stub view |
|---|---|---|---|
| home | home (`home.js:478`), shell chrome (`shell.js:303`, `323`) | driver, emergency, mode, money, needs, today.lastSyncMin (shell `:306`) | `stand-in.js:634` |
| setup | home (`home.js:439`), setup-all (`setup.js:539`), setup-face (`setup.js:439`) | steps[].page/state/title, done, total | `stand-in.js:632` |
| inbox | inbox (`home.js:498`) | urgent/daily/record items: go, status, time, title | `stand-in.js:642` |
| flag {id} | flag (`home.js:526`) | amount, eligible, grade, id, level, rule, status, title | `stand-in.js:643` |
| evidence {flagId} | evidence (`home.js:580`) | records, proofs.integrity/witnessed/chainOk, photos, readings(typed,read), explanation, fuel | stand-in views (not line-checked) |
| decision {id} | decision (`home.js:650`) | acts[].outcome/label/kind, evidence[], id, level, time, title, type, version, who | stand-in views |
| find | find (`home.js:703`) | bearingDeg, distanceMin, distanceMax, mode, parked, secondsLeft, whatsapp | stand-in views |
| errand {id} | errand (`home.js:800`) | at, id, place, places[].id/name, state, steps | stand-in views |
| day {date?} | day (`day.js:353`) | date, events[].time/kind/title/sub/mark/go, evidenceCount, today.neutral/state | stand-in views |
| month {month?} | month (`day.js:488`) | archived, counts, days[].date/cls/lateData, month | stand-in views |
| trip {id} | trip (`day.js:556`) | start, end, km, partial, method.matched/interpolated/unmatched, passengers, purpose, stops[].time/place/waitingMin | stand-in views |
| live | live (`day.js:621`) | onDuty, point, accM, ageSec | stand-in views |
| driving | driving (`day.js:690`) | week, score, prevScores, metrics[].key/label/value/avg4w/unit, biggest | stand-in views |
| face-checks | face (`day.js:770`) | today.state, list[].date/time/state, gaps14 | `stand-in.js:726` |
| checklist-run {id} | checklist (`day.js:798`) | title, pausePoint, state, steps[].label/answer/photo/required/missing | `stand-in.js:733` |
| money | money (`money.js:435`) | balances, payday, period, statement, waiting | stand-in views |
| payrun {period} | payrun (`money.js:492`) | hours, lines[].label/amount/source, outcome, period, revision, stale, step | stand-in views |
| payments | payments (`money.js:596`) | waiting, done | stand-in views |
| payment {id} | payment (`money.js:609`) | amount, answer, id, kind, method, receipt, steps[].at/label/state | stand-in views |
| record-payment {..} | record (`money.js:660`) | kinds, methods, payTo, proposal (amount, date, ref) | `stand-in.js:773` |
| balances | balances (`money.js:770`); end-employment (`household.js:1133`) | advances[].id/amount/state, loans[].id/amount/outstanding, float | stand-in views |
| loan {id} | loan (`money.js:799`) | id, amount, plan, instalments[].period/amount/paid | stand-in views |
| rewards | rewards (`money.js:834`) | budget, cap, locked, rules, goals, pending | stand-in views |
| ledger | ledger (`money.js:868`) | rows[].id/date/label/amount/note/voided/reason/kind | stand-in views |
| household | household (`household.js:369`; also `821`, `1040`) | driver.name/licence, places, shifts, vehicles | stand-in views |
| hh-driver | hh-driver (`household.js:405`); setup-face (`setup.js:437`); other editors (`821`, `905`, `1040`) | name, licence, phones, consent, face, whatsapp | `stand-in.js:801` |
| hh-places | hh-places (`household.js:449`); edit-place (`658`); edit-shift (`702`); edit-checklist (`753`); edit-vehicle (`822`) | places[], shift, checklists[] | `stand-in.js:807` |
| hh-car | hh-car (`household.js:512`); vehicle (`548`); edit-vehicle (`818`); edit-rule (`920`, `928`); export (`1039`); spot-check (`1173`) | vehicles, fuelPrices, driving | `stand-in.js:811` |
| vehicle {id} | vehicle (`household.js:547`) | baselineKmPerL, baseline, fills, odometer, service | stand-in views |
| hh-rules | hh-rules (`household.js:625`); edit-rule (`878`) | pay, tiers, delegates, mapStorageMb | `stand-in.js:812` |
| delegates | delegates (`household.js:986`) | people[], recordTypes, decisions | stand-in views |
| export | export (`household.js:1038`) | what, vehicles, drivers, filters, rows | stand-in views |
| end-employment | end-employment (`household.js:1131`) | lines, net, loanRemainder, driver, ended | `stand-in.js:882` |
| spot-check | spot-check (`household.js:1172`) | vehicle, lastKm, lastAt, reading | `stand-in.js:888` |

Facts about what is NOT queried: the editors `edit-place`, `edit-shift`, `edit-checklist`, `edit-vehicle`, `edit-rule` read their item from the parent `hh-*` view (`household.js:658`, `702`, `753`, `818`, `878`), as `UI-PLAN.md:471` says; the stub still defines views `edit-place`, `edit-shift`, `edit-checklist`, `edit-vehicle`, `edit-rule` (`stand-in.js:813-839`). The stub views `setup-signup`, `setup-invite`, `setup-face`, `setup-all` (`stand-in.js:633`, `673-679`) and `recovery` are not queried by any page: setup-signup/invite/face keep their state in page-local `mem` (`setup.js:153`; invite code `newCode()`, countdown `left=600`, `setup.js:355-360`, `448-452`) and `recovery` makes no query.

### 2b. Commands (29 distinct command names sent by pages)

Stub label for `handle`: `// ADR-001 planned` (`ffi-stub.js:136-355`). "In stub" = defined in `CMD` (`ffi-stub.js:142-339`).

| command | page (call site) | fields sent | in stub | notes (facts) |
|---|---|---|---|---|
| sign_up | setup-signup (`setup.js:334`) | role | yes `:144` | |
| invite_driver | setup-invite (`setup.js:360`) | none | yes `:150` | page also makes its own local code |
| accept_profile | setup-invite (`setup.js:404`) | none | yes `:167` | |
| confirm_deduction | flag (`home.js:559`) | flagId, amount | yes `:178` | |
| dismiss_flag | flag (`home.js:568`) | flagId | yes `:188` | |
| decide | decision (`home.js:689`) | id, outcome | yes `:191` | |
| start_find | find (`home.js:744`) | none | yes `:289` | |
| request_errand | errand (`home.js:873`) | placeId, at | yes `:304` | |
| cancel_errand | errand (`home.js:832`) | id | yes `:308` | |
| approve_hours | payrun (`money.js:519`) | period | yes `:211` | stub ignores period |
| run_pay | payrun (`money.js:526`) | period | yes `:212` | |
| release_pay | payrun (`money.js:544`) | period, outcome | yes `:213` | |
| post_without_ack | payment (`money.js:642`) | paymentId | yes `:232` | stub reads `a.id`, page sends `paymentId` |
| void_payment | payment (`money.js:647`) | paymentId | yes `:233` | same |
| record_payment | record (`money.js:754`) | kind, method, amount, date, ref, receipt, mismatch, period | yes `:219` | |
| change_loan_plan | loan (`money.js:825`) | loanId, direction | no | `handle` returns `unknown_command` (`ffi-stub.js:346`) |
| withdraw_deduction | ledger (`money.js:906`) | entryId | yes `:235` | |
| save_place | edit-place (`household.js:690`) | id, name, kind, radiusM, fuelStation, pin{x,y} | yes `:242` | stub reads lat/lng, page sends pin |
| save_shift | edit-shift (`household.js:741`) | days, start, end, graceMin, capH, overnight, split, validFrom | yes `:250` | |
| save_checklist | edit-checklist (`household.js:808`, soft) | id, title, pausePoint, schedule, steps | yes `:265` | page sends `pausePoint: s.pause` |
| save_vehicle | edit-vehicle (`household.js:843`) | id, name, plate, fuelType, tankL, driver, fence | yes `:258` | |
| save_rule | edit-rule (`household.js:966`) | group, values, validFrom | yes `:271` | |
| add_service | vehicle (`household.js:615`, soft) | vehicleId, entry | no | swallowed (soft) |
| set_delegate_access | delegates (`household.js:1003`, soft) | id, type, granted | no | stub has `toggle_delegate` (`:323`), not called by pages |
| revoke_delegate | delegates (`household.js:1011`, soft) | id | no | |
| invite_delegate | delegates (`household.js:1023`, soft) | name | yes `:329` | |
| export_records | export (`household.js:1067`, soft) | what, range, vehicle, driver, format | no | |
| end_employment | end-employment (`household.js:1159`) | lastDay, loanChoice, loanRemainder | yes `:303` | stub reads `a.choice \|\| a.loanRemainder` |
| save_spot_check | spot-check (`household.js:1212`, soft) | vehicleId, typed, read | yes `:318` | stub reads `a.km` |

("soft" = `cmd(...,true)` returns `{ok:true}` whatever the result, `household.js:72-78`.) Commands in the UI-PLAN list (`UI-PLAN.md:484-490`) not matching a page name: none missing from that list except those marked "no" above.

### 2c. md-ffi names
All `md-ffi: exists` stub items (`FfiError`, `FfiPlatform`, `FfiDeviceRole`, `echo_id128`, `driver_navigate_intent`, `employer_whatsapp_link`, `employer_call`, `Store`, `Core`, `Session` with `apply`, `write_duty_started`, `replay`, `take_uploads`; `ffi-stub.js:33-98`) are used by no page. `ingest` (`ffi-stub.js:358`) is used by no page. Real crate files: `crates\md-ffi\src\` has `bindings.rs`, `bridge.rs`, `errors.rs`, `lib.rs`, `x_consent.rs`, `x_fuel.rs`, `x_location.rs`, `x_pay.rs`, `x_workflow.rs` (listing only; not read).

## 3. Per page

Counts: Q = distinct view ids read, C = distinct commands sent.

**Home tab (7 pages; Q 8, C 6)**
- home: view `home`, `setup` (`home.js:439`, `478`); fields: mode, today, needs, emergency, driver, money (scan). Actions: navigation only (no command). Q2 C0.
- inbox: `inbox` (items urgent/daily/record, `go` link). C0.
- flag: `flag`. Actions: confirm_deduction, dismiss_flag. Q1 C2.
- evidence: `evidence`. C0.
- decision: `decision`. Action: decide{id, outcome}. Q1 C1.
- find: `find`. Action: start_find. Q1 C1.
- errand: `errand`. Actions: request_errand, cancel_errand. Q1 C2.

**Setup chain (4 pages, tab null; Q 2, C 3)**
- setup-signup: no query; page-local `mem` (role, passkey with a 700 ms timeout, `setup.js:343`). Action: sign_up. 
- setup-invite: no query; local code and countdown (`setup.js:355-360`); "arrival" is a local demo button (`setup.js:421-426`). Actions: invite_driver, accept_profile.
- setup-face: queries `hh-driver` (face.mode) and `setup` (steps[].page === 'setup-face') (`setup.js:437-439`); local code and demo buttons (`setup.js:511-515`). C0.
- setup-all: `setup` (steps, done, total, page, state, title). C0.

**Day tab (7 pages; Q 7, C 0)**: day (`day`), month (`month`), trip (`trip`), live (`live`), driving (`driving`), face-checks (`face-checks`), checklist-run (`checklist-run`). No command sent from day.js (grep `handle(`/`cmd(` found none). The stub has `fetch_archive` (`ffi-stub.js:317`) for archived months; no page calls it.

**Money tab (9 pages; Q 9, C 8)**: money (`money`; C0), payrun (`payrun`; approve_hours, run_pay, release_pay = 3), payments (`payments`; C0), payment (`payment`; post_without_ack, void_payment = 2), record-payment (`record-payment`; record_payment = 1), balances (`balances`; C0), loan (`loan`; change_loan_plan = 1), rewards (`rewards`; C0), ledger (`ledger`; withdraw_deduction = 1).

**Household tab (16 pages; Q 10, C 12)**: household (`household`; C0); hh-driver (`hh-driver`; C0); hh-places (`hh-places`; C0); hh-car (`hh-car`; C0); vehicle (`vehicle`, `hh-car`; add_service = 1); hh-rules (`hh-rules`; C0); edit-place (via `hh-places`; save_place); edit-shift (via `hh-places`; save_shift); edit-checklist (via `hh-places`; save_checklist); edit-vehicle (via `hh-car`, `hh-places`, `hh-driver`; save_vehicle); edit-rule (via `hh-rules`, `hh-driver`, `hh-car`; save_rule); delegates (`delegates`; set_delegate_access, revoke_delegate, invite_delegate = 3); export (`export`, `hh-car`, `hh-driver`; export_records); recovery (no query, no command); end-employment (`end-employment`, `balances`; end_employment); spot-check (`spot-check`, `hh-car`; save_spot_check).

## 4. Stand-in only

- `MD_FFI.setState(name)`, `stateNames`, `getState`, `now()`, `calls`, `proto.raiseEmergency/clearEmergency` (`ffi-stub.js:361-379`); shell state switcher and test push button (`shell.js:541-575`, `MD.setState`), `MD.stateName`; the five snapshots `fresh, midSetup, ordinaryDay, urgentFlag, payday` (`ffi-stub.js:361`); `MD.start()` forcing `ordinaryDay` (`shell.js:606`).
- Stub commands defined but called by no page (grep): driver_joins, start_face_enrol, simulate_driver_answer, payment_evidence, send_statement, fetch_archive, toggle_delegate, accept_goal, raise_emergency, clear_emergency, set_offline, set_find_mode, simulate_driver_step (13; `ffi-stub.js:159`, `171`, `228`, `234`, `241`, `294`, `312`, `317`, `323`, `333-339`).
- Stub timers: invite auto-join after 6 s (`ffi-stub.js:153-156`), face enrol after 8 s (`:175`); they call `MD.rerender`/`MD.push` (`:117-123`).
- Page-side demo code: setup "arrival (demo)" and face "enrolled/failed (demo)" buttons (`setup.js:38`, `61-62`, `421-428`, `511-515`); local countdown timers (`setup.js:140`); `MD.confirm({money:true})` simulated authentication (`UI-PLAN.md:419`); simulated `employer_call` toast (`ffi-stub.js:57-61`).
- Sync/offline: `home.offline` and `today.lastSyncMin` come from the snapshot (`shell.js:306`; `stand-in.js:31-33`).
- Stand-in-held logic a real build must supply: derived data such as setup chain order and state (`setupSteps`, `advanceSetup`, `ffi-stub.js:103-116`), payrun step machine (`:211-218`), flag/ledger/payrun side effects of `confirm_deduction` and `withdraw_deduction` (`:178-187`, `235-240`), 600 s code lifetimes, Urdu draft strings inside stand-in records (`T(en, ur)`).

## 5. Driver-side UI in the repo

None found. Searches (excluding `archive`, `target`, `node_modules`, `.git`): files `*.kt *.kts *.swift *.java *.dart *.tsx *.jsx *.vue`, `AndroidManifest.xml`, `build.gradle*`, `*.xcodeproj`, `Package.swift`, `pubspec.yaml` (no hits); `*.html` (only `prototype\owner-ui\index.html` and `prototype\showcase\index.html`); directories with "driver" in the path (none); `prototype\` holds only `owner-ui` and `showcase`. Docs state the native shells are planned: `docs\architecture\adr\ADR-001-client-technology.md:63`, `:67` (Kotlin/Compose and Swift/SwiftUI over UniFFI), and `:91` (no UI built in that phase). The showcase draws illustrative driver screens only (see 6). Rust side: `crates\md-ffi` exists (no UI).

## 6. The showcase

`prototype\showcase\` is a self-playing 12-scene animation (`index.html:28-30`, scene count in the chip `01 / 12`) showing a driver phone and an owner phone side by side; it has its own `js/screens.js` (screen library as HTML-string functions), `js/scenes.js` (scene list and cues) and `js/player.js` (play/pause, scene jump, speed). It does not load `ffi-stub.js` or `stand-in.js` and makes no `MD_FFI`, `query`, `handle` or `fetch` call (grep over `js\` found none); it carries its own hard-coded stand-in strings (`scenes.js:14-22`, "Names, amounts and places are stand-ins"). Owner screens follow `docs\design\UI-PLAN.md`; driver screens are labelled "illustrative sketch ... the driver side is not designed yet" (`index.html:27`; `screens.js:2-4`). It is a separate data path from the owner prototype.

DONE 2026-12-08 22:28 +0500
