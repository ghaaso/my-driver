<<<<<<< HEAD
# md-x-dui-duty handback

Unit md-x-dui-duty (kind build, Sonnet), branch `u/md-x-dui-duty`, copy `C:/my-driver-work/units/md-x-dui-duty`. Built from build 0e1ac3e; `build` (b03ed93, with the shell, pay and me rows landed) is merged into the branch and the check was re-run on the merged result.

## Built (three files, all new, nothing else touched)

- `prototype/driver-ui/js/pages/duty.js`: pages `duty`, `trip`, `errand`, `fuel`, `checklist`, `face-check`, `emergency` (all on the Duty tab), English and Urdu (Urdu is a draft; every string is an `{en, ur}` pair, exported as `MD.dutyStrings`).
- `prototype/driver-ui/data/stand-in-duty.js`: views `duty, trip, errand, fuel, checklist, face-check, emergency` and commands `duty_start, duty_end, trip_answer, place_add, parking_photo, errand_step, fuel_record, odometer_record, checklist_answer, checklist_finish, face_check, emergency` registered in `MD_STUB_VIEWS` / `MD_STUB_CMDS`, with the shape header (K-D1/K-D2) at the top of the file.
- `prototype/driver-ui/test/duty.test.mjs`: ids dui_duty_001-005.

### Pages and states

