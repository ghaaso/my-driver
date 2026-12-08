# P51 driver sketches and scenarios (extraction)

Files read: S = `prototype\showcase\js\screens.js` (lines 52-80 via grep, 300-650 in full); P44 = `docs\design\scenarios\P44-driver-scenarios.md` (all 1651 lines); P42b = `docs\design\scenarios\P42b-check-driver.md` (all 168 lines). One extra hop: `prototype\showcase\js\scenes.js` (grep of `'d-` lines) for what follows each action; marked [scenes]. No judgement is given. Ids starting `driver`: none exist as screen ids (S:127, S:158, S:167 use `data-k="driver"` on owner screens only).

Driver tab bar: S:65 — `var DRIVER_TABS = [['duty','Duty','car'],['pay','Pay','wallet'],['me','Me','people']]`. S:361 comment: "Driver screens are illustrative" (S:451).

## (1) d-* sketches (24 screen ids, S:319-S:647)

Screen ids in order: d-join S:319, d-profile S:328, d-status S:338, d-perm S:348, d-consent S:358, d-duty S:368, d-trip S:379, d-errand S:387, d-cam S:398, d-fuel S:409, d-deduction S:421, d-pay S:431, d-check S:528, d-leave S:537, d-alert S:544, d-sos S:551, d-face S:561, d-driving S:569, d-ask S:577, d-expense S:586, d-goal S:597, d-progress S:607, d-rewards S:616, d-league S:627. (S:318 header: "DRIVER (illustrative)"; S:527 "driver (illustrative)".)

### d-join — S:319
- Title: "Join a household" (S:322). No tab bar (no `tabs`).
- Elements: lead "Enter the owner’s code" (S:323); four code boxes b1-b4 filled from `p.code` (S:323); sub "The owner shows it in person" (S:324); button "Join" (data-k join); secondary button "Scan QR" (S:324).
- Actions: [scenes] S:40/49: d-join then d-profile at scenes.js:57/68 (join -> profile).
- Data shown: owner's code only.

### d-profile — S:328
- Title "Your profile", tab me (S:331).
- Elements: five photo tiles: "NIC front", "NIC back", "Licence", "Selfie", "Photo" (S:329; keys nic, nic2, lic, selfie, photo) plus one hidden spacer tile (S:332); fields NIC "35202-1234567-1", Licence "LHR-0425-8891", Expiry "14 Mar 2029" (S:333); button "Send to owner" (key send, icon send) (S:334).
- Action: send -> [scenes] scenes.js:74 d-status stage waiting.

### d-status — S:338
- Title "Profile", tab me (S:341).
- Elements: round icon (hourglass neutral, or check green when accepted) and lead "Waiting for the owner" or "Accepted" (S:343-344). No buttons.
- Props: stage waiting / accepted. [scenes] scenes.js:74 waiting, :82 accepted (then goes to d-perm at :91).

### d-perm — S:348
- Title "Allow", tab duty (S:352).
- Three variants (S:350): notif = bell, "Notifications", "Reminders and notices"; loc = pin, "Location", "Only while you are on duty, even when the app is closed"; batt = battery, "Keep running", "So duty is not stopped by the phone".
- Buttons: "Allow" (key allow), secondary "Not now" (S:354).
- [scenes] scenes.js:91-96: notif -> allow -> loc -> allow -> batt -> allow -> d-consent.

### d-consent — S:358
- Title "Your consent", tab me (S:361).
- Elements: three toggle rows: "Location during duty" (c1), "Photos for fuel and expenses" (c2), "Pay records" (c3) (S:359); card with doc icon "Monitoring contract" / "Read and accept" (S:363); button "Accept" (key accept) (S:364).
- [scenes] scenes.js:96-103: then d-duty off.

### d-duty — S:368
- Title "Duty", tab duty (S:376).
- Elements: row with name "Imran", line "Shift 08:00" (off) or "Monday"/`p.line` (on) and mark "Off duty" (neutral) / "On duty" (ok) (S:370); big duty button "Start duty" (car icon) / "On duty" (check) (key duty) (S:371); when on: ongoing notice "My Driver · On duty" / "Location is being recorded" (key ongoing) (S:372); when `finding`: warn card "Your owner is finding you" / "Shown the whole time · 15 min" (key finding) (S:373); when `summary`: card "Today" with "7 h 40" Hours and "62 km" Distance (S:374); when `end`: secondary small button "End duty" (key end) (S:375).
- Actions [scenes]: tap duty (scenes.js:114, :274 -> on, line 'Tuesday'); end -> summary (scenes.js:255-257); finding variant scenes.js:221-225; entry to d-trip at scenes.js:130, d-errand :157, d-check :194, d-alert :238, d-sos :240.

### d-trip — S:379
- Title "Trip", tab duty (S:381).
- Elements: map 460 px high with ring (S:382); card with line "Home → School" (`p.line`, key tripline), sub "Trip running" (`p.sub`, key tripsub), mark "Driving" (info) or "Arrived" (ok) (S:383).
- No buttons. [scenes] scenes.js:130.

### d-errand — S:387
- Title "Errand", tab duty (S:391).
- Elements: card "Pharmacy, Gulberg" / "11:30" with errand icon (tone info, ok when done) (S:392); centered mark by state: "New errand" / "Accepted" / "On the way" / "At the pharmacy" / "Done" (S:389, S:393); one primary button by state (S:388): requested -> "Accept" (accept); accepted -> "On my way" (go); en_route -> "I have arrived" (arrive); at_place -> "Done" (done); done -> no button, "Finished" with check (S:394).
- [scenes] scenes.js:157-164: each tap advances to the next state.

### d-cam — S:398
- Title "Fuel fill", tab duty (S:403).
- Elements: camera frame with label by `what`: "Pump display" (LCD "LITRES 28.40 RS 8,236"), "Odometer" (LCD "KM 048,617"), "Receipt" (slip text "PETROL 28.40 L @ 290.00 TOTAL 8,236.00") (S:399-401); shutter button (key shutter) (S:405); flash (S:404).
- [scenes] scenes.js:174-178: pump -> odo -> receipt, then d-fuel at :180.

