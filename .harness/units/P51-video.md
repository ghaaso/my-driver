# P51 video: driver side and pairing, extracted

Citation key: DVF = `docs\design\DEMO-VIDEO-FLOW.md`; SB = `docs\design\showcase\STORYBOARD.md`. Form: `file:line — quote`. Marks in DVF: [S m:ss] seen, [H n] heard (transcript segment n), [I] inferred. Facts only; no recommendations. DVF describes the recorded video; SB describes the prototype's scene list (what is drawn, not what was recorded).

## Standing facts about the driver phone

- DVF:13 — "left 'Driver' with a small chip 'sketch', right 'Owner'"; DVF:17 — "the left phone is a driver app that exists only as this sketch"; "driver screens are illustrative and 'not designed yet'" (footer not visible in frames).
- DVF:82 — "header text in bold at the top left, status bar with the clock and '4G' and a battery, a bottom tab bar 'Duty / Pay / Me' (shown on every driver screen except 'Join a household'...)".
- DVF:190 — status bars show "4G" and a full battery on both phones.
- SB:19 — "The driver screens are a sketch: the driver side is not designed yet... from `docs\learning\P42-ui-learning-record.md` §2 (DR-01 to DR-34)".
- SB:21 — names/places/money are stand-ins: "driver 'Imran'; Rs 55,000 base; a Rs 800 deduction; 28.4 L at Rs 290".
- DVF:15 — video starts at Day 1 08:00 with the driver already on "Join a household"; the prototype's scene 1 "Sign up" is not in the video.

## 1. Pairing / handshake, in order, both sides

Video (DVF steps 1-9, section 3 table) with prototype (SB scenes 1-4) beside it.

0. Before pairing (not in video)
   - DVF:65 — "Not in the video. It begins with the driver already on 'Join a household'... The prototype has a 'Sign up' scene before this (passkey on each phone) that was not recorded."
   - SB:55-60 — scene 1 "Sign up" (10 s, caption "Both sign up", Day 1 08:00): driver "picks 'Driver', creates a passkey (green 'Passkey saved')"; owner "picks 'Owner', creates a passkey; then Home opens as the setup chain"; "Cause and effect: none yet".
1. 0:00-0:02, Day 1 08:00, both
   - Driver: DVF:24 — screen "Join a household" (no tab bar): "Enter the owner's code", four empty boxes, small text "The owner shows it in person", buttons "Join" and "Scan QR".
   - Owner: DVF:25 — tab Home, cards "1 Show the invite code / Driver joins in person", "2 Driver's profile / Waiting for the driver", "3 Accept the profile / Photos and licence to decide", "0 of 9 done / All steps".
   - Said: DVF:26 — code comes up on the owner's app `[?: "not on his SIM"]`.
2. 0:02-0:04, Day 1 08:05, owner taps card 1; driver unchanged
   - DVF:27 — owner screen "Invite your driver": label "CODE", boxes "4 7 1 9", clock icon with countdown starting "10:00" running in real time (9:59 at 0:03.6, 9:54 at 0:05.6), "a small black-and-white block pattern (stands in for a QR)", button "New code", back arrow.
   - SB:63 — "a 4-digit code with a ten-minute countdown ticking, and a QR."
3. 0:04-0:06, both
   - DVF:28 — dot travels along the dotted line owner to driver, label "in person"; driver's four boxes fill 4, 7, 1, 9 one after another [S 0:04.4-0:05.3]; driver taps "Join" (ripple) [S 0:05.6]. "'Scan QR' is never tapped."
   - DVF:68 — "Nothing else is shown passing (no link, no message, no sound, no Bluetooth)."
   - SB:64-65 — driver "'Join a household'; the four digits are typed in one by one, then Join; the profile screen opens"; "a dashed amber dot goes from the owner to the driver ('in person': the code is shown face to face, never sent)".
   - SB:67 — to be explained by the voice: "why in person; single-use, 10 minutes".
