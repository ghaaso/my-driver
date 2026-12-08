# Driver UI: design of the driver side of the Android app (session P51)

Session P51 (`analyse: driver UI design`, Opus, high), 2026-12-09. Brief `.harness\briefs\P45b-driver-ui-lead.md`; the orchestrator's start message wins over it; the user's words outrank both. Scope: the driver role of the one Android app (`cc.mydriver.app`), HTML pages in the app's WebView over the bridge (decision D3, `docs\plan\INTEGRATION-PLAN.md:382`), the same way the owner pages run. The owner UI is finished and unchanged. Android only.

**The user's words (2026-12-08):** "all the owner should have to do is download the app on his phone. The driver downloads their app on the phone, and the handshake process, everything as defined in the demo video we make, it progresses onward smoothly. No extra load or setup nonsense technical stuff on the owner or the driver. You have to automate it to that extent." And: "fuck the iphone app for now focus intensely on the andriod apps".

Sources learnt first (each extracted by a Sonnet reader, with line citations, in `.harness\units\`): `P51-video.md` (`docs\design\DEMO-VIDEO-FLOW.md` = DVF, `docs\design\showcase\STORYBOARD.md` = SB), `P51-method.md` (`docs\design\UI-PLAN.md` = U, `docs\learning\P42-ui-learning-record.md` = L), `P51-sketches.md` (showcase `d-*` sketches, `docs\design\scenarios\P44-driver-scenarios.md`, `P42b-check-driver.md`), `P51-plan.md` (INTEGRATION-PLAN = IP, `prototype\owner-ui\`). Read by P51 itself: L:180-239 (DR-01..DR-34 with their states). Generic UX settled from the `ux-designer` skill (look-up) and, for everything the owner UI already settled, from its design system (`.harness\units\P42b-design-system.md`, cited by U:342-352), which the driver pages reuse as is.

## 1. What the learning settled (facts that drive the design)

1. **The pairing is the video's**, step for step (DVF steps 1-9): the owner opens "Invite your driver" and shows a code with a 10-minute countdown and a QR; the driver, on "Join a household", types the code into boxes and taps Join (Scan QR is on screen, unused); the driver's screen goes straight to "Your profile" (no spinner shown, DVF:70) and the owner's Home says "Imran joined"; the driver takes five photos (NIC front, NIC back, licence, selfie, photo), the three fields fill, "Send to owner"; driver sees "Waiting for the owner", owner taps Accept, driver sees green "Accepted"; three permission notices (Notifications, Location "only while you are on duty, even when the app is closed", Keep running) each with Allow / Not now; "Your consent" with three switches and "Monitoring contract / Read and accept", Accept; then Duty with "Start duty". Nothing passes but the code, in person (DVF:68).
2. **Not shown and designed here** (DVF:73, :114, :170-177): install and first screen, wrong / expired / used code, no network, a declined profile, "Not now" on a permission, a new phone. All designed below.
3. **The driver needs no account.** IP:285: the driver "picks I am a driver and scans the QR or types the code ... the phone key is enrolled (INT-01)". The storyboard's driver passkey (SB:55-60) is not in the video and not in the plan; the phone's Keystore key is the driver's identity, made silently. Decision: no passkey, no name, no password, no phone number for the driver.
4. **The code as built does not yet match the video or itself.** The server's invite is `mdinv1.<household hex>.<code>`, at least 8 characters, single use, 10 minutes, refused after 5 wrong tries (PROF-009, D-48, `crates\md-wire\src\dto.rs:64-69`); the owner page draws its own 6 digits 3+3 in the page and never shows the server's code (`prototype\owner-ui\js\pages\setup.js:131-136`); the video shows 4 digits; IP:285 says the presentation follows the video and the QR carries the full code. A typed code carries no household, so **typed entry needs the server to look the code up across households** whatever its length. This is the one product question (section 7).
5. **Zero setup on Android is reachable without "Allow all the time".** DEF:253 orders the asks: notifications, then foreground location (with activity recognition), then the battery exemption, and never blocks; A001:158 keeps the app usable without background location. Duty is started by the driver's own tap with the app open, so a foreground service of type location started at that tap keeps location while the app is closed, under the "while using the app" grant. No settings trip. The one place Android can still defeat this is vendor battery killers (DRV-S003, DEF:254); designed as an event-driven row, never a setup step (section 4, `duty`). This is a code-yields-candidates claim: it needs evidence from drivers' low-cost phones (ORCHESTRATION §6).
6. **Driver rulings that bind every page** (L:302-313): never block the driver; no driver free text or voice; no pause control; a persistent notification whenever capture runs; deduction notices have no reply (DEF:321); offline and loading show neutral, never a guessed state (U:357); English first, Urdu available, right-to-left (U:355); low-cost phones 1-2 GB (U:356).
7. **No driver backend surface exists yet** (P51-plan §3): K1/K2/K9 cover the owner's 34 views and 29 commands only; `DriverApp::{new, enrol(code), query, handle, sync}` is a spec in `md-x-int-ffi-app` (not landed). So the pages are built on stand-in data first, as the owner UI was, against the driver view and command contract of section 5, and go live when a backend row fills it.

## 2. Settled without asking (literature and the owner design system)

| Question | Settled | Source |
|---|---|---|
| Look, type, colour, spacing, touch, states, tone | The owner UI's tokens and components, unchanged: same `tokens.css`, `base.css`, components; 48 dp targets; body 16 px | U:342-352, P42b design system; ux-designer "Reuse before inventing", reference values |
| Navigation | A forest of three tab trees **Duty / Pay / Me** (the video's tab bar, DVF:82); setup pages have no tab bar (as owner `tab: null`); back returns to the parent | DVF:82; U:274, :481; ux-designer "3-5 in a mobile bottom bar" |
| Language | Follows the phone's language on first start; switch "English · اردو" (endonyms) on the join page and in Me | ux-designer i18n; U:355 |
| Code entry | One box per digit, numeric keypad, auto-advance, paste fills all, Join enabled when full; the error sits under the boxes and keeps the digits; the message names the act ("Ask your owner for a new code"), never a cause the driver cannot fix | ux-designer forms ("never disable a button without saying why", errors next to the field) |
| Scan | "Scan QR" beside typing, never scan-only | ux-designer anti-pattern "scan-only flows with no manual entry" |
| Permissions | A notice page before each system dialog, in context, Allow and Not now of equal weight; "Not now" never blocks and the ask comes back at the moment it is needed | ux-designer notifications ("ask in context"), ethics ("equal prominence"); DEF:253-254 |
| Consent | Switches start off; the driver turns each on; Accept and the contract link of equal weight | ux-designer ethics ("optional consent boxes start unchecked"); DR-04 |
| Task screens | One dominant element and one primary button at a time; status as text plus a mark, never colour alone | ux-designer visual and accessibility rules |
| Waiting | A named waiting state with "nothing to do" text; the page checks every few seconds while open; the app reopens on the same step | U:119-122 (owner side's waiting nodes); ux-designer (> 1 s show progress) |
| Offline | Every driver act is saved on the phone first and marked "Saved · sends when online"; nothing is lost or refused for want of a network | DEF:409 WF-30, D-45; U:357 |

## 3. The driver's screens in order, install to a working day

Page ids are the router ids (as owner `MD.registerPage`). "Shell" = the Kotlin app, not a page.

**A. Install and pairing (no tab bar).**
0. *Shell:* the driver opens the link or QR the owner shares, or `https://mydriver.cc/app/`, installs (the one Android prompt for an app from outside a store, IP:289), opens it. First screen (shell, IP:273): "I employ a driver" / "I am a driver". "I am a driver" opens the driver pages at `join`. If the app was opened from an invite link `https://mydriver.cc/join/<code>`, the role is taken as driver and `join` opens with the code filled.
1. `join` Join a household: "Enter the owner's code", the boxes, "The owner shows it in person", **Join**, Scan QR, and "English · اردو". On success it goes straight to `profile` (as the video).
2. `profile` Your profile: five photo tiles, three fields (NIC, licence number, expiry) filled from the photos where the reader can, else typed with the format shown; **Send to owner**.
3. `status` Profile: hourglass "Waiting for the owner" → green "Accepted" → continues by itself after 1.5 s.
4. `allow` (shown three times, `which` = notifications, location, battery): the notice, **Allow** / Not now, then the Android dialog.
5. `consent` Your consent: three switches (Location during duty, Photos for fuel and expenses, Pay records), "Monitoring contract · Read and accept" → `contract`; **Accept**.
6. `face-enrol` only when the owner turned face checks on (decision D5 default off): the owner's 4-digit face code, then 3-5 captures with head turns.
7. → `duty`.

**B. A working day (tabs Duty · Pay · Me).**
8. `duty` Off duty: "Imran · Shift 08:00 · Off duty", big **Start duty**, today's card. Tap → On duty (green), persistent notification "My Driver · On duty / Location is being recorded"; first task card: odometer reading (DR-17).
9. `trip` from the banner "Leaving Home / Start a trip?": map, "Home → School · Driving", "Arrived · School · 6.4 km · 22 min"; Directions (phone's maps app); at the last stop "Add a parking photo" (optional) and "Save this place" (pending review).
10. `errand` from "New errand": one button at a time **Accept → On my way → I have arrived → Done**, with "Waiting" and "Can't do it" (fixed reasons) as secondary.
11. `fuel` three shots (pump display, odometer, receipt), then "Confirm · from the photos": litres, price, amount, odometer, full tank; **Confirm**.
12. `checklist` "Before trip": steps one by one (check, choice, number, photo); **Finish** always available.
13. `face-check` when due: look, the 2-3 random moves, "Verified".
14. `emergency` from the red Emergency button in the Duty top bar (on duty only, DR-20): **Accident · Breakdown · Other** → "Your owner has been told. Time and position were sent", Call owner.
15. Alerts and notices on `duty`: traffic alert "Closure near School ... Until 19:30", "Your owner is finding you · 15 min" (no act).
16. `duty` End duty → off, odometer reading, "Today 7 h 40 · 62 km".
17. `pay` Pay: the answer due (deduction notice / payment / statement), Pay so far, Ask advance · Add expense, the book. Sub-pages `pay-notice`, `payment`, `statement`, `advance`, `expense`, `pay-book`.
18. `me` Me: goal offered or My progress, Rewards, Leave, My driving · My records · My details. Sub-pages `goal`, `progress`, `rewards`, `leave`, `driving`, `records`, `details`.

29 pages: setup 7, Duty 7, Pay 7, Me 8. League (RWD-11..17) is "Next release" in the video (SB:187) and later in L:230: not built; a reserved row in `me` only when it ships.

## 4. Technique and X for every spot

Method as written (U:7-85): classify, then chain, grouping, aggregation; where they do not apply, fusion / reduction, sequence coding; then the tree. X = the number of distinct signatures (T1 backend effect, T2 ruling, T3 act offered here) the system must still tell apart at that spot; quantities are not values. Every page holds at most 4 things (U:195; top bar and tab bar are chrome).

| # | Spot (page) | Feature · class | Technique there | X at the spot (values kept apart) | Why it passes · nearest alternative fails |
|---|---|---|---|---|---|
| 1 | `join` | DR-01 · setup gate | Chain node 1; **fusion** of what is typed and the server's answer into one line under the boxes | **6**: incomplete (type) · ready (Join) · checking (none) · wrong, tries left (retype) · code no longer works = expired, used, replaced or 5 wrong tries (ask the owner for a new code) · no network (digits kept, joins by itself when online) | Expired, used and locked share T1 (refused), T3 (new code) and no ruling: one value, one message. Separate messages for each fail "does its own job" (U:54) |
| 2 | `profile` | DR-02 · setup gate | Chain node 2; **grouping** of the five tiles under one heading with "3 of 5" | Tile **3**: empty · taken · taken, retake advised (DR-18, may keep) ; field **2**: filled · empty (typed or left, format refused stays empty) ; page **3**: items missing (Send names them) · ready · sent and queued offline | Grouping keeps every document one tap away. A five-step wizard fails the video's single screen and adds 4 pages |
| 3 | `status` | DR-02/DR-06 · setup gate | **Sequence coding**: the handshake's position as one status mark | **4**: profile waiting · new phone waiting (T1: a different owner decision) · accepted (continues) · declined (back to `profile`, tiles kept, "Your owner asked you to send it again", Call owner) | A plain spinner fails: it shows waiting and declined alike |
| 4 | `allow` ×3 | DR-03 · setup gate | **Chain**, one gate per page, fixed order notifications → location (with activity recognition) → battery (DEF:253) | **2** per page: allowed · not now (T1: capture or reminders differ). Not now never blocks; the ask returns at Start duty (location) or as a row on `duty` | One page with three switches fails: Android shows each dialog alone and the notice must sit before its own dialog |
| 5 | `consent` / `contract` | DR-04 · setup gate | **Grouping** of the purposes under one Accept; the contract one level down (reversible) | Switch **2** each (on · off); page **2**: contract not opened · opened; outcome on `duty`: location consent off = "consent needed" (DEF:187: duty cannot start without it) | Pre-ticked switches fail the consent rule; a contract page with forced scrolling fails the cap and ethics |
| 6 | `face-enrol` | DR-05 · setup gate (only if face checks on) | **Sequence coding** of 3-5 captures | **3**: capturing · enrolled · failure to enrol after 3 tries (owner told, manual check-in, no cost) | Optional by D5; never shown when face checks are off |
| 7 | `duty` status block | DR-08 · tool + watch | **Fusion** of duty state, day kind, location health and consent into one line with marks, and one button | **6**: off, work day (Start) · off, rest or leave day (Start, marked "rest day": T1 records worked rest day) · on (End) · on, location off (turn on) · on past the cap, "open too long" (End) · consent needed (Give consent). Loading: neutral | A green/red dot fails (capacity 2 < 6). Separate cards for each part fail the cap |
| 8 | `duty` task card | DR-09..13, 17, 19, 21 · tool | **Aggregation**: the single most urgent open item, "+N more" opens the list (reversible pair) | **4**: open errand · run a checklist · capture (odometer, face check) · nothing to do | A list of every task on Home fails the cap and hides the next act |
| 9 | `duty` notices row | DR-22, DR-23 · alert | **Aggregation** by latest; newer status replaces | **3**: traffic alert (until time) · owner is finding you (15 min) · none. No act on either | Banners alone fail: they vanish; the row keeps the alert while it holds |
| 10 | `duty` phone row | DEF:254 vendor guidance | Shown only on evidence (the watchdog saw the phone stop duty) | **2**: none · "Your phone stopped duty at 11:20 · Let it keep running" (one tap to that vendor's screen) | A setup step for vendor settings fails the user's "no setup" |
| 11 | `trip` | DR-09, 10, 11, 21, 14 · tool | **Sequence coding** of the trip | **3**: prompt (Start trip · Not a trip) · running (Directions) · arrived (parking photo optional, Save this place → pending review; arrival far from the place warns, never blocks) | — |
| 12 | `errand` | DR-12 · tool | **Sequence coding**: one primary button at a time, steps as dots | **6**: requested (Accept · Can't do it) · accepted (On my way) · on the way (I have arrived) · at the place (Done · Waiting) · waiting (Done) · closed = done, abandoned or cancelled (nothing; the text names which) | All buttons at once fails: it allows skipping states the record keeps |
| 13 | `fuel` | DR-16, 17, 18 · tool | **Sequence coding** of the three shots, then **reduction**: photos → four figures beside their crops | **3** at Confirm: a photo missing (take it: refused without) · ready (any figure may be typed or left; a reading never blocks saving) · looks like a duplicate (Confirm anyway) | Typing all figures fails the evidence rule; photos alone fail the owner's figures |
| 14 | `checklist` | DR-13 · tool | **Sequence coding**, forward only, resumable | Step input **4**: check · choice · number · photo ; Finish **2**: all answered (done) · gaps (done with gaps, shown) | Blocking Finish on a pending photo fails "can always finish" (DEF:402) |
| 15 | `face-check` | DR-19 · tool | **Sequence coding** of 2-3 random moves | **3**: pass · try again (attempts left) · locked (owner told) | — |
| 16 | `emergency` | DR-20 · tool | Three equal buttons, then a result | Kind **3** (T1: record kind) ; result **2**: sent · saved, sends when online (Call owner works without internet) | — |
| 17 | `pay` answer card | DR-25, 26, 27 · decision for the driver | **Aggregation** by urgency: the one answer due | **4**: payment to answer (Received · Not received) · statement (Confirmed · Not confirmed) · deduction notice unread (open; "seen" recorded) · none | Three separate cards fail the cap on payday |
| 18 | `pay` figures | DR-28 · watch | **Aggregation** (sums), earned and owed shown apart (DEF:221) | Quantities, not values; **2**: figures known · neutral (not synced) | One net figure fails DEF:221 |
| 19 | `pay-notice` | DR-27 · alert | **Reduction**: amount, rule, the three times as evidence, plain explanation, English · اردو | **2**: in force · withdrawn (notified). No reply field (DEF:321) | — |
| 20 | `payment` / `statement` | DR-25, DR-26 | Two equal buttons | **3** each: to answer · answered yes · answered no | — |
| 21 | `advance` | DR-29 · tool | Chips of amounts within what is available | **4**: can ask · one request already open (shows it) · nothing available now · advances off (not offered) | Free amount entry fails the "never negative" rule (G-11) |
| 22 | `expense` | DR-30 · tool | Chips for kind, amount, receipt tile, switch out of pocket · from the float | **2** source (T1: different ledger) ; after Send **3**: waiting · approved (paid back next run) · not approved | — |
| 23 | `pay-book` | DR-28, DR-32 · watch | **Sequence coding** by date, reversible; voided rows struck with reason | All values (reversible bottom spot, RL-06) | — |
| 24 | `me` | DR-31, 15, 33, 32, 34 · watch | **Grouping**: four entries, each with a one-line summary | Goal card **2**: goal offered (Accept · Not now) · progress (fusion below) | Seven tiles fail the cap |
| 25 | `progress` / `goal` | DR-31 · watch | **Fusion** of score, baseline, gap, goal bar and streak | **3**: baseline provisional · baseline set · goal reached (waiting for the review window) | — |
| 26 | `rewards` | DR-31 · watch | **Aggregation** by state with the list behind it | **4**: pending · payable · paid · cancelled (with reason) | — |
| 27 | `leave` | DR-15 · tool | **Sequence coding**: pick days and kind, Send, status | Kind **2** (casual · sick); status **3**: waiting · approved ("does not break your streak") · not approved | — |
| 28 | `driving` | DR-33 · watch | **Reduction**: each figure beside the driver's own 4-week average; no score (BP:22) | **2** per figure: within own average · off it (marked) | A single score fails BP:22 (the driver never calls the weekly score) |
| 29 | `records` / `details` | DR-32, 34, 07, 04, 06, 24 · watch, tool | **Sequence coding** of the day's records (same as the owner sees, reversible); **grouping** of details: profile (resubmit, licence expiry), payout details (step-up), language, consents (withdraw at next duty end), new phone, call · WhatsApp the owner; Export (JSON, CSV, summary) | Records: all values; details **2** per row: set · not set | — |
| — | Tree | navigation | **Forest** of three trees (Duty, Pay, Me) with cross-links (a deduction belongs to Pay and to the day's records); deepest path 2 taps | — | One list menu fails "where am I" |

## 5. Contracts the pages build against

- **Pages and bridge:** the owner technique unchanged (`P51-plan.md` §4): classic scripts, `MD.registerPage(id, {tab, title, render})`, synchronous `MD_FFI.query(viewId, params)` and `MD_FFI.handle(command)`; `ffi-live.js` from `prototype\owner-ui\data\` used unchanged (K9: in a driver install `MDNative` is backed by `DriverApp`); stub and stand-in data for design work; `?standin` keeps the stub.
- **K-D1, driver views** (K1 shape, one per page that reads data): `join`, `profile`, `status`, `consent`, `duty`, `trip`, `errand`, `fuel`, `checklist`, `face-check`, `pay`, `pay-notice`, `payment`, `statement`, `advance`, `pay-book`, `me`, `progress`, `rewards`, `leave`, `driving`, `records`, `details`. Field shapes are fixed by the stand-in files of the build (each documents its views in a header, as `stand-in.js:20-98` does).
- **K-D2, driver commands** (K2 envelope), mapped to the md-core driver writers of K5 where one exists: `join {code}` (`Device::enrol_driver`), `send_profile`, `permission_answer {which, allowed}`, `consent_decide {purposes}` (`consent_decide`), `contract_sign` (`contract_sign`, `terms_accept`), `face_enrol`, `duty_start` / `duty_end` (`duty_start_check`, `write_duty_started`, `write_duty_event`), `trip_answer`, `place_add`, `parking_photo` (`write_parked_fix`), `errand_step {to, reason?}` (`write_errand_transition`), `fuel_record` (`record_fill`), `odometer_record`, `checklist_answer` / `checklist_finish` (`write_instance_answer`, `write_instance_finished`), `face_check`, `emergency {kind}`, `notice_seen`, `payment_answer`, `statement_answer`, `advance_request`, `expense_record`, `goal_answer`, `leave_request`, `payout_set`, `consent_withdraw`, `export`. Answers add `queued: true` when saved offline.
- **K-D3, device acts** (new; K9 has only synchronous calls, and a camera or scanner needs the user): `MDNative.act(actJson) -> id`, the shell answering later with `window.MD_actDone(id, resultJson)`. Acts: `scan_qr`, `photo {kind, guide}` (in-app camera only, gallery refused, DR-02/DR-16), `face_frames {moves}`, `ask_permission {which}`, `open_maps {lat, lng, label}`, `call_owner`, `whatsapp_owner`, `share_file {path}`, `open_vendor_battery`. The stub answers each with a sample after 300 ms.

## 6. What the pages need from other rows (not built here; for the orchestrator to route)

1. **Backend: `DriverApp` views and commands** (K-D1, K-D2) over `md-client::Device` and the md-core writers; today none exist (`P51-plan.md` §3). Until then the driver pages run on stand-in data.
2. **Shell (`md-x-int-android-shell`)**: the role screen; loading the driver pages for a driver install; K-D3 acts (QR scan without a separate camera prompt where the scanner allows, in-app camera, maps, dialer, WhatsApp, permissions, share); the duty foreground service of type location started at the Start-duty tap with the persistent notification; the invite link `https://mydriver.cc/join/<code>` opening `join` with the code filled (App Links, assetlinks from `md-x-int-public`).
3. **Server and client: typed code lookup.** The QR and the link carry the full `mdinv1.` code; a typed code has no household, so the server must resolve a bare code among live invites, with the per-invite tries limit plus a per-device limit. Length per section 7.
4. **Owner page `setup-invite`** shows the code it gets from `invite_driver` (and the QR of the full code), not a code drawn in the page (`setup.js:131-136`); same length as section 7. The owner UI is not this session's to change; this is a defect report to its owner.

## 7. The one product question

**Q1. How many digits does the driver type?** The video shows 4; the definition rule PROF-009 / D-48 asks at least 8 characters so that guessing is useless, and typed codes will now be looked up across all homes. **Recommended: 8 digits, shown and typed as two groups of four ("4719 2058")**, everything else exactly as the video. It keeps the guessing protection with no new risk and costs the driver four more taps. The alternative, **4 digits exactly as the video**, needs the server to accept a weaker code; the owner's Accept of the profile is then the only guard against a stranger who guesses a live code. The pages are built with the length as one named value `CODE_LEN` (a build-ahead *value* condition): the build can start now and does not land until Q1 is answered. Scanning the QR or opening the link needs no typing in either case.

Everything else in this document is settled by the video, the definition, the plan or the design literature (section 2); nothing else is put to the user.

## 8. Build rows

Five rows under `.harness\build-plan\`, kind `build`, Sonnet, owned files under `prototype\driver-ui\` only, one node check each (no npm, no network, as `prototype\owner-ui\test\bridge.test.mjs`). Contract between the rows, fixed in advance: the shell row's `MD` API equals the owner shell's (`registerPage`, `go`, `back`, `tab`, `t`, `h`, `icon`, `confirm`, `notice`, `toast`, `push`, `setLang`, `start`); stand-in pieces register with `MD_STUB_VIEWS[id] = fn(W)` and `MD_STUB_CMDS[name] = fn(command, W)`; `index.html` (shell row) lists every page and stand-in file from the start, so no other row edits it. The page rows build in parallel with the shell row (build-ahead *code* condition: they land after it).

| Row | Owns | Check | Expected / limit |
|---|---|---|---|
| `md-x-dui-shell` | `index.html`, `js/shell.js` (tabs duty, pay, me; back tree; neutral offline line), `css/driver.css`, `data/ffi-stub.js` (with the K-D3 act simulation), `data/stand-in.js` (snapshots fresh, joining, waiting, ordinaryDay, payday), `test/shell.test.mjs`; reuses `../owner-ui/css/tokens.css`, `base.css`, `js/components.js`, `data/ffi-live.js` unchanged | `node prototype/driver-ui/test/shell.test.mjs` | 1 / 2 M (r58-0104) |
| `md-x-dui-join` | `js/pages/join.js` (join, profile, status, allow, consent, contract, face-enrol), `data/stand-in-join.js`, `test/join.test.mjs` | `node .../test/join.test.mjs` | 2 / 4 M (r57-0173) |
| `md-x-dui-duty` | `js/pages/duty.js` (duty, trip, errand, fuel, checklist, face-check, emergency), `data/stand-in-duty.js`, `test/duty.test.mjs` | `node .../test/duty.test.mjs` | 2 / 4 M (r57-0173) |
| `md-x-dui-pay` | `js/pages/pay.js` (pay, pay-notice, payment, statement, advance, expense, pay-book), `data/stand-in-pay.js`, `test/pay.test.mjs` | `node .../test/pay.test.mjs` | 2 / 4 M (r57-0173) |
| `md-x-dui-me` | `js/pages/me.js` (me, goal, progress, rewards, leave, driving, records, details), `data/stand-in-me.js`, `test/me.test.mjs` | `node .../test/me.test.mjs` | 2 / 4 M (r57-0173) |

Total expected 9 M, limits 18 M. Skills for each builder: `ux-designer` (look-up only) and `web-design-guidelines`; no Rust skill; no audit or review skill (`ux-audit`, `design-review`), because after the build the user reviews the prototype themself and no check session is planned (the user's rule). Texts are the video's (FLOW-P48 is filled by `DEMO-VIDEO-FLOW.md`), with Urdu drafts marked as drafts. No builder starts until the user has seen this design and said go.

## Journal (decisions / ruled out / corrections)

- 2026-12-09: scope is the driver role of the one Android app, WebView pages over the bridge (D3); owner UI unchanged; no iPhone.
- Decided: no driver passkey or account; the phone key is the identity (IP:285). Ruled out: the storyboard's driver passkey scene.
- Decided: no "Allow all the time" location step; duty's foreground service started by the driver's tap. At risk until seen on low-cost phones.
- Decided: expired, used, replaced and locked codes are one value at `join` (same signature).
- Decided: League not built (Next release, later).
- Ruled out: `ux-audit` and `design-review` in the builders (the user reviews the prototype).
- Found: the owner invite page draws its own code; reported in section 6 item 4, not changed.

DONE 2026-12-09 P51