### d-fuel — S:409
- Title "Confirm", back arrow, tab duty (S:411).
- Elements: card "From the photos": Litres 28.4, Price Rs 290, Amount Rs 8,236, Odometer 48,617 km (S:412-416); marks "Full tank", "3 photos" (S:417); button "Confirm" (key confirm).
- [scenes] scenes.js:180.

### d-deduction — S:421
- Title "Pay notice", tab pay (S:423).
- Elements: urgent card "Deduction" "− Rs 800" "Late start · Tue" (S:424); card "Evidence" with timeline 08:00 "Shift starts", 08:15 "Grace ends", 08:42 "Duty on" (S:425); card with language switch "English" / "اردو" and text "Your duty started 27 minutes after the shift. Your owner confirmed a deduction." (S:426); mark "Delivered" (key seen) (S:427). No buttons.
- [scenes] scenes.js:287.

### d-pay — S:431 (title "Pay", tab pay, S:447); five stages
- sofar (S:433-435): card "Pay so far" "Rs 54,200" "1–30 Dec · net"; card lines "Base pay" Rs 55,000, "Late start" − Rs 800.
- notice (S:436-438): card "Payment from your owner" "Rs 54,200" "Bank · ••• 4821 · today"; buttons "Received" (received), secondary "Not received" (notrec).
- received (S:439-440): "Received", "Rs 54,200 · Bank".
- statement (S:441-443): card "Statement · 1–30 Dec" Earned Rs 55,000, Deductions − Rs 800, Paid Rs 54,200; buttons "Confirmed" (confirmed), secondary "Not confirmed".
- confirmed (S:444-445): "Confirmed", "Statement 1–30 Dec".
- [scenes] scenes.js:344 sofar, :355 notice, :356 received tap, :363 statement, :364 confirmed tap.

### d-check — S:528
- Title "Before trip", tab duty (S:531).
- Elements: four steps with checkbox: "Tyres look fine" (Check), "Fuel is enough" (Choice), "Odometer 48,617" (Number), "Dashboard photo" (Photo) (S:529); button "Finish" (fin), or "Finished" with check when `done` (S:533).
- [scenes] scenes.js:194-196: fin tap -> done:true.

### d-leave — S:537
- Title "Leave", tab me (S:541).
- form (S:539): label "Which days": chips "Fri 3 Jan", "Sat 4 Jan", "Sun 5 Jan"; label "Kind": chips "Casual" (selected), "Sick"; button "Send" (send).
- sent/ok (S:540): card "Leave · Fri 3 – Sat 4 Jan" / "Casual" with mark "Waiting for your owner" (info) or "Approved" (ok); when ok text "Approved leave does not break your streak."
- [scenes] scenes.js:199 form, :201 send -> sent, :207 ok.

### d-alert — S:544
- Title "Traffic", tab duty (S:546).
- Elements: warn card "Alert", "Closure near School", "Your 17:00 pickup may be late", mark "Until 19:30" (S:547). No buttons. [scenes] scenes.js:238.

### d-sos — S:551
- Title "Emergency", tab duty (S:554).
- pick (S:555-556): lead "What happened?"; three big buttons "Accident" (sos-acc), "Breakdown" (sos-brk), "Other" (sos-oth).
- sent (S:557): green check, lead "Your owner has been told", sub "Time and position were sent"; secondary button "Call owner".
- [scenes] scenes.js:240 pick, :242 sent. Owner counterpart o-sos S:484 (data, not driver).

### d-face — S:561
- Title "Face check", tab duty (S:564).
- Elements: oval with instruction by stage (S:562): ready "Look at the camera"; turn "Turn your head left"; smile "Now smile"; pass "Verified" (check icon, pass style). No buttons.
- [scenes] scenes.js:325-328: ready -> turn -> smile -> pass.

### d-driving — S:569
- Title "My driving", tab me (S:571).
- Elements: card "This week · your own figures": Distance 312 km; Moving time 14 h 20; Top speed 84 km/h; Over the limit 3 %; Speeding episodes 2; Harsh braking /100 km "4.1 · avg 2.3"; Harsh acceleration /100 km "1.2 · avg 1.4"; Harsh cornering /100 km "0.8 · avg 0.9"; Speed variation Low (S:572); text "Each figure is beside your own average of the last 4 weeks." (S:573). [scenes] scenes.js:335.

### d-ask — S:577 (advance; title "Advance", tab pay, S:580)
- form (S:581): card "Available now" "Rs 22,000" "Of your pay so far"; label "How much"; chips "Rs 10,000", "Rs 15,000", "Rs 20,000"; button "Ask" (send).
- sent/ok (S:582): card "Rs 15,000" / "Advance request" mark "Waiting for your owner"; or "Taken from your December pay" mark "Approved".
- [scenes] scenes.js:299 form, :301 send -> sent, :307 ok.

### d-expense — S:586 (title "Expense", tab pay, S:589)
- form (S:590-592): label "What for", chips "Parking" (selected), "Toll", "Other"; card Amount "Rs 1,200" with "Receipt" photo tile; segmented "Out of pocket" (selected) / "From the float"; button "Send" (send2).
- sent/ok (S:593): "Rs 1,200" / "Parking · receipt photo attached" mark "Waiting for your owner" or "Approved"; ok adds "Paid back in the next pay run."
- [scenes] scenes.js:308 form, :309 send2 -> sent, :315 ok.

### d-goal — S:597 (title "A goal", tab me, S:599)
- offer (S:601-603): info card "From your owner" "Clean on-time days" "Target 24 of 26 scheduled days"; card "Reward if reached" "Rs 3,000" "Paid after the week closes and the review window"; text "The rules were fixed before the period began. You can read them any time."; buttons "Accept" (accept), secondary "Not now".
- accepted (S:600): green check "Goal accepted".
- [scenes] scenes.js:380 offer, :381 accept -> accepted.