4. 0:06-0:08, both, after Join
   - Driver: DVF:29 — cross-fades to "Your profile" (tab Me active; tabs Duty, Pay, Me).
   - Owner: DVF:29 — Home with banner "Imran joined / Waiting for his profile"; chain "Driver's profile / Waiting for the driver" (hourglass), "Accept the profile / Photos and licence to decide", "4 Contract accepted / Waiting for the driver", "1 of 9 done", new card "Imran / Joined / Not on duty".
   - DVF:70 — "No verification screen or spinner is shown: the driver's screen changes straight to 'Your profile' about 0.4 s after the tap."
   - DVF:71 — "The owner is told the driver's first name; no name is typed anywhere before this."
   - SB:65 — "After Join, the owner gets a banner 'Imran joined' and the chain advances to 'Driver's profile: waiting'."
5. 0:08-0:13, Day 1 08:05 then 08:15, driver: profile
   - DVF:30 — "Your profile": five tiles "NIC front", "NIC back", "Licence", "Selfie", "Photo"; fields "NIC", "Licence", "Expiry"; button "Send to owner". Tiles turn green with ticks one by one (0:10-0:12); fields fill: NIC "35202-1234567-1", Licence "LHR-0425-8891", Expiry "14 Mar 2029".
   - Said: DVF:30 — "now CNIC, licence, selfie and the photo, all those are prerequisites"; "he uploaded them".
6. 0:13-0:16, both
   - DVF:31 — driver taps "Send to owner" [I; tap not visible]; driver shows "Profile" with hourglass, "Waiting for the owner" [S 0:13.5]. Owner: banner "Profile to decide / Imran sent his documents" [S 0:14.2], then "Imran Khan / New profile", "EVIDENCE" five ticked tiles, "● Phone camera, signed", buttons "Accept" and "Decline"; owner taps "Accept".
7. 0:16-0:19, Day 1 08:15
   - DVF:32 — driver: green check, "Accepted" [S 0:16-0:18]; a dot crosses the dotted line [S 0:16]. Owner: "2 of 9 done" then "3 of 9 done", next steps "Named places / Home, school, parking", "Shifts / Work and rest days".
   - SB:72 — "owner accepts, a dot travels left and the driver screen turns to a green 'Accepted'"; SB:74 — "duty cannot start before the owner accepts".
8. 0:19-0:24, Day 1 08:30 (clock jumps from 08:15; gap not shown, DVF:33), driver: permissions and consent
   - DVF:33-37 — four full-screen asks, each with "Allow" and "Not now":
     - DVF:34 — "Notifications / Reminders and notices" (bell)
     - DVF:35 — "Location / Only while you are on duty, even when the app is closed" (pin; ripple on Allow at 0:20)
     - DVF:36 — "Keep running / So duty is not stopped by the phone" (battery)
     - DVF:37 — "Your consent": switches "Location during duty", "Photos for fuel and expenses", "Pay records"; row "Monitoring contract / Read and accept"; button "Accept"; switches turn on one after another (0:22-0:24).
   - Owner meanwhile: DVF:38 — steps tick down without owner action on screen: "Named places", "Shifts", "Vehicle / Car and fuel", "Pay settings / Period, floor, deductions", "Face enrolment code / Only if face checks are on"; counter 4, 5, 6 of 9.
   - SB:77-79 — driver: "a notice before each permission (notifications, location, keep running), Allow each time; then three consent switches and the monitoring contract; Accept"; owner: "the chain moves by itself through places, shifts, vehicle, pay settings... the contract step waits on the driver and clears when the driver accepts; ends on 'Setup complete'"; "the driver's final Accept (dot to the right) clears the owner's last waiting step."
9. 0:24-0:28, Day 1 08:30, pairing complete
   - DVF:39 — driver tab Duty: "Imran / Shift 08:00 / Off duty" and a large round "Start duty" button. Owner: "Setup complete / The driver can start duty", "9 of 9 done" full bar, card "Imran / Joined / Not on duty".
   - DVF:77 — "Driver sees 'Start duty'... After the next jump (Day 2 08:00) the driver taps it and both phones show 'On duty'."