- `duty` (DRIVER-UI 4 rows 7-10): status block with the 6 values (off work day: big Start duty; off rest/leave day: marked "Rest day"/"Leave day", Start duty offered; on: End duty with the persistent-notification text "My Driver · On duty / Location is being recorded"; on, location off: "Turn on location" (act `ask_permission`); on past the cap: "open too long" with End duty; consent needed: "Give consent" opens `consent`); neutral "Not known yet" with no act while the view is unknown; after End duty the "Today 7 h 40 / 62 km" figures. One task card with the most urgent open item (sorted by `urgency`, ties keep the view's order) and "+N more" that opens the list and "Show less" that closes it; a "Nothing to do now" card. Notices row: the latest of alert ("Closure near School ... Until 19:30") and finding ("Your owner is finding you · Shown the whole time · 15 min"), no act. Vendor battery row only on evidence ("Your phone stopped duty at 11:20 · Let it keep running" -> act `open_vendor_battery`). A collapsed "Prototype only · simulate" strip (stub mode only) makes every state appear.
- `trip` (row 11): prompt (Start trip primary, Not a trip), running (drawn map block, "Home → School", "Driving", Directions through act `open_maps`), arrived ("Arrived · School · 6.4 km · 22 min", optional "Add a parking photo", "Save this place" -> pending review text, far-arrival warning that never blocks).
- `errand` (row 12): exactly one primary button per state (Accept; On my way; I have arrived; Done with Waiting secondary; Done while waiting), five step dots, "Can't do it" opens four fixed reasons (no free text), closed states state which (done / could not do / cancelled) with no primary; Directions while accepted / on the way.
- `fuel` (row 13): three photo tiles (Pump display, Odometer, Receipt; in-app camera act `photo {kind, guide}`), the next missing photo is the one primary, "Confirm · from the photos" with four figures (litres, price, amount, odometer km) read from the photos with a caption saying which photo, or an empty field; Full tank switch; Confirm is refused while a photo is missing (names the missing ones, sends nothing) and accepted with any figure empty (sent as `null`, never 0); a duplicate answer shows the warning and "Confirm anyway". `mode: 'odometer'` (params `{mode:'odometer', when:'start'|'end'}`) is the same page with one shot and one figure, sending `odometer_record` (the duty task "Take the odometer reading" opens it).
- `checklist` (row 14): steps one by one (check Yes/No, choice buttons, number field, photo), forward only, Skip this step, a step list with marks, Finish always available (secondary until every step is answered, then primary); Finish with gaps shows "Finished with gaps" and lists the open steps; all answered shows "Finished".
- `face-check` (row 15): the 2-3 moves listed, Start (act `face_frames`), then Verified / "Try again · N tries left" / locked ("Your owner has been told. You can keep working." + Call owner).
- `emergency` (row 16): "What happened?" with Accident / Breakdown / Other as three equal buttons (no quiet primary), result "Your owner has been told / Time and position were sent" + Call owner, or offline "Saved on your phone ... You can still call your owner" + the saved line; off duty the page shows no kinds, only Call owner. The red Emergency button sits in the Duty top bar through the shell's page `action()` slot on duty only (on all Duty pages except `emergency` itself).
- Every act that is saved offline shows "Saved · sends when online" (toast on the act and a status line on the page). Camera, maps, dialer and vendor screens go through `MD.act` (K-D3); a cancelled or refused act changes nothing.

## Check

Command: `node prototype/driver-ui/test/duty.test.mjs` (run from the copy root), no npm, no network, no Rust.

Result on the merged tree: exit code 0, "all checks passed (dui_duty_001-005)":
- dui_duty_001 ok (Start duty / End duty / consent needed / location off / rest day / past cap / neutral / offline)
- dui_duty_002 ok (most urgent task + "+N more", notices latest wins, phone row only on evidence)
- dui_duty_003 ok (errand one primary per state and the next errand_step; also trip and face-check sequences)
- dui_duty_004 ok (fuel Confirm refused with a photo missing, accepted with an empty figure, duplicate; odometer mode)
- dui_duty_005 ok (checklist Finish with a pending step -> done with gaps; Emergency absent off duty, present on duty, queued variant; Urdu draft coverage)

The test loads the real driver shell, the stub bridge with its sample acts, `stand-in.js`, the owner components and the three files of this row on a fake DOM in the order of `index.html`, so it also exercises the shell's page `action()` slot and `MD.act`. Also run on the merged tree: `shell.test.mjs`, `me.test.mjs`, `pay.test.mjs` all exit 0.

Check shown failing once (a copy outside the repo, one deliberate wrong value: the errand label for state accepted changed from "On my way" to "Accept"): exit code 1, `FAIL dui_duty_003 ... primary label in accepted: got "Accept" want "On my way"`; restored (the repo files were never changed for this). Fifteen further deliberate breakages of the pages and of the stand-in (sorting, latest notice, fuel refusal, empty figure as 0, consent check, skipped errand step, Finish not sent, emergency always shown, offline toast, duplicate warning, two primaries) were each caught by at least one of the five ids.

## Deviations and reading of the row

- "Location off" also offers a tertiary "End duty" under the primary "Turn on location", so the driver is never stuck (the row says one button; the one primary is unchanged).
- The trip prompt / running trip is a task kind `trip` on the task card beside errand, checklist and capture (face check = `face`); DRIVER-UI row 8 lists four kinds, the running trip needs a way back to the trip page.
- Odometer capture reuses the `fuel` page (`mode: 'odometer'`) instead of a page of its own (the row names seven pages).
- Most urgent order in the stand-in: face check, trip, errand, odometer reading, checklist (so the first card after Start duty is the odometer reading, as DRIVER-UI section 3 item 8 says, with the checklist as "+1 more").
- No confirmation sheet on End duty and on the three emergency kinds (the video taps straight through; an emergency must not wait).

## Not built / outside the row

- Nothing of the pages `join`, `profile`, `status`, `allow`, `consent`, `contract`, `face-enrol` (the join row). The consent act on `duty` calls `MD.go('consent')`.
- No league, no owner UI changes, no CSS (only the shell's `md-d-*` pieces and the owner classes are used), no Rust.
- The "+N more" list state, the offline reasons chooser and the checklist cursor live in the page module; they reset when the page is reloaded (prototype).

## Alignment points for the orchestrator (no action needed in this unit)

1. `permission_answer {which, allowed}` belongs to the join row; `stand-in-duty.js` registers a fallback only when it is absent at load (index.html loads join before duty). Location on/off is read from `W.setup.permissions.location` and consent from `W.setup.consent`; the join stub should write those keys (the stand-in world already has them).
2. The stand-in writes `W.onDuty` and `W.badges.duty` (number of open duty items) and keeps its state in `W.duty`.
3. The act answers are read as the shell's stub gives them: photo `{ok, kind, uri, hash, read}` (photo id = `uri`), `ask_permission {ok, which, granted}`, `face_frames {ok, frames, passed}`. A real shell answer that names the photo `photoId` also works.

## Stand-in shapes (the piece's header, copy of the top of `data/stand-in-duty.js`)

Views (K-D1, `MD_STUB_VIEWS[id] = fn(W, params)`):
- `duty` `{neutral, driver:{name}, shift:{start,end}|null, dayKind:'work'|'rest'|'leave'|null, date, status:null|'off'|'offRest'|'on'|'onLocationOff'|'onPastCap'|'consentNeeded', since, hoursOpen, today:{min,km}|null, tasks:[{id,kind:'errand'|'checklist'|'capture'|'face'|'trip',title:t,sub:t,urgency,go:[page,params]}], notices:[{kind:'alert'|'finding',at,title?,body?,until?,minutes?}], phone:null|{stoppedAt}, queued, offline}`
- `trip` `{state:null|'prompt'|'running'|'arrived', id, from:{name:t}, to:{name:t}|null, fix:{lat,lng,label}, km, min, parked:null|{photo:true}, arrivedPlace:{name:t,known}|null, far, placeSaved:'none'|'pending', queued}`
- `errand` `{id, state:null|'requested'|'accepted'|'en_route'|'at_place'|'waiting'|'done'|'abandoned'|'cancelled', place:{name:t,address,lat,lng}, at, steps:[{state,at}], reason, queued}`
- `fuel` `{mode:'fuel'|'odometer', when:'start'|'end'|null, vehicle:{name}, lastOdometerKm, shots:[...], duplicate, queued}`
- `checklist` `{id, title:t, state:null|'in_progress'|'done'|'done_with_gaps', steps:[{id,label:t,type:'check'|'choice'|'number'|'photo',options?,unit?,answer,photoId?}], queued}`
- `face-check` `{state:null|'due'|'passed'|'tryAgain'|'locked', moves:['left'|'right'|'up'|'blink'], attemptsLeft, queued}`
- `emergency` `{onDuty, last:null|{kind:'accident'|'breakdown'|'other', at, queued}}`

Commands (K-D2, `MD_STUB_CMDS[name] = fn(command, W)` returning effect view ids; a refusal throws an Error with `.variant`):
- `duty_start {}`, `duty_end {}`, `trip_answer {id, answer:'start'|'not_trip'}`, `place_add {tripId,name,lat,lng}`, `parking_photo {tripId,photoId}`, `errand_step {id,to,reason?}`, `fuel_record {shots:{pump,odometer,receipt}, figures:{litres,price,amount,odometerKm} (null = left empty), full, confirmDuplicate?}`, `odometer_record {when,km,photoId}`, `checklist_answer {id,stepId,answer,photoId?}`, `checklist_finish {id}`, `face_check {moves,frames,ref?}`, `emergency {kind}`.
- Refusals: `consent_needed, not_paired, photo_missing, duplicate, bad_transition, bad_reason, not_on_duty, bad_kind, locked, not_found`.
- Prototype only: `dd_event {kind}` (never queued) and `window.MD_DUTY_PROTO {kinds, event(kind)}` for the strip on the duty page.

DONE 2026-12-09 22:06 +0500
=======
# md-x-dui-join handback

Unit md-x-dui-join, branch `u/md-x-dui-join`, build helper (Sonnet). Copy: `C:/my-driver-work/units/md-x-dui-join`.
Skills read: ux-designer (look-up only) and web-design-guidelines (SKILL.md and its references/command.md); no others.

## What was built (the row's three files, all new)

- `prototype/driver-ui/js/pages/join.js`: pages `join`, `profile`, `status`, `allow` (which = notifications | location | battery), `consent`, `contract`, `face-enrol`. All `tab: null`, titles `{en, ur}`, every string `{en, ur}` (Urdu is a draft; the shell shows its draft line).
- `prototype/driver-ui/data/stand-in-join.js`: views `join`, `profile`, `status`, `consent`; commands `join`, `send_profile`, `permission_answer`, `consent_decide`, `contract_sign`, `face_enrol` (+ stand-in only `demo_owner_decision`, `demo_face_checks`). Shapes are documented in its header (K-D1/K-D2).
- `prototype/driver-ui/test/join.test.mjs`: dui_join_001-005 as in the row, plus two merged-result checks 006 and 007 (see below).

States built, per page (DRIVER-UI sections 3 A and 4 rows 1-6, DEMO-VIDEO-FLOW steps 1-9 texts):
- `join`: CODE_LEN boxes (read from `MD_STANDIN.CODE_LEN`, shown in groups of four, 8 = "4719 2058"), numeric keypad, auto-advance, backspace goes back, paste fills all, `?code` / invite link (`https://mydriver.cc/join/<code>`, `mdinv1.<hh>.<digits>`) fills the boxes, Scan QR = act `scan_qr`, "English · اردو" switch. Six states: incomplete, ready, checking, wrong with tries left, "This code no longer works. Ask your owner for a new one." (expired, used, replaced, locked: one message), no network (digits kept, retried every 4 s by itself, digits come back from the view after a restart). Join is off until full, and the line under the boxes says why.
- `profile`: five tiles (NIC front, NIC back, Licence, Selfie, Photo) with empty / taken / retake advised (Keep it), "Photos · 3 of 5", three fields filled from the photo reader or typed with the format shown (a refused format stays empty with the format named), Send names the missing items until all five are taken, then `send_profile`; declined banner with Call owner.
- `status`: waiting, new phone waiting, accepted (continues to allow notifications after 1.5 s), declined (returns to profile with tiles and fields kept after 1.5 s, or at once with Send again), unknown (neutral, no guess); checks every 3 s while open; "Saved · sends when online" when queued.
- `allow` x3: video texts, Allow and Not now of equal weight (both secondary), Not now never blocks and sends no system dialog; order notifications, location, battery, then consent.
- `consent`: three switches all off, location-off note, contract row, Accept; `contract` (clauses readable, accept, back to consent); `face-enrol` (4-digit owner code, 3 moves, up to 5 frames when the act asks for more, enrolled, failure after 3 tries with manual check-in), reached only when `consent` view says `needFace`.

## Check

`node prototype/driver-ui/test/join.test.mjs` -> exit 0, "all checks passed (dui_join_001-007)", run from the copy after `git merge build` (build tip at that time already held the shell, pay and me rows; "Already up to date" on the second merge).
- dui_join_001 ok, 002 ok, 003 ok, 004 ok, 005 ok (the row's ids).
- dui_join_006 ok (extra): loads the shell row's real `data/ffi-stub.js` and `data/stand-in.js`; the whole pairing through them, including the Offline button (join refused, digits kept, joins by itself when Online is back) and the snapshots fresh / joining / waiting / ordinaryDay. Skips with a printed `skip` line if those files are absent.
- dui_join_007 ok (extra): the shell row's real `js/shell.js` `MD.act` (a Promise) fills the boxes from a scan, takes photos, answers permissions; no native bridge gives the "Could not scan" toast.
- Other driver-ui checks on the merged tree: shell 001-006, pay 001-004, me 001-004 all pass; owner `bridge.test.mjs` 001-005 passes.
- Check shown failing (before trusting it): (1) the expected dead-code message changed to a wrong wording: dui_join_002 and 006 failed, restored; (2) the Accept button made to send all purposes: dui_join_005 failed ("only the switched-on purposes: got [location, photos, pay]"), restored on the final file; (3) Not now made to do nothing: 005 and 006 failed; (4) the stand-in not counting a wrong try: 002 and 006 failed. Each restored and re-run green.
- Not done: nothing was seen in a real browser or on a phone (fake DOM only, no emulator, as ordered); look relies on the shell's `md-d-*` styles and the owner tokens. Review of the look is the user's.

## Deviations and judgement calls (all inside the three files)

1. **Reuse of the shell row's CSS.** The pages use the shell's shared `md-d-*` pieces (hero, code boxes container and gap, tiles, fields, chips, switch rows, dots). The code boxes are one real input per digit (class `md-d-code__box dj-box`) instead of the shell's single overlay input, because the row asks for boxes with auto-advance. A very small `<style data-piece="join">` is injected by the page for what the shell CSS lacks (box input overrides, switch row as one button, spinner).
2. **Accept also accepts the contract.** `consent_decide {purposes}` is sent first, then `contract_sign` if the driver did not already accept it on `contract` (the video shows Accept straight after the switches and the owner's chain then reads contract accepted). The page says so under the Accept button.
3. **`join` command extras:** `{cmd:'join', code}`; when the digits came from a scan or an invite link the full invite travels too (`invite: 'mdinv1.<hh>.<digits>'`, dropped as soon as the digits are edited).
4. **Tries left come from the `join` view** (`triesLeft`), because the stub's K2 envelope carries only ok, error, effects, queued; an envelope that carries `triesLeft` itself is used first; with neither, the line says "This code is not right. Check the digits." with no number.
5. **`send_profile {photos, fields}`**: photo kinds are the K-D3 names `nic_front, nic_back, licence, selfie, photo`; the draft (taken photos, typed fields) lives in the page's memory and, after a restart or decline, comes back from the `profile` view (`tiles`, `fields`, `declined`). K-D2 has no per-photo command, so a live backend must either return this draft in the view or keep it in the page: **for the orchestrator** (backend row note).
6. **CODE_LEN is strict:** no fallback; a missing `MD_STANDIN.CODE_LEN` throws and the shell shows its "Couldn't open this page" placeholder (tested).
7. **Device acts** go through the shell's `MD.act` when present, else `MDNative.act` + `MD_actDone`, else `MD_FFI.act`; no device = `{ok:false}` and the page carries on (Allow counts as not allowed, scan says type it).
8. **Stand-in only extras:** the join page lists sample codes under the boxes when the view has `demo`; status page has "Owner accepts (demo)" / "Owner declines (demo)"; consent page has "Face checks are on (demo)". The owner accepts by itself on the 3rd check (about 9 s). The stand-in also sets `MD_FFI.proto.actAnswers.photo` (only if nobody has) so the first licence photo advises a retake; every other answer equals the shell's sample.
9. The stand-in keeps pairing facts in the shell's world (`W.stage`, `W.setup.{joined, profile, permissions, consent, contract, faceNeeded}`, `W.invite.{code, state, triesLeft}`) and the rest in `W.join`.
10. Test ids 006 and 007 are extra to the row; they read the shell row's files (read only) when present.

## Stand-in shapes (header of data/stand-in-join.js has the full text)

Views: `join {triesLeft, pendingCode, demo[]}`, `profile {tiles{kind: empty|taken|retake}, fields{nic,licence,expiry}, declined}`, `status {state: waiting|new_phone|accepted|declined, queued, owner, demo}` (null before a profile was sent), `consent {purposes[{id,on}], contractSigned, needFace, contract{version, clauses[{en,ur}]}, demo}`.
Commands: `join {code, invite?}` (errors `wrong_code`, `code_dead`, stub's `offline`), `send_profile {photos, fields}` (error `missing`), `permission_answer {which, allowed}`, `consent_decide {purposes}`, `contract_sign`, `face_enrol {code, frames}` (errors `bad_code` for 0000, `bad_capture` for 9999).

DONE 2026-12-09 22:05
>>>>>>> build