### d-progress — S:607 (title "My progress", tab me, S:609)
- Elements: card "This week" with ring score (`p.num`, arc), rows "Your baseline" "74 · provisional", "Against your baseline" "+4" (S:610); card "Clean on-time days" / "Goal: 24 days · Rs 3,000" with "`days` / 24" and progress bar (S:611); streak card "`streak` days in a row" / "1 freeze day left this month" (S:612). [scenes] scenes.js:384.

### d-rewards — S:616 (title "My rewards", tab pay, S:619)
- Elements: per row card with gift icon, title, sub, amount and mark (S:620); if empty: "No reward yet. Your goal is on the Me tab." (S:621); secondary small button "Read the rules" (S:622).
- Rows shown in [scenes] scenes.js:400-415: "Goal: clean on-time days" Rs 3,000 labels Pending ("Waiting for the review window"), Payable ("Review window closed"), Approved ("Paid in the pay run"); "Thank-you" "Careful in the rain" Rs 1,000 Paid.

### d-league — S:627 (title "League", tab me; tagged "Next release", S:452, S:631, S:643)
- optin (S:628-634): "Weekly league" / "Drivers from other homes", tag "Next release"; text "Anonymous. Off until you join. Leave any time. Nobody sees your name, home or photo."; toggle "Join the league" (opt); button "Join" (join).
- ranking (S:636-646): tier card "Silver" "Top 30 % this week" "Gap to the next place: 2", tag "Next release"; seven rows of handles around position `pos` (default 9; me = "AmberHeron · you"; handles list S:626); toggle "Share my tier with my owner" (share).
- [scenes] scenes.js:425 optin, :428 pos 9, :430 pos 8.

Owner screens that mention the driver (not d-*): home Driver card with buttons call, wa, find, errand (S:158); mode order list (S:167); role tiles "Owner"/"Driver" (S:127).

## (2) P44 scenarios (80). Citation base: P44:<heading line>. "Steps" = what the driver does today with no app (field 4); "Needs" = definition lines the scenario cites (field 8) since P44:5 says "Nothing here designs a screen"; "Edge" = problems named (field 5) with DRV-P ids.

P44 header facts: scenarios are hypothetical, model-written (P44:3); fields order (P44:21); scenarios "not in the definition" whole: S017, S034, S046, S074, S079 (P44:51); in part: S015, S022, S031, S032, S033, S045, S047, S070, S072, S073, S075, S076, S037 (P44:52).

