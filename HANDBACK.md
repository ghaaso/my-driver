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