Pairing facts, other
- Who starts: DVF:66 — "The owner."
- Code: DVF:68 — "A 4-digit code"; DVF:72 — countdown "runs from 10:00 (9:54 when the driver taps Join)".
- Driver-side buttons on the pairing screen: DVF:24 — "Join" and "Scan QR"; DVF:69 — "Scan QR... never used in the video."
- SB:62 — scene 2 heading: "Invite code (12 s). Caption: 'The owner invites the driver'. Day 1, 08:05".
- Prototype timings (scenes, not recorded video): SB:30-33 — scene 1 "10", scene 2 "12" s, scene 3 "14" s, scene 4 "12" s; quiet stretches SB:66 "6.8 s to 12 s", SB:80 "9 s to 12 s".
- Speech about the handshake: DVF:201 — "That code he verifies, the driver from his own side; both got connected with each other." DVF:200 — "... our owner's app will get the code, [not on his SIM?]" `[?]`.
- Narrow pairing wait states shown: DVF:73 — "Waiting is shown twice as hourglass states: owner chain 'Driver's profile / Waiting for the driver' (0:08-0:13) and driver 'Profile / Waiting for the owner' (0:13.5-0:16)."

## 2. Every driver screen or moment, in order of the video

(Time, tab, content, actions; DVF:84-106 is the document's own list; details from DVF:23-57.)

1. 0:00, no tab bar, "Join a household" — DVF:85 — "'Enter the owner's code', four boxes, 'The owner shows it in person', 'Join', 'Scan QR'." Action: type 4 digits, tap "Join" (DVF:28).
2. 0:06, Me, "Your profile" — DVF:86 — tiles NIC front/back, Licence, Selfie, Photo; fields NIC, Licence, Expiry; "Send to owner". Values: DVF:30.
3. 0:13.5, Me, "Profile" — DVF:87 — "hourglass, 'Waiting for the owner'. Then 'Accepted' (green check)."
4. 0:19-0:22, Duty, "Allow" x3 — DVF:88 — Notifications / Location / Keep running, each "Allow" and "Not now". (Only "Allow" is tapped, DVF:35 ripple; DVF:108 "'Allow' the permissions".)
5. 0:22, Me, "Your consent" — DVF:89 — three switches, "Monitoring contract / Read and accept", "Accept".
6. 0:24, Duty, "Duty" off — DVF:90 — "'Imran / Shift 08:00 / Off duty', big 'Start duty'"; on duty "green 'On duty', banner 'My Driver · On duty / Location is being recorded'" (DVF:40); later "End duty"; after the day "TODAY 7 h 40 Hours / 62 km Distance" (DVF:49); banner "Leaving Home / Start a trip?" (DVF:41). Tap on "Start duty" not visible: DVF:40 — "cut between 0:26 and 0:28".
   - DVF:40 — Day 2 Monday 08:00: "Imran / Monday / ● On duty".
7. 0:34-0:41, Duty, trip — DVF:41 — banner "Leaving Home / Start a trip?" (0:34); "Trip" with street map, route, "Home → School / Trip running / ● Driving" (0:36); "Arrived · School / 6.4 km · 22 min" (0:40).
8. 0:44-0:55, Duty, errand — DVF:42 — banner "New errand / Pharmacy · 11:30"; card "Pharmacy, Gulberg / 11:30", "● Accepted", button "On my way"; button changes "On my way" (0:48) → "I have arrived" (0:50) → "Done" (0:52) → "✓ Finished" (0:54).
9. 0:55-1:02, Duty, "Fuel fill" — DVF:43 — camera view with viewfinder and round shutter; three shots "Pump display" (green digits 28.40), "Odometer" (048,617), "Receipt"; then "Confirm / FROM THE PHOTOS": "Litres 28.4", "Price Rs 290", "Amount Rs 8,236", "Odometer 48,617 km", "● Full tank ● 3 photos", button "Confirm".
10. 1:02-1:06, Duty, checklist — DVF:44 — banner "Before trip / Checklist · 4 steps"; list "Tyres look fine (Check)", "Fuel is enough (Choice)", "Odometer 48,617 (Number)", "Dashboard photo (Photo)" ticking one by one; button "Finish"; "✓ Finished".
11. 1:08-1:12, Me, "Leave" — DVF:45 — "WHICH DAYS" "Fri 3 Jan" and "Sat 4 Jan" selected, "Sun 5 Jan"; "KIND" "Casual" (selected), "Sick"; "Send"; then "Leave · Fri 3 – Sat 4 Jan / Casual / ● Waiting for your owner" (1:10); after owner approval "● Approved", "Approved leave does not break your streak." (1:12).
12. 1:13-1:23, replay of items 10 (end) and 11 — DVF:46 — "Why it repeats is not said."
13. 1:24-1:42, Duty — DVF:47 — extra card "Your owner is finding you / Shown the whole time · 15 min"; card disappears at 1:42.
14. 1:44-2:04, Duty, alert and emergency — DVF:48 — "ALERT / Closure near School / Your 17:00 pickup may be late / ● Until 19:30" and banner of same title (1:46); at 16:34 "What happened?" with three red-outlined buttons "Accident", "Breakdown", "Other" (1:48); cursor over "Breakdown" ~12 s (1:50-2:00); "Breakdown" tapped 2:00; "Emergency / ✓ Your owner has been told / Time and position were sent", button "Call owner" (2:02).
15. 2:06-2:10, Duty, end of day — DVF:49 — "On duty" with new button "End duty" (2:06); then "Start duty" (off) and card "TODAY / 7 h 40 Hours / 62 km Distance" (2:08).
16. 2:12-2:16 (driver side), late start — DVF:50 — driver shows "On duty" at 08:42 ("the driver started 27 minutes late"); the driver's own start screen for this is not described separately.
17. 2:24-2:26, Pay, "Pay notice" — DVF:50 — banner "Pay notice / A deduction of Rs 800"; "DEDUCTION / − Rs 800 / Late start · Tue", "EVIDENCE" (the three times: 08:00 Shift starts, 08:15 Grace ends, 08:42 Duty on, DVF:98), switch "English | اردو", "Your duty started 27 minutes after the shift. Your owner confirmed a deduction.", "● Delivered" then "● Seen". "There is no reply field."
18. 2:28-2:42, Pay, "Advance" — DVF:51 — "AVAILABLE NOW / Rs 22,000 / Of your pay so far", "HOW MUCH" chips "Rs 10,000", "Rs 15,000" (selected), "Rs 20,000", "Ask"; "Rs 15,000 / Advance request / ● Waiting for your owner"; after approval "Rs 15,000 / Taken from December pay · ● Approved".
19. 2:33-2:42, Pay, "Expense" — DVF:51 — "WHAT FOR" chips "Parking" (selected), "Toll", "Other"; "Amount Rs 1,200" with ticked "Receipt" tile; switch "Out of pocket | From the float"; "Send"; "Rs 1,200 / Parking · receipt photo attached / ● Waiting for your owner"; approved: "Rs 1,200 ... ● Approved", "Paid back in the next pay run."
20. 2:48-2:52, Duty, "Face check" — DVF:52 — dark camera view, dashed oval with smiley, "Turn your head left" (2:48); green check "Verified" (2:50). SB:155 adds prototype steps: "Look at the camera", "Turn your head left", "Now smile", then "Verified".
21. 2:54-3:46, Me, "My driving" — DVF:53 — "THIS WEEK · YOUR OWN FIGURES": Distance 312 km; Moving time 14 h 20; Top speed 84 km/h; Over the limit 3 %; Speeding episodes 2; Harsh braking /100 km 4.1 · avg 2.3; Harsh acceleration /100 km 1.2 · avg 1.4; Harsh cornering /100 km 0.8 · avg 0.9; Speed variation Low; footnote "Each figure is beside your own average of the last 4 weeks." Unchanged 52 s; nothing tapped. SB:155 — "each beside the driver's own 4-week average (no score)".
22. 3:46-4:07, Pay, "Pay" and payment — DVF:54 — "PAY SO FAR / Rs 54,200 / 1–30 Dec · net", "Base pay Rs 55,000", "Late start − Rs 800" (3:46); banner "Payment from your owner / Rs 54,200 · Bank"; card "PAYMENT FROM YOUR OWNER / Rs 54,200 / Bank · ••• 4821 · today", buttons "Received" and "Not received" (3:56-3:58); driver taps "Received": "✓ Received / Rs 54,200 · Bank" (3:59); "STATEMENT · 1–30 DEC / Earned Rs 55,000 / Deductions − Rs 800 / Paid Rs 54,200", buttons "Confirmed" and "Not confirmed" (4:02); driver taps "Confirmed": "✓ Confirmed / Statement 1–30 Dec" (4:04).
23. 4:07-4:28, Me, goal and progress — DVF:55 — banner "A goal from your owner / Clean on-time days · Rs 3,000"; "FROM YOUR OWNER / Clean on-time days / Target 24 of 26 scheduled days", "REWARD IF REACHED / Rs 3,000 / Paid after the week closes and the review window.", "The rules were fixed before the period began. You can read them any time.", buttons "Accept" and "Not now" (4:08); driver taps "Accept": "✓ Goal accepted" (4:10); "My progress": "THIS WEEK" ring counting up to "78", "Your baseline 74 · provisional", "Against your baseline +4", "Clean on-time days / Goal: 24 days · Rs 3,000 / 18 / 24" with a bar, "12 days in a row / 1 freeze day left this month" (then "13 days in a row").
24. 4:30-4:56, Pay, rewards — DVF:56 — banner "Goal reached / Clean on-time days: 24 of 26"; "Goal: clean on-time days / Waiting for the review window / Rs 3,000 ● Pending", button "Read the rules" (4:30); Day 40 "Review window closed / Rs 3,000 ● Payable" (4:32-4:46); "My rewards": "Rs 3,000 ● Approved / Paid in the pay run" (4:50); banner "A thank-you from your owner / Rs 1,000 · Careful in the rain"; card "Thank-you / Rs 1,000 / Careful in the rain / ● Paid" (4:52-4:56).
25. 4:58-5:27, Me, "League" — DVF:57 — "Weekly league / Drivers from other homes", chip "Next release", "Anonymous. Off until you join. Leave any time. Nobody sees your name, home or photo.", switch "Join the league" (on), button "Join" (4:58-5:14); from 5:16 "Silver" chip, "Top 30 % this week / Gap to the next place: 2", "Next release", list "5 NobleKite, 6 CalmWren, 7 SunnyIbis, 8 AmberHeron · you (highlighted), 9 RapidHeron, 10 MellowFox, 11 SteadyCrane", switch "Share my tier with my owner" (off at 5:16, on from about 5:20). Video ends on this screen at about 5:27.

What the driver taps (DVF:108): "type the code and 'Join'; fill the profile and 'Send to owner'; 'Allow' the permissions; switch on three consents and 'Accept'; 'Start duty' and 'End duty'; 'On my way' / 'I have arrived' / 'Done' on an errand; take three photos and 'Confirm' a fuel fill; tick a checklist and 'Finish'; choose days and kind and 'Send' a leave; tap 'Breakdown'...; choose an advance amount and 'Ask'; choose a kind and amount and 'Send' an expense; do a face check; tap 'Received' and 'Confirmed'; 'Accept' a goal; switch on 'Join the league' and 'Share my tier with my owner'."

What the driver receives (DVF:110): banners "Leaving Home / Start a trip?", "New errand", "Before trip", "Pay notice", "Payment from your owner", "A goal from your owner", "Goal reached", "A thank-you from your owner", alert "Closure near School", card "Your owner is finding you", statuses "(Accepted, Approved, Waiting for your owner, Delivered, Seen, Paid)".

Prototype-only driver details (SB, drawn in the scene list, not necessarily visible in the recorded video):
- SB:84 — Duty: "big 'Start duty' button; tap; it turns green 'On duty' and an ongoing notice appears."
- SB:99 — errand: "a screen with one button at a time: Accept, On my way, I have arrived, Done"; SB:102 — "the driver can also wait or abandon".
- SB:113 — "Later a Leave screen: pick Fri 3 and Sat 4 Jan, Send, 'Waiting for your owner', then 'Approved...'".
- SB:127 — Emergency: "three big buttons (Accident, Breakdown, Other); taps Breakdown; 'Your owner has been told. Time and position were sent', with a Call owner button."
- SB:142 — late start: driver "still off duty at first; taps Start duty at 08:42"; then "banner 'Pay notice' and a screen with the amount, the evidence and the plain explanation, no reply field; 'Seen' appears."
- SB:163 — payday: "the Pay tab with the figure so far; a notice 'Payment from your owner, Rs 54,200'; two buttons Received / Not received; later the statement with Confirmed / Not confirmed."
- SB:176 — rewards: rows "Pending", "Payable", "Approved, paid in the pay run", banner "Reward approved".
- SB:183 — league: "after the week closes the highlighted row moves up to 8"; handle "AmberHeron · you" at 9; SB:187 — "the sketch shows three handles above and below".

## 3. Words marked unsure in the transcript (quoted as unsure)

All from DVF section 7 readings (the Urdu is raw ASR output of low quality: DVF:9 — "many words are wrong"; DVF:194).
- DVF:200 (seg 0, 0:00-0:04) — "... our owner's app will get the code, [not on his SIM?]" `[?]`; DVF:329 — "the SIM remark in segment 0 is the least sure word group in the pairing speech."
- DVF:201 (seg 1) — the verify/connect sentence carries no `[?]` in the table but DVF:28 marks it `[?]`: "he [the driver] verifies the code from his side; both get connected with each other" `[?]`; DVF:70 same `[?]`.
- DVF:204 (seg 4, 0:15-0:29) — "[...] and the contract setup is done. The rest: location, battery access, whatever things, and consent, all got accepted [by] the driver; duty start was done." `[?]`
- DVF:210 (seg 10) — "from home to school, reached [?]".
- DVF:211 (seg 11) — "if an extra errand is sent, to the pharmacy, a request goes, he accepted it ..." `[?]`.
- DVF:214 (seg 14) — "... a transaction will come out and go on to the owner [?]".
- DVF:218 (seg 20-21) — "approval [from] the owner; leave gets approved, [...]" `[?]`.
- DVF:221 (seg 24) — "it will give a compass direction, and how far away it is" `[?]`.
- DVF:224 (seg 27) — "after that, as you saw, the traffic alert issue, [a] closure [?]" `[?]`.
- DVF:230 (seg 33) — "and this is that, we know that the driver [does not arrive] late [...]" `[?]`.
- DVF:232 (seg 35) — "[...] then he will send the deduction confirmation; it will come in the driver's own app that you were this late so a deduction of this much is made" `[?]`.
- DVF:233 (seg 36) — "... [for which] you [enter] an arbitrary number; he asked for its approval; he approved" `[?]`.
- DVF:234 (seg 37) — "[...] it comes back to the driver. The face check... an aggregation of multiple metrics" `[?]`.
- DVF:235 (seg 38-44) — "[...] 82 is the score; so [that is the] max [?]; the whole report will come to the driver... over the limit how many percent ..." `[?]`.
- DVF:236 (seg 45) — "... all of that is with him; and a score will come to the owner" `[?]`.
- DVF:239 (seg 49) — "so [...] monthly payment mechanism, the deduction is cut, the payment went to the driver [...]" `[?]`.
- DVF:240 (seg 50) — "the statement goes; confirmed; with the approval of both [...]" `[?]`.
- DVF:241 (seg 51) — "[...] will keep going on" `[?]`.
- DVF:243 (seg 53) — "and this goal that is coming here, an incentive should come [?]".
- DVF:245 (seg 55) — "[and come on] time, then you [get] this, an advance bonus" `[?]`.
- DVF:246 (seg 56) — "in it you will get 3000, an arbitrary number, and he approved it; he will get whatever he gives" `[?]`.
- DVF:247 (seg 57) — "he has extra to give too, whatever comes on his app, all of it" `[?]`.
- DVF:248-251 (seg 58-61) — league speech all `[?]`: "if the drivers inside compete anonymously with each other, whose score comes out best"; "top 5, top 10 or however many, whose score comes, their [...]"; "will [get] a bonus. This is the league I may have mentioned."; "its ranking: [the driver] can share it, that this is how well I am doing compared with other drivers".
- DVF:252 (seg 62) — "and with that, [a question?]" `[?]`.
- DVF:185 — "the transcript of this stretch is poor" (2:54-3:46 driving score speech).
- Unsure marks inside the flow section: DVF:26 `[?: "not on his SIM"]`; DVF:38; DVF:41; DVF:43; DVF:45; DVF:48; DVF:49; DVF:50; DVF:55; DVF:54.
- Not word-unsure but marked inferred [I]: DVF:31 — driver's "Send to owner" tap "not visible"; DVF:40 — "Start duty" tap "cut between 0:26 and 0:28"; DVF:71 — name source "[I]".

## 4. What is NOT shown (stated as absent, or simply not appearing)

Stated absent by the documents:
- Install and account creation: DVF:65 — "Not in the video."; DVF:114 — "Not seen... how the driver's phone gets the app; what the driver's sign-in is"; DVF:167 — "how each person gets and opens the app, and what 'Both sign up' (passkey) looks like? (The video starts after it.)"
- Failure in pairing and elsewhere: DVF:73 — "Failure is not shown: no wrong code, expired code, offline phone, 'Not now' on a permission, 'Decline' on the profile or 'Not received' on payment. The speaker mentions no failure either."
- Code expiry / New code: DVF:72 — "Nothing in the video shows what happens at 0:00 or after 'New code' is tapped."; DVF:171 — what happens at countdown end / what "New code" does.
- Verification step: DVF:70 — "No verification screen or spinner is shown"; DVF:170 — what is checked on "Join", what driver sees while checking or on failure (wrong digit, expired code, no network).
- Other join channels: DVF:68 — "no link, no message, no sound, no Bluetooth"; DVF:168 — "can it also travel as a link, a message or a scan? ... neither is used"; DVF:169 — whether any message goes to the driver's phone number.
- Second device / re-pair / unpair / second driver or owner: DVF:78 — "Not in the video."; DVF:173; SB:255 — not drawn: "a new or reset driver phone OW-05 and DR-06".
- Driver's name source: DVF:172 — "no name was typed before 'Imran joined'".
- Profile decline / bad photo: DVF:174 — not shown.
- Permissions refused: DVF:177 — what driver sees if "Not now" is chosen on Notifications, Location or Keep running: not shown ("Allow" only).
- Permission-step gap: DVF:33 — "the 08:15-08:30 gap is not shown".
- Monitoring contract content: DVF:176 — "the video never opens it".
- Owner setup actions: DVF:76 — "the video does not show what the owner enters"; DVF:175.
- Which tap starts duty: DVF:178; DVF:40.
- Reply field on pay notice: DVF:50 — "There is no reply field."; SB:142 same. Language switch: DVF:183 — "'اردو' ... is never tapped".
- "Not received" / "Not confirmed": DVF:186 — what owner sees: not shown.
- "Accident" / "Other" outcomes: DVF:181 — not shown; "Breakdown" only.
- Driver's phone details never seen: DVF:114 — "the driver's profile photo; any driver setting; the driver's Pay tab beyond the screens above; any chat."
- Network/data path: DVF:190 — "no server, internet or network state is mentioned or shown".
- Real vs illustration: DVF:188 — speaker says nothing; page labels driver phone "sketch".
- Driver screens not in the prototype (SB:254-256, "Still not shown"): driver face enrolment DR-05, driver self-export DR-34, payout details DR-07, "arrival check DR-10, navigation hand-off DR-11, driver-added items for review DR-14, photo quality check DR-18, parking photo DR-21, call or WhatsApp the owner DR-24 (buttons are drawn, not used)"; "new or reset driver phone ... DR-06".
- Driver incentive items not drawn: SB:234 — "the flag-cancels-a-pending-reward case (RWD-06, said, not drawn)"; SB:232 — driving score "Said in scene 15's note; not drawn"; league anti-gaming and quarterly reset.
- League: SB:187 — "ILLUSTRATIVE, and not in the first release"; DVF:187 — what "Next release" means is unclear in the video.
- Owner-side fingerprint on other approvals: DVF:182 (owner side, listed for completeness).
- Possibly missed screens: DVF:7 — "Screens shorter than about 0.3 s could still have been missed."
- Replay: DVF:179, DVF:46 — 1:13-1:23 repeat unexplained.

DONE