- DRV-S001 First day: joining a household (P44:69). Steps: meets owner, names referee, hands NIC/licence copies, agrees terms aloud, shown car/keys/places, saves numbers, trial period. Needs: DEFINITION.md:583 PROF-001, :584 PROF-002, :591 PROF-009, :527 PRV-024. Edge: terms remembered differently; owner holds copies, cannot check licence; no say over copies; trial end unwritten.
- DRV-S002 Understanding what is watched (P44:90). Steps: learns expectations from remarks; hears complaints with no basis; rules announced once. Needs: :527 PRV-024, :507 PRV-004, :508 PRV-005, :509 PRV-006, :511 PRV-008. Edge: rules appear after a break; cannot tell what owner knows; owner cannot say rule was told.
- DRV-S003 First-time setup on own low-cost phone (P44:107). Steps: phone used for calls/WhatsApp; asks child/friend for help; settings changed at random. Needs: :253 MOV-039, :254 MOV-040, :364 FACE-14, :603 DRIVE-005, :41 A3. Edge: language reading, work cost of own phone/data, battery saver kills background.
- DRV-S004 First face-check enrolment, and refusal (P44:124). Steps: no face recording today; can only say he dislikes a practice. Needs: :352 FACE-02, :353 FACE-03, :357 FACE-07, :517 PRV-014. Edge: owner cannot be sure who drives; no formal way to say no; face use unexplained.
- DRV-S005 Licence expires or is renewed (P44:140). Steps: notices date or not; asks day off; queues and pays; shows new card if remembers; lapse found at police stop. Needs: :585 PROF-003, :584 PROF-002, :145 D-28. Edge: nobody reminds; leave by word; owner's copy validity unknown.
- DRV-S006 New phone after loss (P44:158). Steps: tells owner by borrowed phone; gives new number; re-enters contacts. Needs: :592 PROF-010, :285 INT-16. Edge: unreachable gap; replacement cost; owner cannot verify number.
- DRV-S007 Owner changes hours, pay rate or a rule (P44:175). Steps: told at gate/by message; adjusts or says nothing; applied at month end from memory. Needs: :384 WF-05, :454 PAY-031, :481 RWD-07. Edge: no notice; no record of before-change terms; little room to refuse.
- DRV-S008 Ordinary morning: starting work (P44:195). Steps: leaves early; arrives; takes keys; first task by word. Needs: :215 MOV-001, :242 MOV-028, :255 MOV-041, :218 MOV-004. Edge: arrival unrecorded; no credit for reliability; owner calls.
- DRV-S009 Arriving late (P44:213). Steps: decides to call; phones/WhatsApps owner; owner covers; reproach; deduction by mood. Needs: :242 MOV-028, :615 WATCH-004. Edge: call is exposure; owner learns late; lateness treatment unrecorded.
- DRV-S010 "I was there": arrival dispute (P44:232). Steps: owner states complaint; driver says other time; guard asked; driver apologises. Needs: :234 MOV-020, :244 MOV-030, :383 WF-04, :298 INT-29, :46 A8. Edge: cannot show where/when; owner cannot tell truth; settled by standing.
- DRV-S011 Forgetting to start or end the day (P44:250). Steps: starts when owner needs him; ends when owner says go; guesses hours. Needs: :215 MOV-001, :217 MOV-003, :387 WF-08, :383 WF-04. Edge: no start/end marker; unclosed long day unpaid; owner assumes.
- DRV-S012 A long day (P44:268). Steps: asked last minute; calls home; waits without meal; drives home late; overtime tip or promise. Needs: :389 WF-10, :390 WF-11, :391 WF-12, :392 WF-13. Edge: unrecorded/unpaid hours; no day-length limit; owner unaware; day-off-in-return forgotten.
- DRV-S013 Weekly rest day called in (P44:287). Steps: asked by phone evening before; agrees or excuses; works; day in lieu forgotten. Needs: :243 MOV-029, :388 WF-09, :392 WF-13. Edge: cannot refuse safely; no record of worked rest day; owner loses track.
- DRV-S014 Asking for leave (P44:304). Steps: raises when he finds a moment; owner says see/okay/no; owner arranges cover; paid or not undiscussed. Needs: :394 WF-15, :388 WF-09, :479 RWD-05. Edge: no formal request/answer; days remembered not recorded; cover at short notice.
- DRV-S015 Public holiday, Eid, Ramadan (P44:322). Steps: told late; works or stays home; Eidi by custom; Ramadan hours informal. Needs: :388 WF-09, :481 RWD-07 (Eid bonus custom not in definition). Edge: holiday pay unclear; bonus custom; Ramadan hours uncounted.
- DRV-S016 Ill or family emergency mid-shift (P44:339). Steps: tells owner by phone; tries family member if owner in meeting; leaves; half-day pay undiscussed. Needs: :394 WF-15, :586 PROF-004 (mid-shift emergency leave not in definition). Edge: owner unreachable; reason/hours not recorded; no cover.
- DRV-S017 Substitute drives for a day (P44:357). Steps: arranges cousin/neighbour driver by phone; tells routine by word; hands keys and cash; pay informal. Needs: not in definition. Edge: stranger with no record; substitute lacks routine; who pays substitute.
- DRV-S018 "Where are you?" (P44:374). Steps: owner phones; replies while driving; landmark answers. Needs: :249 MOV-035, :586 PROF-004. Edge: answers phone while driving; owner cannot see car; "nearly there" not credible.
- DRV-S019 Daily check right person is driving (P44:392). Steps: seen at gate; others noticed by guard/children. Needs: :351 FACE-01, :370 FACE-20, :371 FACE-21. Edge: owner unsure on unseen days; honest driver suspected.
- DRV-S020 Face check does not accept him (P44:407). Steps: no check today; shows licence/card or relative vouches. Needs: :358 FACE-08, :359 FACE-09, :360 FACE-10, :293 INT-24. Edge: failed check looks like dishonesty; resolution depends on owner.
- DRV-S021 Feeling watched, wish to say no (P44:422). Steps: complains to friend or owner; only quits. Needs: :509 PRV-006, :216 MOV-002, :510 PRV-007, :511 PRV-008, :67 UR-7, :69 UR-9. Edge: no boundary known; objection = leaving; owner cannot know agreement.
- DRV-S022 Car at the driver's house overnight (P44:438). Steps: owner permits by word; car outside house; odometer unchecked; neighbour remark. Needs: :157 D-40, :167 D-50, :216 MOV-002. Edge: misuse suspicion; honest driver accused; loss responsibility.
- DRV-S023 The school run (P44:458). Steps: drives children, drops at gate, waits at 14:00, brings home. Needs: :224 MOV-010, :230 MOV-016, :397 WF-18, :249 MOV-035. Edge: parent cannot confirm arrival; waiting unrecorded; missed pickup blame.
- DRV-S024 Drop at office, long wait (P44:476). Steps: owner says wait; parks or circles; waits praying/eating; owner calls. Needs: :223 MOV-009, :225 MOV-011, :389 WF-10. Edge: unpaid unrecorded wait; parking fees/fines payer.
- DRV-S025 An errand (P44:494). Steps: told task, given cash or pays own; queues, pays, takes receipt; reports amount by word. Needs: :407 WF-28, :437 PAY-014, :418 WF-39. Edge: late repayment; no record done/cost; lost receipt looks like theft.
- DRV-S026 New stop or unnamed place (P44:512). Steps: owner changes route by voice; driver asks address, calls for directions on own phone. Needs: :231 MOV-017, :239 MOV-025, :246 MOV-032, :263 MOV-049. Edge: mishearing; unrecorded detour; own data used.
- DRV-S027 An address he does not know (P44:529). Steps: asks passers-by, calls destination, opens maps on own phone; follows while driving. Needs: :262 MOV-048, :263 MOV-049. Edge: phone in hand while driving; time lost; unmapped lanes.
- DRV-S028 Road closure, procession, jam (P44:546). Steps: sees jam late; picks alternative by guess; owner phones; explains. Needs: :626 TRAF-001, :627 TRAF-002, :628 TRAF-003, :630 TRAF-005. Edge: news by chance; blamed for road delay; owner misses call-ahead.
- DRV-S029 Owner cannot find the car (P44:564). Steps: owner phones; he describes by landmark; call fails in basement; meets her. Needs: :636 FIND-001, :640 FIND-005, :641 FIND-006. Edge: heat/rain wait; blamed for parking far; no signal in basements.
- DRV-S030 Phone rings while he drives (P44:582). Steps: decides whether to answer; holds phone to ear; "I was driving". Needs: :586 PROF-004, :249 MOV-035, :606 DRIVE-008 (later). Edge: safety vs obedience; unanswered call worry; mutual blame.
- DRV-S031 Two owners give different orders (P44:599). Steps: follows last or senior instruction; blamed. Needs: :620 WATCH-009, :505 PRV-002 (conflicting orders not in definition). Edge: caught between authorities; each unaware; no record who asked.
- DRV-S032 Airport run at odd hour (P44:616). Steps: asked evening before; alarm; takes car; waits for delayed flight; no night allowance agreed. Needs: :615 WATCH-004, :389 WF-10 (night allowance not in definition). Edge: night hours extra unpaid; no record; wait without instruction.
- DRV-S033 Trip out of the city, overnight (P44:634). Steps: told dates; given fuel/toll cash; pays tolls and meals; sleeps in car/servant room; tally from memory. Needs: :437 PAY-014, :224 MOV-010, :308 FUEL-001 (meals/lodging not in definition). Edge: meals/lodging unagreed; trip costs unrecorded; signal may fail far away.
- DRV-S034 Unfair or unsafe demand (P44:652). Steps: complies/declines/argues; speaks to head of household or relative. Needs: not in definition (A8 :46, WF-29 :408, non-goal :699). Edge: no safe channel; unsafe order; owner may not learn.
- DRV-S035 Working where there is no signal (P44:669). Steps: phone shows no bars; messages arrive together later; photos/receipts wait in gallery. Needs: :248 MOV-034, :409 WF-30, :336 FUEL-029, :462 D-45. Edge: missed calls unexplained; items to send later forgotten; owner cannot tell no-signal from ignoring.
- DRV-S036 Phone dies, lost or breaks mid-day (P44:687). Steps: borrows stranger's phone; owner worries; pays repair. Needs: :247 MOV-033, :619 WATCH-008, :592 PROF-010. Edge: nobody knows where car is; repair cost his; cannot prove work during gap.
- DRV-S037 Out of mobile data or phone storage (P44:705). Steps: buys top-up; internet things wait; WhatsApp location/photo fails. Needs: :41 A3, :364 FACE-14 (cost not addressed). Edge: pays for work data; messages fail; full storage stops photos.
- DRV-S038 An ordinary fuel fill (P44:725). Steps: owner hands cash/card or he pays; attendant prints slip; keeps slip in door pocket; tells owner amount. Needs: :308 FUEL-001, :310 FUEL-003, :341 FUEL-034, :437 PAY-014. Edge: slip only evidence; owner cannot verify litres; late reimbursement; odometer not noted.
- DRV-S039 Slip missing, faded, unreadable (P44:744). Steps: no slip/faint print; cannot produce; explains by memory. Needs: :308 FUEL-001, :327 FUEL-020 (later). Edge: honest fill looks like lie; lost vs made-up; no second source.
- DRV-S040 Forgetting the odometer reading (P44:762). Steps: odometer not read regularly; reading on slip/diary if kept. Needs: :310 FUEL-003, :392 WF-13, :402 WF-23. Edge: no km baseline; forgotten reading cannot be reconstructed; unseen use.
- DRV-S041 "Why is the car using so much fuel?" (P44:779). Steps: owner raises; driver explains old car/traffic/AC; mechanic asked; ends unresolved/warning/deduction. Needs: :313 FUEL-006, :315 FUEL-008, :316 FUEL-009, :319 FUEL-012, :321 FUEL-014, :46 A8. Edge: no data; honest driver suspect; deduction without shown evidence.
- DRV-S042 Someone else drives, phone left behind (P44:798). Steps: family member/mechanic uses car; driver may not be told; asked to explain. Needs: :313 FUEL-006, :322 FUEL-015. Edge: blamed for others' km; cannot separate uses; who held keys unrecorded.
- DRV-S043 Morning vehicle check, finding a fault (P44:816). Steps: walks round car; tells owner by phone/word; owner decides. Needs: :395 WF-16, :397 WF-18, :398 WF-19, :404 WF-25. Edge: check unrecorded; reported fault "not remembered"; owner cannot tell if check done.
- DRV-S044 New scratch or dent (P44:833). Steps: owner asks; driver denies/pre-existing; no photo; owner may ask him to pay. Needs: :311 FUEL-004, :395 WF-16, :404 WF-25. Edge: cannot prove pre-existing; owner cannot tell lying; no dated photo.
- DRV-S045 Workshop: service, repair, bill (P44:851). Steps: takes car to workshop and waits; reports price by phone; bill given or not. Needs: :334 FUEL-027, :437 PAY-014. Edge: commission suspicion; owner cannot verify; own-money repayment slow.
- DRV-S046 Challan, toll, parking ticket (P44:869). Steps: owner gets ticket; asks him if he remembers; payer by mood; windscreen ticket paid/ignored. Needs: not in definition (:224 MOV-010 trips exist). Edge: ticket cannot be tied to driver; wrongly charged; owner pays for his act.
- DRV-S047 Stopped by police: right papers (P44:887). Steps: shows licence; car papers maybe at home; fine/bribe asked; calls owner. Needs: :585 PROF-003, :586 PROF-004 (papers help not in definition). Edge: unsure what to carry; expired licence found; money paid unaccounted.
- DRV-S048 Two cars, or a new car (P44:905). Steps: told which car daily; keeps slips in head; new car habits; history with paperwork. Needs: :333 FUEL-026, :334 FUEL-027. Edge: fuel/km of two cars blur; petrol vs diesel error; no per-car history.
- DRV-S049 Pay day, paid in cash (P44:925). Steps: waits/reminds; owner counts cash; hands envelope; counts later; no receipt. Needs: :431 PAY-008, :455 PAY-032, :456 PAY-033, :461 PAY-038. Edge: no proof of payment; cannot see how figure reached; no reliable pay date; owner forgets last month.
- DRV-S050 "That is not how many days I worked" (P44:945). Steps: adds days from memory; compares at pay time; argues; gives in. Needs: :393 WF-14, :414 WF-35, :431 PAY-008, :388 WF-09. Edge: memory vs memory; driver gives in; half days valued by mood.
- DRV-S051 Owner pays late (P44:963). Steps: waits; hints/asks; hears "tomorrow"; borrows; part-pay. Needs: :465 PAY-042, :457 PAY-034. Edge: must ask for own pay; pays cost of delay; owner loses track.
- DRV-S052 Paid by bank or wallet (P44:981). Steps: gives account number by voice/slip; owner sends; screenshot on WhatsApp; checks balance/SMS. Needs: :466 PAY-043, :455 PAY-032, :456 PAY-033, :146 D-29. Edge: wrong digit; cannot read screenshot/no data; no shared record.
- DRV-S053 Pay "arrived" in owner's mind only (P44:999). Steps: owner says sent; driver says not arrived; screenshot; bank check. Needs: :456 PAY-033, :457 PAY-034, :146 D-29. Edge: no recorded "not received"; no shared record; days without pay.
- DRV-S054 Asking for an advance (P44:1017). Steps: asks in person; owner yes/maybe/no; cash handed; recovery vague. Needs: :434 PAY-011, :458 PAY-035, :455 PAY-032. Edge: owner away; amount/date/plan spoken only; asking humbling.
- DRV-S055 Larger loan, instalments, changes (P44:1035). Steps: agrees sum and monthly cut; cash handed; instalment deducted/forgotten; skip by word. Needs: :459 PAY-036, :460 PAY-037, :461 PAY-038, :79 UR-19. Edge: no running balance; instalment taken twice; remainder demanded on leaving.
- DRV-S056 Deduction on an accusation (P44:1053). Steps: told at pay time or just paid less; asks why; "you know why"; nothing written. Needs: :435 PAY-012, :412 WF-33, :70 UR-10, :46 A8. Edge: no evidence shown; cannot answer in a way heard; owner doubt.
- DRV-S057 Why is my pay lower? (P44:1071). Steps: counts cash; asks why; owner lists from memory; held-back part "carried". Needs: :433 PAY-010, :461 PAY-038, :454 PAY-031. Edge: no breakdown; owner forgets held-over; cannot plan month.
- DRV-S058 Expense money: float, own spending (P44:1089). Steps: gets cash or "pay and I repay"; keeps slips; small spends no slip; adds from memory. Needs: :437 PAY-014, :455 PAY-032. Edge: no float balance; own spend repaid late; unproven small spends; owner cannot tell honest sum.
- DRV-S059 "How much have I earned so far?" (P44:1108). Steps: adds days/overtime in head; recalls advances; asks owner; guesses and borrows. Needs: :494 RWD-20, :461 PAY-038. Edge: no running figure; mid-month asking awkward; figures differ.
- DRV-S060 Month's statement Confirmed / Not confirmed (P44:1125). Steps: no statement today; says "okay" politely. Needs: :467 PAY-044, :159 D-42, :507 PRV-004. Edge: agrees without understanding; no shared document; hard to read.
- DRV-S061 A mistake: wrong figure entered (P44:1141). Steps: notes on slip/diary; says "it was a mistake"; paper entry struck out. Needs: :298 INT-29, :426 PAY-003, :383 WF-04. Edge: honest mistake looks like deceit; struck figure leaves no trace; owner cannot tell slip from lie.
- DRV-S062 A record he forgot to make (P44:1158). Steps: realises later; tells owner by word; no proof. Needs: :409 WF-30, :410 WF-31, :418 WF-39. Edge: omission looks like hiding; cannot add with true date; owner doubts everything.
- DRV-S063 A bonus offered (P44:1178). Steps: told in passing; remembers conditions; no count; month-end argument. Needs: :477 RWD-03, :481 RWD-07, :493 RWD-19, :496 RWD-22. Edge: unclear condition; spoken reinterpretation; unknown progress.
- DRV-S064 Streak, own progress, reward on hold (P44:1196). Steps: nobody counts good days; reward at owner's pleasure; "forget the bonus". Needs: :478 RWD-04, :479 RWD-05, :480 RWD-06, :493 RWD-19. Edge: effort unseen; bonus vanishes on a remark; no basis for missed day cost.
- DRV-S065 "You brake too hard" (P44:1213). Steps: owner feels braking; driver cites motorbike; no data. Needs: :599 DRIVE-001, :601 DRIVE-003, :605 DRIVE-007, :604 DRIVE-006. Edge: blamed for one avoidance stop; owner cannot judge; no baseline.
- DRV-S066 Told he was speeding (P44:1230). Steps: ticket/remark; says he kept up with traffic; payer decided. Needs: :600 DRIVE-002, :602 DRIVE-004, :147 D-30. Edge: cannot show limit/speed; owner cannot tell if regular; no agreed limit unmarked roads.
- DRV-S067 An accident (P44:1247). Steps: stops, checks injured; calls owner; describes place by landmark; pressed by crowd/police. Needs: :620 WATCH-009, :166 D-49, :586 PROF-004. Edge: alone and shaken; owner told late; cannot prove what happened; damaged phone/poor signal.
- DRV-S068 Breakdown or flat tyre far from home (P44:1267). Steps: pulls over; calls owner/mechanic; describes location; pays tow cash. Needs: :620 WATCH-009, :437 PAY-014. Edge: stranded at night; pays and waits repayment; owner cannot tell where.
- DRV-S069 Unsafe moment: threat, robbery, mob (P44:1285). Steps: stays calm/complies; calls if he can; phone may be taken; fears telling owner. Needs: :620 WATCH-009 kind "other", :247 MOV-033. Edge: nobody knows he is in danger; owner learns late; bears loss.
- DRV-S070 Owner away, needs decision or money (P44:1303). Steps: WhatsApps owner; asks wife; waits or pays himself. Needs: :505 PRV-002, :437 PAY-014. Edge: no one with authority; unrecorded spending; owner surprised.
- DRV-S071 Driver decides to leave: final account (P44:1320). Steps: tells owner with date; nobody tracks dues; owner counts at the end. Needs: :462 PAY-039, :458 PAY-035, :588 PROF-006 (later). Edge: final amount guessed; loan demanded in full; nothing in writing.
- DRV-S072 Let go suddenly, replaced (P44:1338). Steps: told; hands back keys/money; paid "what she thinks"; argues or goes. Needs: :462 PAY-039, :588 PROF-006, :584 PROF-002. Edge: no notice/reason; pay is owner's word; handover by word; no record for new employer.
- DRV-S073 Proof for someone else (P44:1357). Steps: asks owner for letter/pay slip; collects witnesses; police get owner's word. Needs: :520 PRV-017, :588 PROF-006 (later). Edge: proof depends on owner; no record for new employer; contradictory stories.
- DRV-S074 Works for two households (P44:1374). Steps: each household agrees its part; moves between; each owner blind to other. Needs: not in definition (:504 PRV-001, :584 PROF-002, :588 PROF-006). Edge: two sets of arrangements; neither owner knows if free; income not shown as one.
- DRV-S075 Written notice he cannot easily read (P44:1391). Steps: gets message/printed note; asks child/friend/shopkeeper to read; answers by phone or not. Needs: :39 A1, :507 PRV-004, :319 FUEL-012, :412 WF-33 (voice/audio not in definition). Edge: relies on other person; missed deadline; owner cannot tell understood.
- DRV-S076 Hour off mid-day for own errand (P44:1408). Steps: asks owner; goes on foot/rickshaw; paid or unpaid undiscussed; may be called back. Needs: :394 WF-15, :388 WF-09, :67 UR-7 (hour pause not in definition). Edge: favour not right; hour unrecorded; owner unaware of absence.
- DRV-S077 White lie about where he is (P44:1429). Steps: owner phones; answers "at the gate"; owner cannot check. Needs: :302 INT-33, :247 MOV-033, :249 MOV-035. Edge: true vs false answers; honest driver doubted; cannot prove later.
- DRV-S078 Routine step skipped or half done (P44:1447). Steps: told what to do at park-up; cuts corner; found next morning; "I did it". Needs: :397 WF-18, :402 WF-23, :403 WF-24. Edge: routine in two heads; skipped step = carelessness without evidence; overnight theft risk.
- DRV-S079 Prayer and meal breaks while waiting (P44:1465). Steps: leaves for prayer/food, may tell guard; owner calls; returns, she is cross. Needs: not in definition (:223 MOV-009, :225 MOV-011, :67 UR-7). Edge: break looks like absence; owner cannot tell break from disappearance; break time unrecorded.
- DRV-S080 Owner takes a cut back (P44:1482). Steps: explains again; owner says she will add next month; reminds. Needs: :436 PAY-013, :426 PAY-003. Edge: refund only a promise; nothing shows reversal; he must remind her.

