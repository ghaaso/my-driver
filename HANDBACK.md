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

DONE 2026-12-09 22:10 +0500
