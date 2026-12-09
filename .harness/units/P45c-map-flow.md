# P45c-map-flow: demo video flow (docs\design\DEMO-VIDEO-FLOW.md steps 1-27, section 3 pairing) against what builds each step

Kind read, Sonnet. Read: DEMO-VIDEO-FLOW.md in full (334 lines), DRIVER-UI.md sections 3-8, INTEGRATION-PLAN.md 8.1, 8.2, 16, rows md-x-int-android-shell, md-x-dui-shell, md-x-dui-join; grep on owner-ui, md-owner, md-ffi, md-server, md-identity. Evidence: verified-in-code unless marked inferred. Paths relative to repo root. "DUI" = docs\design\DRIVER-UI.md; "row" = .harness\build-plan\<unit>.json.

Common facts used in the table:
- Driver backend: `DriverApp.query` answers notBuilt for every view and `handle` not_built for every command (crates\md-ffi\src\x_app.rs:427-471); only `enrol` and own-record upload work. DUI:109 says the same. No row in .harness\build-plan builds K-D1/K-D2 (DUI:109; the five md-x-dui-* rows own only prototype\driver-ui files, DUI:126-130).
- Owner backend: 34 views, 29 commands (crates\md-owner\src\lib.rs:25-93). No command for propose goal, thank-you, send statement, league.
- Shell row (row md-x-int-android-shell "owns", line 15): role choice, WebView, query/handle, Keystore, HTTP, passkey, invite code entry and QR scan, WorkManager sync, release signing, Blob share. It does NOT name MDNative.act, in-app camera, maps, dialer, WhatsApp, runtime permissions, foreground location service, App Links, notifications. K-D3 is only in DUI:105 and DUI:110 (the shell's needs), and md-x-dui-shell row line 16 builds only the stub of it.

| step (as numbered in the flow file) | what happens (<= 12 words) | side | built or planned by (unit/row, path:line) | gap? |
|---|---|---|---|---|
| 1 | Driver on Join a household; owner Home shows setup chain | both | driver: md-x-dui-join row:13, DUI:69; owner: home.rs:306 maps step "invite", owner-ui setup.js:526 | no |
| 2 | Owner opens Invite page: code, 10:00 countdown, QR, New code | owner | owner-ui setup.js:354-388 (landed) but code made in page: setup.js:131-135, 357; server code in `id` of invite_driver (x_app.rs:257, device.rs:561) is ignored | owner-ui |
| 3 | Code shown in person; driver types digits, taps Join | both | typing: md-x-dui-join row:14 (CODE_LEN boxes), DUI:69,116; Android typed-entry: android-shell row:15 | server |
| 4 | Driver reaches profile; owner sees "Imran joined", chain 1 of 9 | both | server enrol_driver routes.rs:1776-1820; owner arrived state setup.js:395-399, stand-in.js:162-165; driver `join` command missing: x_app.rs:466-471 | driver-backend |
| 5 | Driver fills five photo tiles and three fields | driver | md-x-dui-join row:13 (profile), DUI:70; photo needs K-D3 `photo` act (DUI:105); no shell act | shell |
| 6 | Driver sends profile; owner sees evidence, taps Accept | both | driver send_profile: DUI:104 (no backend); owner: accept_profile lib.rs:66, decision page owner-ui stand-in.js:489; storage md-x-int-storage-fix | driver-backend |
| 7 | Driver sees Accepted; owner counter 2, 3 of 9 | both | md-x-dui-join row:13 (status), DUI:71; owner home views md-owner views\home.rs | driver-backend |
| 8 | Driver gets Allow asks (notifications, location, battery), consent, contract | driver | md-x-dui-join row:13 (allow, consent, contract), DUI:72-73; `ask_permission`, `open_vendor_battery` acts DUI:105 not in shell row:15; owner setup steps tick by themselves: setup.js:526 | shell |
| 9 | Driver Duty tab with Start duty; owner 9 of 9, Setup complete | both | md-x-dui-duty row (duty status block, DUI:75); owner "Setup complete" text: no match in owner-ui (flow file section 5, line 131) | driver-backend |
| 10 | Driver starts duty; owner Home and Day show On duty | both | duty_start: DUI:104, md-x-dui-duty; foreground location service at Start-duty tap: DUI:110, not in shell row:15; owner day views md-owner views\day.rs | shell |
| 11 | Leaving Home prompt, trip with map, arrived School 6.4 km | both | driver trip page DUI:79, md-x-dui-duty; `open_maps` act DUI:105; owner trip/live day.js:14,41, lib.rs "trip","live" | shell |
| 12 | Owner sends errand; driver accepts, On my way, arrived, Done | both | owner request_errand lib.rs:71, home.js:30,148; driver errand page DUI:80 | driver-backend |
| 13 | Driver photographs pump, odometer, receipt, confirms fuel; owner sees line | both | driver fuel page DUI:81; `photo` act DUI:105 (no shell act); owner day.js:143, stand-in.js:165 | shell |
| 14 | Owner publishes checklist; driver ticks four steps, Finish | both | owner household.js:446,483, save_checklist lib.rs:83; driver checklist DUI:82 (photo step needs `photo` act) | driver-backend |
| 15 | Driver sends leave; owner Approves; driver sees Approved | both | driver leave page DUI:95, md-x-dui-me; owner decide lib.rs:68, stand-in.js:224 | driver-backend |
| 16 | Video replays steps 14-15 (repeat) | both | nothing to build (flow file line 46 says cause unknown) | no |
| 17 | Owner Find my driver: direction, distance, Call, WhatsApp; driver sees card | both | owner home.js:15,128, start_find lib.rs:70; driver notices row DUI:77; owner Call/WhatsApp are links from owner phone: no act in K-D3 for the owner side, shell row:15 has none | shell |
| 18 | Traffic alert; driver taps Breakdown; owner gets Emergency with map | both | driver emergency DUI:84, `call_owner` act DUI:105; owner flag/emergency home.js:21; alert creation: server-side source not found (grep "traffic" in crates gives only unrelated files) | other: traffic alert source not located |
| 19 | Driver ends duty; day closes with hours and km | both | driver duty End DUI:75; owner day-closed view views\day.rs | driver-backend |
| 20 | Late start flag, owner confirms Rs 800, driver Pay notice | both | owner flag/evidence home.js:12-13,81-89, confirm_deduction lib.rs:67; driver pay-notice DUI:87; flow shows "Rs 800 proposed" vs plan section 16 item 5 (owner types amount) | driver-backend |
| 21 | Advance ask and approve; expense with receipt photo | both | owner money.js:102,114,117,179,182; driver advance/expense DUI:89-90, md-x-dui-pay; receipt photo needs `photo` act | shell |
| 22 | Driver face check, Verified; owner Day shows passed | both | driver face-check DUI:83 needs `face_frames` act DUI:105; owner day.js:114; face checks off by default (D5) | shell |
| 23 | Owner Driving score ring; driver My driving figures | both | owner "driving" view lib.rs:38, day.js:103,987; driver driving DUI:96, md-x-dui-me | driver-backend |
| 24 | Payday: pay run, release, record payment; driver Received, Confirmed | both | owner money.js:29-189 (pay run, record), run_pay/release_pay/record_payment lib.rs:74-77; owner "Send statement": no command, no page text (owner-ui grep: no "statement"); driver payment/statement DUI:88 | owner-ui |
| 25 | Owner proposes goal; driver accepts; progress ring, streak | both | owner rewards page money.js:932 shows goals (money.js:147-154), no propose-goal command (lib.rs:63-93); driver goal/progress DUI:93 | owner-ui |
| 26 | Goal reached, owner approves reward, owner sends thank-you | both | owner Thank-you page: no match anywhere in owner-ui (grep), no command in lib.rs:63-93; reward approve via decide lib.rs:68; driver rewards DUI:94 | owner-ui |
| 27 | Driver joins league, shares tier; owner row "Silver shared" | both | not built: DUI:61 and DUI:140 ("League not built, Next release"); owner League row: no match in owner-ui | other: league deliberately not built (DUI:140) |
| P0 (flow section 3) | Sign-up with passkey, before the video starts | owner | owner-ui setup.js:614 setup-signup; passkey: android-shell row:15 and row:18 (Credential Manager, DER to r||s) | no |
| P3/P4 (section 3) | Invite link or Scan QR instead of typing | driver | Scan QR: android-shell row:15 ("QR scan"); link `https://mydriver.cc/join/<code>`: DUI:110 names it, shell row:15 has no App Links, assetlinks only in row:18 for passkey | shell |
| P5/P8 (section 3) | Join check; wrong, expired, used code messages | server | server redeem routes.rs:1793-1802, tries limit md-identity invite.rs:10 (5); UI states md-x-dui-join row:13 | no |
| P7 (section 3) | New code replaces old; 10 minutes | server | create_invite routes.rs:1866-1878 (older stops working), INVITE_TTL_S routes.rs:1452 | no |
| device sync (all steps) | Banners and live positions reach the other phone | both | sync on open, after writes, every 15 min, no push: INTEGRATION-PLAN.md:280 (the video shows instant banners and a live map) | shell |

## Gaps

1. **driver-backend (steps 4, 6, 7, 9, 12, 14, 15, 19, 20, 23)**: every driver view answers notBuilt and every command not_built: crates\md-ffi\src\x_app.rs:452-471; DUI:109 ("today none exist"); no build-plan row builds K-D1/K-D2 (rows md-x-dui-* own only prototype\driver-ui, DUI:126-130). The 5 dui rows are UI on stand-in data only.
2. **server, typed code (step 3)**: the server accepts only the full QR text `mdinv1.<household hex>.<code>`: routes.rs:1781-1782 ("a bare code cannot say which household it is for"); `parse_qr` md-identity invite.rs:93-103. A typed 4+4 code has no household. Needs a lookup of a bare code among live invites across households, with a per-device tries limit (DUI:111). Not in any row.
3. **server, code format (step 2, 3)**: the server code is 10 characters from a 32-letter-and-digit alphabet (routes.rs:1454, :1625-1629), not 8 digits. Q1 (8 digits, shown 4+4) needs `random_code` and `valid_code` (invite.rs:29-31, letters allowed) changed.
4. **owner-ui, the invented code (step 2)**: prototype\owner-ui\js\pages\setup.js:131-135 (`newCode()`: 6 random digits) and :357 (`mem.invite.code = newCode()`, then `cmd('invite_driver')` at :360 with its answer unused); the code is shown spaced 3+3 at :136, :266 and its QR drawn from it at :268. The real code returns as the `id` of the invite_driver answer (crates\md-ffi\src\x_app.rs:257; it is the QR text, device.rs:561). The page shows neither the server's code nor the full QR text. The stub does the same (ffi-stub.js:150-152, 3+3 digits).
5. **owner-ui, missing owner pieces (steps 24-27)**: no "Send statement" command or text, no "propose a goal" command (page shows goals only, money.js:147-154, :847-854), no Thank-you page or command (case-insensitive grep of prototype\owner-ui finds no "thank"), no League row. COMMAND_NAMES lib.rs:63-93 holds none of them. Also "Setup complete" and "Show the invite code" texts have no match (flow file lines 123, 131).
6. **shell, device acts (steps 5, 8, 10, 11, 13, 14, 21, 22, P3)**: android-shell row:15 does not mention `MDNative.act` (K-D3, DUI:105): in-app camera (`photo`), `face_frames`, `ask_permission`, `open_maps`, `call_owner`, `whatsapp_owner`, `share_file`, `open_vendor_battery`; only invite "QR scan" and the Blob export are covered. DUI:110 lists these as what the shell must do, but the row was not amended. Also missing from the row: duty foreground location service (DUI:110), App Links for the join link (DUI:110), notifications and runtime permission asks, camera and location manifest permissions. The md-x-dui-shell row:16 builds only the 300 ms stub of the acts.
7. **shell, live feel (device sync)**: INTEGRATION-PLAN.md:280 says no push, sync every 15 minutes; the video shows banners and a live map arriving at once (steps 4, 11, 12, 17, 18). Without push or a foreground sync, nothing arrives inside the video's timing.
8. **other, traffic alert (step 18)**: I did not find what creates "Closure near School" for both phones (flow file section 6 item 14 also asks). Not traced; could be a server rule not yet built.
9. **other, league (step 27)**: deliberately not built (DUI:61, DUI:140). The user asked that everything in the app be there; this is the one step with a recorded decision to leave out.

## Contradictions of the flow file with settled points

- Steps 2, 3 and sections 3 P2, P3, P4: 4-digit code "4 7 1 9" (flow file lines 27, 28, 68). Settled Q1: 8 digits shown and typed 4+4. Not a conflict if the flow is read as presentation; the prototype it came from (showcase) shows 4.
- Steps 8 and 22 and section 3 P11: the video shows "Face enrolment code" in the owner chain and a face check on day 26 (flow file lines 38, 52). Settled D5: face checks off by default; DUI:74 shows face-enrol only when on. The video shows face checks as on.
- Step 20: "Rs 800 proposed / Deducted only if you confirm" (flow file line 50). INTEGRATION-PLAN.md section 16 item 5 (line 397): no proposed amount shown, the owner types the amount (user question U-1 pending).
- Step 23: the driver sees nine figures and no score (flow lines 53, 102); consistent with DUI:96. Not a conflict; noted because the owner ring "64 to 82" has no DriverApp source.
- Section 3 P3 and step 3: the video shows no link; settled plan has an invite link (DUI:110) and the QR carrying the full code (INTEGRATION-PLAN.md:285). Additions, not conflicts.
- WebView (plan 8.1): flow file silent; no conflict.

DONE 21:54