P44 trailing tables: Summary table (a) per-scenario counts P44:1500-1586 (totals P44:1586: problems 246, steps 367, people 123, remember 225, waiting 112, errors 247); distinct problems DRV-P01 to DRV-P55 at P44:1588-1648. Driver context: P44:9-17 (own Android phone, English first/Urdu available, paid by period, cannot explain himself in app, uneven signal). Coverage and omitted areas: P44:26-65.

## (3) P42b findings about the driver (docs\design\scenarios\P42b-check-driver.md)

- P42b:1 — title: owner UI plan checked against driver scenarios (owner side).
- P42b:3 — status "ESTIMATES"; 80 scenarios model-written; counts are estimates, "no screen was run".
- P42b:11 — "The driver's screens are not designed, so the driver-side steps are guessed from the definition lines".
- P42b:13 — out of scope until driver side designed: DRV-S003; problems DRV-P06, P09, P13, P28, P36, P37, P40, P41, P44, P51, P54.
- P42b:16-24 — verdicts: solved 44, partly solved 28, not solved 2, outside the product 5, total 79.
- P42b:26-36 — totals: steps 363->260, people 121->75, remember 222->95, waiting 111->36, error/dispute points 245->127.
- P42b:42 — S001 partly solved: no page holds agreed terms as one record.
- P42b:43 — S002 partly solved: "the notice itself is the driver side"; owner cannot see "told on date X".
- P42b:49 — S009 partly solved: no advance "I will be late" signal reaches the owner (needs the driver side).
- P42b:56 — S016 partly solved: mid-shift emergency leave not in definition.
- P42b:57 — S017 outside the product (substitute not a role).
- P42b:62 — S022 not solved (D-40 open risk; live "not offered" off duty).
- P42b:63 — S023 partly solved: who was told what not recorded (P50).
- P42b:67 — S027 partly solved: "the fix lies on the driver side (not designed)".
- P42b:71 — S031 not solved (nothing records who asked for what).
- P42b:74 — S034 outside the product (no driver note or safe channel; A8, WF-29).
- P42b:77 — S037 partly solved: driver's data cost not addressed.
- P42b:78-80, 82 — S038, S039, S040, S042 partly solved: no list of fills/odometer readings; who held keys not recorded.
- P42b:83-84 — S043, S044 partly solved: no page lists completed checks, fault reports, dated condition photos.
- P42b:85-88 — S045, S046 (outside), S047, S048: service history/bill view missing; fines/tolls not a feature; police-stop help not in definition; no per-vehicle history page.
- P42b:109 — S069 partly solved: silent alarm not in definition.
- P42b:110 — S070 partly solved: no log of what a delegate decided.
- P42b:112-113 — S072, S073 partly solved: notice/reason/handover not in definition; "driver's own export is the driver side".
- P42b:114 — S074 outside the product.
- P42b:115 — S075 partly solved: owner cannot see that he understood.
- P42b:116 — S076 partly solved: hour-off not in definition.
- P42b:119 — S079 outside the product (breaks are not a state).
- P42b:128 — DRV-P12 not solved: driver cannot put his side on record; "The definition rules out a driver reply (A8, WF-29)".
- P42b:129-134 — also not solved: P27 two-owner orders, P38 handover to substitute, P39 fines/tolls/parking payer, P45 no safe channel (ruled out by A8), P46 personal use vs misuse (D-40), P50 who was told what / who held keys.
- P42b:140-148 — partly solved problems: P01, P14-P17, P18-P19, P48, P30/P52, P20, P24, P33, P49 (P49: "the driver's own proof is the driver side"; "driver self-export (PRV-017), driver screens").
- P42b:164 — items needing definition decision first: driver reply (P12), instruction log (P27, P50), handover sheet (P38), charge record (P39), concern channel (P45), off-duty use (P46).

## (4) Distinct driver tasks named (flat list; where)

Prototype sketches (S):
- Join a household with the owner's code or QR — S:324 (d-join)
- Capture profile photos NIC front/back, licence, selfie, photo; send profile to owner — S:329-334 (d-profile)
- Wait for owner acceptance of profile — S:344 (d-status)
- Allow notifications, location, keep-running (battery) permissions — S:350 (d-perm)
- Give consent (location during duty, photos for fuel and expenses, pay records) and accept monitoring contract — S:359-364 (d-consent)
- Start duty / end duty — S:371, S:375 (d-duty)
- See that the owner is finding him — S:373 (d-duty)
- See today's hours and distance summary — S:374 (d-duty)
- Follow a running trip (Home → School) — S:383 (d-trip)
- Handle an errand: accept, on my way, arrived, done — S:388 (d-errand)
- Photograph pump display, odometer, receipt; confirm a fuel fill — S:400, S:412-417 (d-cam, d-fuel)
- Read a pay notice / deduction with evidence in English or Urdu — S:424-427 (d-deduction)
- See pay so far; answer Received / Not received; read statement; answer Confirmed / Not confirmed — S:433-445 (d-pay)
- Complete the "Before trip" checklist (check, choice, number, photo steps) — S:529-533 (d-check)
- Request leave (days, kind casual/sick) — S:539-540 (d-leave)
- Read a traffic alert — S:547 (d-alert)
- Send an emergency (Accident, Breakdown, Other) and call owner — S:556-557 (d-sos)
- Pass a face check (look, turn head, smile) — S:562 (d-face)
- View own driving figures — S:572 (d-driving)
- Ask for an advance — S:581-582 (d-ask)
- Submit an expense (what for, amount, receipt photo, out of pocket / from the float) — S:590-593 (d-expense)
- Accept a goal from the owner — S:601-603 (d-goal)
- View own progress, baseline, goal bar, streak — S:610-612 (d-progress)
- View rewards, read the rules — S:620-622 (d-rewards)
- Join and view a weekly league, share tier with owner (Next release) — S:631-645 (d-league)

P44 scenario tasks (P44 heading line in brackets):
- Be hired, agree terms, hand identity papers — S001 [69]
- Learn what is watched / rules — S002 [90]
- Set up own phone and permissions — S003 [107]
- Enrol face, refuse face check — S004 [124]
- Renew licence — S005 [140]
- Replace phone, re-approve — S006 [158]
- Receive a change of hours/pay/rule — S007 [175]
- Arrive and start work — S008 [195]
- Report lateness — S009 [213]
- Show arrival / present a dispute — S010 [232]
- Start and end the working day — S011 [250]
- Work long hours / overtime — S012 [268]
- Work the weekly rest day — S013 [287]
- Ask for leave — S014 [304]
- Work or rest on a public holiday, Eid, Ramadan — S015 [322]
- Leave mid-shift for illness/emergency — S016 [339]
- Send a substitute — S017 [357]
- Answer "where are you" — S018 [374]
- Prove who is driving — S019 [392]
- Resolve a failed face check — S020 [407]
- Withdraw consent / ask about watching — S021 [422]
- Keep the car overnight with permission — S022 [438]
- School run, drop and pick up — S023 [458]
- Wait after a drop-off — S024 [476]
- Run an errand — S025 [494]
- Add an unplanned stop / new place — S026 [512]
- Navigate to an unknown address — S027 [529]
- Handle closure/jam news — S028 [546]
- Park so the owner can find the car — S029 [564]
- Handle calls while driving — S030 [582]
- Take orders from two owners — S031 [599]
- Airport/odd-hour run — S032 [616]
- Out-of-city overnight trip — S033 [634]
- Raise an unfair or unsafe demand — S034 [652]
- Work offline, sync later — S035 [669]
- Cope with dead/lost phone — S036 [687]
- Handle data/storage running out — S037 [705]
- Fuel fill (slip, odometer) — S038 [725]
- Cover a missing/faded slip — S039 [744]
- Record odometer reading — S040 [762]
- Explain fuel use — S041 [779]
- Handle another person driving / phone left behind — S042 [798]
- Morning vehicle check and fault report — S043 [816]
- Record car condition / scratch — S044 [833]
- Workshop service, repair and bill — S045 [851]
- Handle challan/toll/parking ticket — S046 [869]
- Show papers at a police stop — S047 [887]
- Work with two cars / new car — S048 [905]
- Be paid in cash on pay day — S049 [925]
- Count days worked / dispute days — S050 [945]
- Chase late pay — S051 [963]
- Give bank/wallet details, confirm received — S052 [981]
- Say "not received" — S053 [999]
- Ask for an advance — S054 [1017]
- Take and repay a loan — S055 [1035]
- Receive a deduction — S056 [1053]
- Understand pay breakdown — S057 [1071]
- Handle an expense float / own spending — S058 [1089]
- See earnings so far — S059 [1108]
- Confirm / not confirm monthly statement — S060 [1125]
- Correct a mistake — S061 [1141]
- Add a forgotten record late — S062 [1158]
- Accept a bonus goal — S063 [1178]
- View streak, progress, held reward — S064 [1196]
- View driving metrics / answer braking complaint — S065 [1213]
- Answer a speeding report — S066 [1230]
- Report an accident — S067 [1247]
- Report a breakdown — S068 [1267]
- Raise an unsafe-moment alert — S069 [1285]
- Get a decision/money when owner is away — S070 [1303]
- Leave the job, final account — S071 [1320]
- Be dismissed/replaced — S072 [1338]
- Obtain proof for a third party — S073 [1357]
- Serve two households — S074 [1374]
- Read notice in Urdu / by audio — S075 [1391]
- Take an hour off — S076 [1408]
- Report true position (mock-location flag) — S077 [1429]
- Complete park-and-lock / evening-return steps — S078 [1447]
- Take a prayer or meal break — S079 [1465]
- Receive a withdrawn deduction — S080 [1482]

DONE
