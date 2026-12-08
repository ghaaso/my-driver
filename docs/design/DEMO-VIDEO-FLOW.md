# Demo video flow: what the video shows and says

Session P48 (kind read). Source: `C:\Users\User\Downloads\20261207-2226-52.6202020.mp4` (140 MB, 5:28.3, 1556x1164, 30 fps, H.264 + AAC stereo 48 kHz). Discovery only: this describes; it judges and proposes nothing. The video, its frames and its sound are not in the repo; work files are in `C:\my-driver-work\demo-video\` (outside the repo).

**Evidence marks.** `[S m:ss]` = seen in a frame at that time. `[H n]` = heard, transcript segment n (section 7). `[I]` = inferred by this session. Time codes are `m:ss` from the start of the video; frames were sampled every 2 s and then re-sampled 1.5-3 per second wherever the screens changed fast, so a time code is accurate to about 1 s. Transcript time codes are accurate only to the speech chunk (about 5-15 s), not to the word.

**What was read.** 79 images in all (limit 150): 9 contact sheets of the 2-second sample (164 frames), 59 single frames (900-1000 px wide) read for text, 7 denser sheets of fast stretches (0:02-0:08, 0:07-0:15, 0:15-0:27, 0:54-1:02, 1:06-1:22, 2:23-2:38, 3:46-4:12) and 4 full-size zoom frames. A scene-change scan (every phone-screen change, 6 samples per second) showed that nothing changes between 2:53 and 3:46, 1:47-2:00, 4:12-4:28 and 4:58-5:18 except the cursor and small animations, so no screen was skipped in those stretches. Screens shorter than about 0.3 s could still have been missed.

**Sound.** The sound track is speech (one voice, Urdu with English words; mean level -15.7 dB). It was transcribed on this PC only, with the `whisper` filter of the installed `ffmpeg` and the multilingual "small" model `ggml-small.bin` (downloaded from the whisper.cpp project's official model source into the work folder), language locked to Urdu. The quality is low: many words are wrong. The transcript is therefore given raw (section 7) with this session's reading beside it; words that are unsure are marked `[?]`. A first run with language auto-detect (kept in `transcript-auto-partial.srt`, 8 segments, stopped) flipped between Hindi script and Urdu script and was worse; it agrees with the Urdu run on the first two sentences.

## 1. What the video is

- A screen recording of a page titled "My Driver: the driver and the owner, in parallel": two phone frames side by side, left "Driver" with a small chip "sketch", right "Owner", a clock in the middle ("DAY 1" over "08:00", later "DAY 2 · MON", "DAY 18 · WED", ... "DAY 51 · MON"), and a dotted line between the phones on which a glowing dot travels when something passes from one phone to the other. [S 0:00, 0:04, 0:16, 0:24]
- It is a scripted walk through one household over 51 simulated days with a driver named "Imran" ("Imran Khan" on the owner's screens). Both phones are shown at once; the cursor and tap ripples are visible, so one person is clicking through it. [S throughout]
- It is the prototype in `prototype\showcase` playing (page title, "Driver ... sketch", "Owner", the dotted beam labelled "in person", every screen text matched in section 5). The prototype has 19 scenes; the video shows 18 of them in the prototype's order; the first scene ("Sign up: both sign up, passkey") is not in the video, which begins at 08:00 of Day 1 with the driver on "Join a household". [I, from `prototype\showcase\js\scenes.js:30-60` against [S 0:00]]
- The narrator speaks over it continuously from 0:00 to about 5:27 [H 0-62]. No caption, note or subtitle of the page is visible in any frame [S].
- Whose screen: the right phone is the owner's app (the screens of `docs\design\UI-PLAN.md`, per `scenes.js:10`); the left phone is a driver app that exists only as this sketch. The page's own footer says the driver screens are illustrative and "not designed yet" (`prototype\showcase\index.html:34`); that footer is not visible in the frames. [S for the "sketch" chip; the footer text is from the file]

## 2. The flow, in order

Each step: time, side, screen and its texts, what is done, what is said. Both phones change at once in most steps; "D" = driver phone, "O" = owner phone. Clock text is the video's own.

1. **0:00-0:02, Day 1 08:00, both.** [S 0:00]
   D: screen "Join a household" (no tab bar): "Enter the owner's code", four empty boxes, small text "The owner shows it in person", buttons "Join" and "Scan QR".
   O: tab Home (tabs Home, Day, Money, Household), screen "Home": cards "1 Show the invite code / Driver joins in person", "2 Driver's profile / Waiting for the driver", "3 Accept the profile / Photos and licence to decide", then "0 of 9 done / All steps" with an empty bar.
   Said [H 0, from 0:00]: the code comes up on the owner's app `[?: "not on his SIM"]`.
2. **0:02-0:04, Day 1 08:05, O.** Owner taps card 1. [S 0:02] Screen "Invite your driver": label "CODE", boxes "4 7 1 9", a clock icon with a countdown that starts at "10:00" and runs down in real time (9:59 at 0:03.6, 9:54 at 0:05.6), a small black-and-white block pattern (stands in for a QR), button "New code", back arrow. D unchanged.
3. **0:04-0:06, both.** A glowing dot travels along the dotted line from the owner phone toward the driver phone with the label "in person" under it [S 0:03.8-0:05]. D: the four boxes fill with 4, 7, 1, 9 one after another [S 0:04.4-0:05.3]; the driver taps "Join" (ripple, phone outlined) [S 0:05.6]. Said [H 0-1]: the code shows on the owner's app; "he [the driver] verifies the code from his side; both get connected with each other" `[?]`. "Scan QR" is never tapped.
4. **0:06-0:08, both.** D cross-fades to "Your profile" (tab Me active; tabs Duty, Pay, Me). O returns to Home with a banner "Imran joined / Waiting for his profile"; the chain now reads "Driver's profile / Waiting for the driver" (hourglass), "Accept the profile / Photos and licence to decide", "4 Contract accepted / Waiting for the driver", "1 of 9 done", and a new card "Imran / Joined / Not on duty". [S 0:06-0:08]
5. **0:08-0:13, Day 1 08:05 then 08:15, D.** "Your profile": five tiles "NIC front", "NIC back", "Licence", "Selfie", "Photo", and three fields "NIC", "Licence", "Expiry", button "Send to owner". The tiles turn green with ticks one by one (0:10-0:12) and the fields fill: NIC "35202-1234567-1", Licence "LHR-0425-8891", Expiry "14 Mar 2029" [S 0:10-0:13]. Said [H 2-3]: "now CNIC, licence, selfie and the photo, all those are prerequisites"; "he uploaded them".
6. **0:13-0:16, both.** D taps "Send to owner" [I; the tap itself is not visible]; D shows "Profile" with an hourglass and "Waiting for the owner" [S 0:13.5]. O: banner "Profile to decide / Imran sent his documents" [S 0:14.2], then a screen with "Imran Khan / New profile", "EVIDENCE" with the five ticked tiles, "● Phone camera, signed", buttons "Accept" and "Decline" [S 0:15]. The owner taps "Accept".
7. **0:16-0:19, Day 1 08:15, both.** D: green check, "Accepted" [S 0:16-0:18]; a dot crosses the dotted line [S 0:16]. O: Home, "2 of 9 done" then "3 of 9 done", next steps "Named places / Home, school, parking", "Shifts / Work and rest days".
8. **0:19-0:24, Day 1 08:30, D** (the clock jumps from 08:15 to 08:30 at about 0:19; the 08:15-08:30 gap is not shown). Four full-screen permission asks, each with "Allow" and "Not now" [S 0:19.3, 0:20, 0:21.3]:
   - "Allow" header, bell, "Notifications / Reminders and notices"
   - "Allow" header, pin, "Location / Only while you are on duty, even when the app is closed" (ripple on Allow at 0:20)
   - "Allow" header, battery, "Keep running / So duty is not stopped by the phone"
   - then "Your consent": three switches "Location during duty", "Photos for fuel and expenses", "Pay records", a row "Monitoring contract / Read and accept", button "Accept"; the switches turn on one after another (0:22-0:24) [S].
   O in the same time: its steps tick down without the owner doing anything on screen: "Named places", "Shifts", "Vehicle / Car and fuel", "Pay settings / Period, floor, deductions", "Face enrolment code / Only if face checks are on"; the counter goes 4, 5, 6 of 9 [S 0:20-0:22]. Said [H 4]: "... contract set up done; the rest, location, battery access, whatever things and consent, all got accepted [by] the driver; duty started" `[?]`.
9. **0:24-0:28, Day 1 08:30.** D: tab Duty: "Imran / Shift 08:00 / Off duty" and a large round "Start duty" button. O: "Setup complete / The driver can start duty", "9 of 9 done" with a full bar, card "Imran / Joined / Not on duty"; the owner phone is outlined as the active one [S 0:24-0:26].
10. **0:28-0:32, Day 2 Mon 08:00.** D: same screen, green ring, "On duty" with a check, dark banner "My Driver · On duty / Location is being recorded", "Imran / Monday / ● On duty". The tap on "Start duty" is not visible (cut between 0:26 and 0:28) [I]. O Home: "TODAY / On duty · at Home / ● Present ● Synced just now", "NEEDS YOU / Nothing waiting / 0 Urgent 0 Daily 0 Record", driver card "Imran / On duty" with four icon buttons (phone, message, location pin, a bin-like icon), "MONEY / Nothing waiting / Next payday 30 Dec" [S 0:28]. 0:30 owner opens the Day tab: "Monday", "TODAY / On duty / ● Present", "08:00 Duty on / At Home" [S 0:30]. Said [H 5-7]: "duty start has happened, at what time it happened"; "and it keeps moving on"; "now call, message, all those options are inside the app".
11. **0:34-0:41, Day 2 08:35, trip.** D: banner "Leaving Home / Start a trip?" (0:34) [S]; then "Trip" with a street map, route and "Home → School / Trip running / ● Driving" (0:36); O: "Live position" with the same map, "Imran · on duty / Updated just now / ● Live" [S 0:36]. 0:40: D "Arrived · School / 6.4 km · 22 min"; O Day tab "On duty · at School", "08:00 Duty on / At Home", "08:41 Home → School / 22 min · 6.4 km" [S 0:40]. Said [H 8-10]: "through the map, live geo-position"; "his live location will be known"; "from home to school reached" `[?]`.
12. **0:44-0:55, Day 2 11:00, errand.** O: "Send errand": "WHERE" chips "School", "Pharmacy" (selected), "Bank"; "WHEN" chips "Now", "11:30" (selected), "Later"; button "Send" [S 0:46]. D: banner "New errand / Pharmacy · 11:30", card "Pharmacy, Gulberg / 11:30", "● Accepted", button "On my way" [S 0:48]. O: "Errand": "Pharmacy, Gulberg / 11:30 · Imran / ● Requested", a vertical timeline "Requested 11:02, Accepted, On the way, At the pharmacy, Done", button "Cancel" [S 0:48]. The driver's button changes "On my way" (0:48) → "I have arrived" (0:50) → "Done" (0:52) → "✓ Finished" (0:54); the owner's timeline ticks each step and ends "Done" [S 0:50-0:54]. Said [H 11-12]: "if an extra errand is sent to the pharmacy, a request goes, he accepted it"; "tracking: at the pharmacy, when it happened, when not, all done".
13. **0:55-1:02, Day 2 13:15, fuel.** D: camera screen "Fuel fill" with a viewfinder and round shutter button, three shots in turn: "Pump display" (green digits 28.40), "Odometer" (048,617), "Receipt" (0:55-0:58) [S]. Then "Confirm / FROM THE PHOTOS": "Litres 28.4", "Price Rs 290", "Amount Rs 8,236", "Odometer 48,617 km", "● Full tank ● 3 photos", button "Confirm" [S 0:58]. O (Day tab "Monday"): a new line "Fuel · 28.4 L / Rs 8,236 · odometer 48,617" appears under "Errand: Pharmacy / Done" at about 1:00 [S 1:00]. Said [H 12-14]: "now the odometer details ... the receipt, he will take its photo"; "the transaction will come out and go over to the owner" `[?]`.
14. **1:02-1:06, Day 2 13:40, checklist.** O (Household tab): "Checklists": "Before trip / Checklist template / ● Published", "STEPS": "Tyres look fine ... Check", "Fuel is enough ... Choice", "Odometer ... Number", "Dashboard photo ... Photo"; "SHOWN TO THE DRIVER / Before every trip / ● Required ● Imran" [S 1:02]. D: banner "Before trip / Checklist · 4 steps"; then "Before trip" list "Tyres look fine (Check)", "Fuel is enough (Choice)", "Odometer 48,617 (Number)", "Dashboard photo (Photo)" ticking one by one, button "Finish"; then "✓ Finished" [S 1:04-1:06]. O Day tab then shows "13:46 Checklist: Before trip / 4 of 4 · photos attached" [S 1:08]. Said [H 15-17]: "now there is a checklist for before the trip and after the trip; when all that is complete ..."
15. **1:08-1:12, leave.** D (Me tab): "Leave": "WHICH DAYS" "Fri 3 Jan" and "Sat 4 Jan" selected, "Sun 5 Jan"; "KIND" "Casual" (selected), "Sick"; button "Send" [S 1:08]. D then "Leave · Fri 3 – Sat 4 Jan / Casual / ● Waiting for your owner" (1:10) [S]. O: banner "Leave to decide / Imran · Fri 3 – Sat 4 Jan"; screen "Imran Khan / Casual leave", "DETAILS": "Days Fri 3 – Sat 4 Jan", "Kind Casual", "Shift days 2", "● Streak is not broken", buttons "Approve" and "Decline" [S 1:10]. Owner taps "Approve" [S 1:12]; D: "Leave · Fri 3 – Sat 4 Jan / Casual / ● Approved", note "Approved leave does not break your streak." [S 1:12]. Said [H 18-21]: "there is also a leave request in the system; if he wants to request leave for a few days he sends it on to the owner; approval by the owner [?]; leave gets approved".
16. **1:13-1:23, repeat.** From 1:13 the video returns to D "Before trip / ✓ Finished" with O "Checklists" and plays steps 14 (end) and 15 again: Monday timeline (1:14), leave form (1:16), "Waiting for your owner" (1:17), "Leave to decide" (1:18), "Approved" (1:20-1:21), O back on Home. [S 1:13-1:21 on the dense sheet; the 2 s sample shows the same sequence at 1:12-1:20]. Why it repeats is not said. [I: a replay or a step back by whoever drives the page; unknown]
17. **1:24-1:44, Day 2 15:30, find my driver.** O: "Find my driver": a large ring with an arrow, "300–400 m / Imran is that way", "● Live · 15 min", buttons "Call" and "WhatsApp" (1:24) [S]; at 1:26 the text becomes "Under 50 m / Close · look around" and stays so while the ring pulses (1:26-1:42) [S]. D: the Duty screen gains a card "Your owner is finding you / Shown the whole time · 15 min" [S 1:24]. 1:42: O shows "—" / "Session ended" / "● Ended"; the card on D disappears [S 1:42]. Said [H 22-25]: "now there is a find-my-driver option"; "it will give a compass direction and how far away"; "with call and WhatsApp options, whether the driver is there or not".
18. **1:44-2:04, Day 2 16:20 and 16:34, traffic alert and emergency.** D: Duty "On duty" (1:44) [S]; at 1:46 an alert card "ALERT / Closure near School / Your 17:00 pickup may be late / ● Until 19:30" and a banner of the same title; O: banner "Closure near School / The 17:00 pickup may be late"; the Home "NEEDS YOU" card turns amber "Closure near School" with button "Open" and counts "0 Urgent 1 Daily 0 Record" [S 1:46]. 16:34 (1:48-2:00): D under the banner shows "What happened?" and three red-outlined buttons "Accident", "Breakdown", "Other" [S 1:48]; the cursor moves over "Breakdown" for about 12 s [S 1:50-2:00]. At 2:00 "Breakdown" is tapped [S 2:00]: D "Emergency / ✓ Your owner has been told / Time and position were sent", button "Call owner" [S 2:02]; O: banner "Emergency · Breakdown / Imran · 16:34", then "Emergency": "Breakdown / Imran · 16:34 · on duty / ● Urgent", a map with route and a blue dot, "Near Gulberg Main Blvd / Position at 16:34", buttons "Call Imran" and "WhatsApp" [S 2:02-2:04]. Said [H 27-32]: "after that, as you saw, the traffic alert ... closure `[?]`"; "near school too, a late-traffic alert"; "and the driver sends these from his app"; "a prompt comes to the driver: accident happened, breakdown happened, something"; "the driver will explain it and send it on; they [the owner] can call him".
19. **2:06-2:10, Day 2 17:30, end of day.** D: "On duty" with a new button "End duty" (2:06); then "Start duty" (off) and a card "TODAY / 7 h 40 Hours / 62 km Distance" (2:08) [S]. O: "Off duty · day closed / ● Present ● 7 h 40 · 62 km" [S 2:08]. Said [H 33]: "and this is that, we know that if the driver does not arrive late [?]".
20. **2:12-2:26, Day 3 Tue 08:20-08:42, late start and deduction.** O: banner "Duty not started / Shift 08:00 + 15 min grace" (red), card "TODAY / Not started / ● Grace passed ● Shift 08:00" (2:12) [S]; at 2:14 a flag screen: "Late start / Duty not started by 08:15 + 15 min / ● Soft", "AMOUNT AND RULE / Rs 800 proposed / Deducted only if you confirm", a row "No duty record yet / Evidence", buttons "Confirm" and "Dismiss" [S 2:14]. 08:42 (2:16): D shows "On duty" (the driver started 27 minutes late); the O row now reads "Duty on at 08:42 / Evidence" [S 2:16]. Owner opens "Evidence" (2:18): "08:00 Shift starts", "08:15 Grace ends / No duty record", "08:42 Duty on / Signed on the phone", "PROOF / ● Phone clock matches ● Record chain intact", a switch "English | اردو", text "Imran started duty 27 minutes after the shift began. You decide whether this affects his pay." [S 2:18]. Back on the flag, owner taps "Confirm" (2:20): a sheet "Confirm deduction / Rs 800 / Late start · 08:42 · from Imran's pay" with "Confirm" and "Not now" [S 2:20]; a "Confirm with your fingerprint" sheet flashes (2:22) and then "✓ Deduction posted / Imran gets the evidence and a plain explanation." [S 2:22]. D (2:24): banner "Pay notice / A deduction of Rs 800"; Pay tab: "DEDUCTION / − Rs 800 / Late start · Tue", "EVIDENCE" (the three times), the same "English | اردو" switch, "Your duty started 27 minutes after the shift. Your owner confirmed a deduction.", "● Delivered" and later "● Seen" [S 2:24-2:26]. There is no reply field [S]. Said [H 34-35]: "time passes, then a deduction prompt comes to him [the owner]"; "he will send the deduction confirmation; it will come in the driver's own app that you were this late, so a deduction of this much is made" `[?]`.
21. **2:28-2:42, Day 18 Wed 12:00, advance and expense.** D (Pay tab): "Advance / AVAILABLE NOW / Rs 22,000 / Of your pay so far", "HOW MUCH" chips "Rs 10,000", "Rs 15,000" (selected), "Rs 20,000", button "Ask" [S 2:28]; then "Rs 15,000 / Advance request / ● Waiting for your owner" [S 2:30]. O: banner "Advance to decide / Imran · Rs 15,000"; "Advance request": "Imran Khan / Asks for an advance", "REQUEST / Asked Rs 15,000 / Available Rs 22,000 / Taken from December pay", "● Within your policy", "Approve" / "Decline" [S 2:30-2:32]. After approval D shows "Rs 15,000 / Taken from December pay · ● Approved" (about 2:31) [S 2:31, dense sheet]. D then "Expense": "WHAT FOR" chips "Parking" (selected), "Toll", "Other"; "Amount Rs 1,200" with a ticked "Receipt" tile; switch "Out of pocket | From the float"; button "Send" [S 2:33]; "Rs 1,200 / Parking · receipt photo attached / ● Waiting for your owner" [S 2:35]. O: banner "Expense to approve / Imran · Parking · Rs 1,200"; "EXPENSE / Parking Rs 1,200 / Evidence Receipt photo / Paid by Imran", "● Receipt attached", "Approve" / "Decline" [S 2:36]. D after approval: "Rs 1,200 ... ● Approved", note "Paid back in the next pay run." [S 2:40-2:42]. Said [H 36]: "inside it there is a system: approval [was] asked, he approved ... and receipt; now this one is an expense: any extra expenses, a parking ticket or whatever ... he asked for approval; he approved".
22. **2:48-2:52, Day 26 Thu 08:00, face check.** D: "Face check": dark camera view, dashed oval with a smiley, "Turn your head left" (2:48) [S]; then a green check, "Verified" (2:50) [S]. O: Home "TODAY / Not started / ● Shift 08:00" and then Day tab "Monday / On duty ... / Duty on / Face check passed" [S 2:50]. Said [H 37]: "face check, all those things he asked for".
23. **2:52-3:46, Day 26 18:00, driving.** O: "Driving": "DRIVING SCORE · THIS WEEK" ring "64" (2:52) that counts up to "82" (2:54), five bars "Last 4 weeks, then this week", "BIGGEST CHANGE / Harsh braking per 100 km 4.1 · avg 2.3", row "All 9 metrics" [S 2:52-2:54]. D (Me tab): "My driving": "THIS WEEK · YOUR OWN FIGURES": Distance 312 km; Moving time 14 h 20; Top speed 84 km/h; Over the limit 3 %; Speeding episodes 2; Harsh braking /100 km 4.1 · avg 2.3; Harsh acceleration /100 km 1.2 · avg 1.4; Harsh cornering /100 km 0.8 · avg 0.9; Speed variation Low; footnote "Each figure is beside your own average of the last 4 weeks." [S 2:54]. These two screens stay unchanged for 52 s while the cursor wanders over the ring and "All 9 metrics" (nothing is tapped) [S 2:54-3:46]. Said [H 37-48]: "now the driving score will be calculated, an aggregation of multiple metrics"; the score is 82; "the whole report will come to the driver ... harsh braking, harsh acceleration, cornering, ..."; "a score will come to the owner; he will not see all these; he can open 'all 9 metrics' and look, but he doesn't have to"; "now 82 is a good score".
24. **3:46-4:07, Day 30 18:00, payday.** D (Pay tab): "Pay": "PAY SO FAR / Rs 54,200 / 1–30 Dec · net", "Base pay Rs 55,000", "Late start − Rs 800" (3:46) [S]. O Home: "Off duty · day closed" and a card "MONEY · PAYDAY" with a six-segment stepper, "Hours to approve", button "Approve hours" [S 3:46]. Steps on O: "Pay run" with "HOURS · 1–30 DEC / 208 h / ● 26 work days ● No open duty", "Approve hours" (3:48); "PAYSLIP / Base pay Rs 55,000 / Late start deduction − Rs 800 / Net Rs 54,200", "Run pay" (3:50); "RELEASE" chips "Pay now" / "Hold", button "Release" (3:51); "✓ Released", button "Record payment" (3:53); "Record payment": "KIND / Salary", switch "Bank | Raast | Wallet | Cash", "AMOUNT / Rs 54,200 / To Imran · ••• 4821", button "Record" (3:54); a sheet "Confirm with your fingerprint / Rs 54,200 · Bank" (3:55) [S]. Then O "Payment": "SALARY / Rs 54,200 / ● Waiting for the driver", "18:05 Recorded / Bank · Rs 54,200", "Waiting for Imran" (3:56) [S]. D at the same time: banner "Payment from your owner / Rs 54,200 · Bank", card "PAYMENT FROM YOUR OWNER / Rs 54,200 / Bank · ••• 4821 · today", buttons "Received" and "Not received" (3:56-3:58) [S]. The driver taps "Received": D "✓ Received / Rs 54,200 · Bank" (3:59); O "Imran: Received", "Posted"; O Home "Payment received" with "Send statement" (4:01) [S]. D: "STATEMENT · 1–30 DEC / Earned Rs 55,000 / Deductions − Rs 800 / Paid Rs 54,200", buttons "Confirmed" and "Not confirmed" (4:02) [S]; O "Statement sent". Driver taps "Confirmed": D "✓ Confirmed / Statement 1–30 Dec" (4:04); O "Statement confirmed" (4:05) [S]. Said [H 49-50]: "monthly payment mechanism ... the deduction is cut, the payment goes to the driver"; "statement will go; confirmed; with approval of both ..." `[?]`.
25. **4:07-4:28, Day 31 Tue 09:00, goal and progress.** O (Money tab): "Rewards": "BUDGET AND RULES / Budget Rs 10,000 / Cap per period Rs 4,000 / ● Locked once the period starts", "GOAL / No goal for this period yet", button "Propose a goal" (4:07) [S]. D: banner "A goal from your owner / Clean on-time days · Rs 3,000"; screen "FROM YOUR OWNER / Clean on-time days / Target 24 of 26 scheduled days", "REWARD IF REACHED / Rs 3,000 / Paid after the week closes and the review window.", "The rules were fixed before the period began. You can read them any time.", buttons "Accept" and "Not now" (4:08) [S]; O goal card: "Clean on-time days / Target 24 of 26 days · reward Rs 3,000 / ● Waiting for Imran". The driver taps "Accept": D "✓ Goal accepted" (4:10); O "● Accepted by Imran / 0 of 24 days" [S 4:10]. D "My progress": "THIS WEEK" ring that counts up to "78", "Your baseline 74 · provisional", "Against your baseline +4", "Clean on-time days / Goal: 24 days · Rs 3,000 / 18 / 24" with a bar, "12 days in a row / 1 freeze day left this month" (then "13 days in a row"); the owner's goal bar fills as days pass [S 4:11-4:28]. Said [H 51-57]: "a weekly score will come to the driver, how good it was and its baseline, how much improvement"; "the goal, clean on-time days; we set a threshold; if you work this well for this many days you will get an advance bonus of 3000 `[?]`, an arbitrary number; he approved, he will get whatever he gives; extra too".
26. **4:30-4:56, Day 37 Mon 18:00 to Day 40 Thu 09:00, reward and thank-you.** D (Pay tab): banner "Goal reached / Clean on-time days: 24 of 26"; "Goal: clean on-time days / Waiting for the review window / Rs 3,000 ● Pending" and button "Read the rules" (4:30) [S]; at Day 40: "Review window closed / Rs 3,000 ● Payable" (4:32-4:46) [S]. O: banner "Reward due for approval / Imran · Rs 3,000"; "Imran Khan / Goal reached", "CLEAN ON-TIME DAYS / Goal 24 of 26 days / Reached 24 of 26 days / Reward Rs 3,000 / Paid from Reward budget", "● No flag in the review window", buttons "Approve" and "Not now" (4:48) [S]. D "My rewards": "Rs 3,000 ● Approved / Paid in the pay run" (4:50) [S]. O "Thank-you": "AMOUNT" chips "Rs 500", "Rs 1,000" (selected), "Rs 2,000"; "REASON" chips "Careful in the rain" (selected), "On time all week", "Went the extra mile"; "Paid from your reward budget · Rs 6,000 left"; "Send" (4:50-4:52) [S]. D: banner "A thank-you from your owner / Rs 1,000 · Careful in the rain"; a card "Thank-you / Rs 1,000 / Careful in the rain / ● Paid" (4:52-4:56) [S]. Said [H 53-57] (see 25).
27. **4:58-5:27, Day 44 Mon 09:00 and Day 51 Mon 20:00, weekly league.** D (Me tab): "League": "Weekly league / Drivers from other homes", chip "Next release", text "Anonymous. Off until you join. Leave any time. Nobody sees your name, home or photo.", switch "Join the league" (on), button "Join" (4:58-5:14) [S]. O "Rewards": the goal card "24 of 24 days" and a row "League / Only what Imran chooses to share / Not shared" [S 4:58]. From 5:16 (the clock still says Day 44 09:00, then turns to Day 51 20:00 at about 5:18): D "League": "Silver" chip, "Top 30 % this week / Gap to the next place: 2", "Next release", a list "5 NobleKite, 6 CalmWren, 7 SunnyIbis, 8 AmberHeron · you (highlighted), 9 RapidHeron, 10 MellowFox, 11 SteadyCrane", switch "Share my tier with my owner" (off at 5:16, on from about 5:20) [S 5:16-5:26]; O row becomes "Silver · shared" [S 5:20]. The video ends on this screen at about 5:27 [S]. Said [H 58-62]: "but inside [the app] if the drivers compete anonymously with each other for the best score, the top 5, top 10 or however many get a bonus; this is the league I may have mentioned"; "its ranking: [the driver] can share [it] ... how well I am doing against other drivers"; the last words are cut off ("and with that, question [?]").

## 3. The pairing (handshake), on its own

The video's pairing is steps 1-9 above, 0:00 to about 0:28. Every item says where it comes from.

| # | Step | What the video shows | Mark |
|---|---|---|---|
| P0 | Before pairing: getting the app, creating an account | Not in the video. It begins with the driver already on "Join a household" and the owner on "Home" at "DAY 1 / 08:00". The prototype has a "Sign up" scene before this (passkey on each phone) that was not recorded. | not in the video [I] |
| P1 | Who starts it | The owner. On Home, card "1 Show the invite code / Driver joins in person", tapped at about 0:02. The driver's own screen is waiting on "Join a household / Enter the owner's code". | [S 0:00-0:02]; said: the code comes up on the owner's app [H 0] |
| P2 | What the owner sees | "Invite your driver": "CODE", four digits "4 7 1 9", a countdown from "10:00", a small black-and-white block pattern, "New code". | [S 0:02] |
| P3 | What passes between them | A 4-digit code. The video draws a dot travelling from the owner's phone to the driver's phone with the label "in person"; the driver's screen says "The owner shows it in person" and the owner's card says "Driver joins in person". The driver then types the four digits. Nothing else is shown passing (no link, no message, no sound, no Bluetooth). The speaker says the code appears on the owner's app `[?: "and not on his SIM"]`. | [S 0:03.8-0:05.3]; [H 0] |
| P4 | What the driver does | Types 4, 7, 1, 9 into four boxes, taps "Join". A second button "Scan QR" is on the screen and is never used in the video. | [S 0:04.4-0:05.6] |
| P5 | Check | The speaker: "that code he verifies, the driver from his side; both get connected with each other" `[?]`. No verification screen or spinner is shown: the driver's screen changes straight to "Your profile" about 0.4 s after the tap. | [H 1]; [S 0:05.6-0:06] |
| P6 | What each side sees when it has worked | Driver: "Your profile" (tabs Duty, Pay, Me appear for the first time). Owner: banner "Imran joined / Waiting for his profile"; the chain shows "Driver's profile / Waiting for the driver" with an hourglass; counter "1 of 9 done"; a new card "Imran / Joined / Not on duty". The owner is told the driver's first name; no name is typed anywhere before this. | [S 0:06-0:08]; the name source is [I] |
| P7 | Code lifetime | The owner's countdown runs from 10:00 (9:54 when the driver taps Join). Nothing in the video shows what happens at 0:00 or after "New code" is tapped. | [S 0:02-0:05]; rest not in the video |
| P8 | Waiting and failure | Waiting is shown twice as hourglass states: owner chain "Driver's profile / Waiting for the driver" (0:08-0:13) and driver "Profile / Waiting for the owner" (0:13.5-0:16). Failure is not shown: no wrong code, expired code, offline phone, "Not now" on a permission, "Decline" on the profile or "Not received" on payment. The speaker mentions no failure either. | [S]; failure not in the video |
| P9 | After the code: profile | Driver fills the profile: five photos (NIC front, NIC back, Licence, Selfie, Photo) and three fields (NIC, Licence, Expiry), taps "Send to owner". Owner gets "Profile to decide / Imran sent his documents", sees the evidence tiles and "Phone camera, signed", taps "Accept" (a "Decline" is beside it). Driver sees "Accepted". | [S 0:08-0:18]; [H 2-3] |
| P10 | After the profile: permissions and consent (driver) | Notifications, Location ("Only while you are on duty, even when the app is closed"), "Keep running" ("So duty is not stopped by the phone"), then "Your consent" with three switches and a "Monitoring contract / Read and accept" row, "Accept". | [S 0:19-0:24]; location, battery and consent are also named in speech [H 4] `[?]` |
| P11 | After the profile: the owner's setup chain | Owner's steps tick by themselves while the driver does P10: "Named places", "Shifts", "Vehicle", "Pay settings", "Face enrolment code", ending "Setup complete / The driver can start duty", "9 of 9 done". The owner does nothing visible on these steps (the cursor stays still); the video does not show what the owner enters. | [S 0:16-0:26]; what the owner does is not in the video |
| P12 | Pairing is complete | Driver sees "Start duty" with "Imran / Shift 08:00 / Off duty". After the next jump (Day 2 08:00) the driver taps it and both phones show "On duty". | [S 0:24-0:30] |
| P13 | Anything about a second device, a re-pair, unpairing, a second driver or a second owner | Not in the video. | not in the video |

## 4. Everything the video shows or says of the driver's side

The driver phone: header text in bold at the top left, status bar with the clock and "4G" and a battery, a bottom tab bar "Duty / Pay / Me" (shown on every driver screen except "Join a household"; the tab lit differs by screen); the chip "sketch" next to the word "Driver" marks it as a sketch. [S]

Screens, in the order of the video (time, tab, name, texts):
1. 0:00, none, "Join a household": "Enter the owner's code", four boxes, "The owner shows it in person", "Join", "Scan QR".
2. 0:06, Me, "Your profile": tiles "NIC front", "NIC back", "Licence", "Selfie", "Photo"; fields "NIC", "Licence", "Expiry"; "Send to owner".
3. 0:13.5, Me, "Profile": hourglass, "Waiting for the owner". Then "Accepted" (green check).
4. 0:19-0:22, Duty, "Allow" x3: "Notifications / Reminders and notices"; "Location / Only while you are on duty, even when the app is closed"; "Keep running / So duty is not stopped by the phone"; each with "Allow" and "Not now".
5. 0:22, Me, "Your consent": switches "Location during duty", "Photos for fuel and expenses", "Pay records"; "Monitoring contract / Read and accept"; "Accept".
6. 0:24, Duty, "Duty" (off): "Imran / Shift 08:00 / Off duty", big "Start duty"; on duty: green "On duty", banner "My Driver · On duty / Location is being recorded", later a button "End duty"; after the day: "TODAY 7 h 40 Hours / 62 km Distance". Banner "Leaving Home / Start a trip?".
7. 0:36, Duty, "Trip": map, "Home → School / Trip running / ● Driving", then "Arrived · School / 6.4 km · 22 min".
8. 0:48, Duty, errand: banner "New errand / Pharmacy · 11:30", card "Pharmacy, Gulberg / 11:30 / ● Accepted", buttons in turn "On my way", "I have arrived", "Done", "✓ Finished".
9. 0:55, Duty, "Fuel fill": camera views "Pump display", "Odometer", "Receipt"; "Confirm" with "FROM THE PHOTOS" Litres 28.4, Price Rs 290, Amount Rs 8,236, Odometer 48,617 km, "● Full tank ● 3 photos".
10. 1:02, Duty, "Before trip" checklist (banner "Before trip / Checklist · 4 steps"): "Tyres look fine / Check", "Fuel is enough / Choice", "Odometer 48,617 / Number", "Dashboard photo / Photo"; "Finish"; "✓ Finished".
11. 1:08, Me, "Leave": days chips, kind "Casual" / "Sick", "Send"; then the status card "Waiting for your owner", then "Approved" with "Approved leave does not break your streak."
12. 1:24, Duty: extra card "Your owner is finding you / Shown the whole time · 15 min" (while the owner looks).
13. 1:46, Duty: alert card "ALERT / Closure near School / Your 17:00 pickup may be late / ● Until 19:30"; 1:48 "What happened?" with "Accident", "Breakdown", "Other"; then "Emergency / ✓ Your owner has been told / Time and position were sent" and "Call owner".
14. 2:24, Pay, "Pay notice": "DEDUCTION − Rs 800 / Late start · Tue", "EVIDENCE" (08:00 Shift starts, 08:15 Grace ends, 08:42 Duty on), "English | اردو", explanation text, "● Delivered" / "● Seen"; no reply field.
15. 2:28, Pay, "Advance": "AVAILABLE NOW Rs 22,000 / Of your pay so far", chips Rs 10,000 / 15,000 / 20,000, "Ask"; status "Waiting for your owner", then "Approved".
16. 2:33, Pay, "Expense": "WHAT FOR" Parking / Toll / Other, "Amount Rs 1,200", "Receipt" tile, "Out of pocket | From the float", "Send"; status "Waiting for your owner", then "Approved / Paid back in the next pay run."
17. 2:48, Duty, "Face check": "Turn your head left", then "Verified".
18. 2:54, Me, "My driving": the nine-line figures table (section 2, step 23) and the footnote.
19. 3:46, Pay, "Pay": "PAY SO FAR Rs 54,200 / 1–30 Dec · net", "Base pay Rs 55,000", "Late start − Rs 800"; "PAYMENT FROM YOUR OWNER Rs 54,200 / Bank · ••• 4821 · today" with "Received" and "Not received"; then "✓ Received"; then "STATEMENT · 1–30 DEC" (Earned Rs 55,000, Deductions − Rs 800, Paid Rs 54,200) with "Confirmed" and "Not confirmed"; then "✓ Confirmed".
20. 4:08, Me, goal offer "A goal from your owner" with "Accept" and "Not now"; "Goal accepted"; "My progress" (78, baseline 74 · provisional, +4, clean on-time days 18 / 24, "12 days in a row / 1 freeze day left this month").
21. 4:30, Pay, rewards: "Goal reached" banner; "Goal: clean on-time days / Rs 3,000" with "Pending", then "Payable", then "Approved / Paid in the pay run"; "Thank-you / Rs 1,000 / Careful in the rain / Paid"; "Read the rules"; screen title "My rewards".
22. 4:58, Me, "League": see step 27.

What the driver does by tapping: type the code and "Join"; fill the profile and "Send to owner"; "Allow" the permissions; switch on three consents and "Accept"; "Start duty" and "End duty"; "On my way" / "I have arrived" / "Done" on an errand; take three photos and "Confirm" a fuel fill; tick a checklist and "Finish"; choose days and kind and "Send" a leave; tap "Breakdown" (or "Accident", "Other") in an emergency; choose an advance amount and "Ask"; choose a kind and amount and "Send" an expense; do a face check; tap "Received" and "Confirmed"; "Accept" a goal; switch on "Join the league" and "Share my tier with my owner". [S]

What the driver receives: banners "Leaving Home / Start a trip?", "New errand", "Before trip", "Pay notice", "Payment from your owner", "A goal from your owner", "Goal reached", "A thank-you from your owner", an alert "Closure near School", a card "Your owner is finding you" and statuses (Accepted, Approved, Waiting for your owner, Delivered, Seen, Paid). [S]

Said of the driver, in the sound track (readings `[?]` where unsure): the driver uploads the documents [H 3]; the driver accepts location, battery access and consent [H 4]; the driver's duty start has a time [H 5]; the driver does a before- and after-trip checklist [H 15]; the driver can request leave [H 18-19]; the driver sends traffic alerts from the app [H 29]; a prompt asks the driver what happened (accident, breakdown) [H 30]; the driver explains and sends it on [H 32]; a deduction explanation arrives in the driver's app [H 35]; the driver asks for an advance and an expense and the owner approves [H 36]; the driver does a face check [H 37]; the driver gets the whole report of figures and the owner gets a score [H 37-46]; a weekly score and a baseline come to the driver [H 52]; the driver can share the league rank [H 61].

Not seen, though the owner's side implies them (all [I]): how the driver's phone gets the app; what the driver's sign-in is; the driver's profile photo; any driver setting; the driver's Pay tab beyond the screens above; any chat.

## 5. Each screen in the video against the prototype files

Matched by visible text with a search; line numbers are where the text was found. `showcase` = `prototype\showcase\js\screens.js` ("screens") or `scenes.js` ("scenes", the scripted order; scene lines are 30 signup, 44 invite, 63 profile, 86 setup, 107 duty, 122 trip, 144 errand, 169 fuel, 187 checks, 212 find, 229 safety, 250 close, 263 flag, 294 asks, 320 face, 339 payday, 370 goal, 393 reward, 420 league). `owner-ui` = `prototype\owner-ui\js\pages\*.js` and `data\stand-in.js`.

| Time | Side | Screen (video) | Showcase | owner-ui |
|---|---|---|---|---|
| 0:00 | D | "Join a household", "Enter the owner's code", "Join", "Scan QR" | screens 322-324 | no match |
| 0:00 | O | Home "Show the invite code" ... | screens 109 (scene invite) | partial: setup.js 25 ("Invite your driver"), no match for "Show the invite code" |
| 0:02 | O | "Invite your driver", code, "New code" | screens 177, 181 | setup.js 25, 31, 86; stand-in.js 124 |
| 0:06 | D | "Your profile", "Send to owner" | screens 331, 334 | no match |
| 0:06 | O | banner "Imran joined" | scenes 59 | no match |
| 0:14 | D | "Waiting for the owner" | screens 344 | no match |
| 0:15 | O | "Profile to decide", "Accept"/"Decline", "Phone camera, signed" | scenes (profile, 63) | no match for these strings (search found none) |
| 0:19 | D | "Allow": "Notifications", "Keep running", "Location" | screens 350-354 | no match (owner-ui has "Allow" at household.js 895, money.js 186, other meaning) |
| 0:22 | D | "Your consent", "Monitoring contract" | screens 361, 363 | no match |
| 0:24 | O | "Setup complete", "Face enrolment code" | screens 143, 117 | no match for "Setup complete"; "Face check" in setup.js 49, 92 |
| 0:28 | D | "Duty" / "On duty" / "End duty" | screens 375 | no match |
| 0:28 | O | Home "Today / On duty · at Home" | scenes 17-20 (day modes) | home.js (Today card; not read) |
| 0:34 | D | "Leaving Home / Start a trip?" | scenes 128 | no match |
| 0:36 | D/O | "Trip"; "Live position" | screens 197 | day.js 14, 41; stand-in.js 869 |
| 0:46 | O | "Send errand" | screens 215 | home.js 30, 148 |
| 0:48 | D | "New errand", "On my way", "I have arrived" | screens 388 | no match |
| 0:55 | D | "Fuel fill", "Pump display", "Confirm" | screens 400, 403 | owner-ui day.js 143; stand-in.js 165, 583 ("Fuel fill") |
| 1:02 | O/D | "Checklists", "Before trip" | screens 467-468, 531; scenes 193-198 | household.js 446, 483 |
| 1:08 | D/O | "Leave", "Leave to decide", "Casual" | screens 539-540; scenes 203-204 | stand-in.js 224 ("Leave request") |
| 1:24 | O/D | "Find my driver", "Under 50 m", "Session ended" | screens 235, 237; scenes 212, 223 | home.js 15, 128 |
| 1:46 | D/O | "Closure near School" | screens 547; scenes 235-237 | no match |
| 1:48 | D | "What happened?", "Accident", "Breakdown", "Other", "Your owner has been told", "Call owner" | screens 555, 557 | money.js 73 ("What happened"); home.js 21, ffi-stub.js 379 ("Emergency") |
| 2:06 | D | "End duty" | screens 375 | no match |
| 2:12 | O | "Duty not started" | scenes 269-270; screens 256 | no match |
| 2:14 | O | "Late start", "Flag", "Confirm deduction", "Deduction posted" | screens 247, 250, 255-256 | home.js 83 ("Confirm deduction"), 12-13, 89; stand-in.js 13-17 |
| 2:18 | O | "Evidence", "Phone clock matches" | screens 190, 258, 265; scenes 312 | home.js 13, 81; day.js 394, 440 |
| 2:24 | D | "Pay notice" | screens 423; scenes 286 | no match |
| 2:28 | D/O | "Advance", "Advance request", "Advance to decide", "Within your policy" | screens 582; scenes 303-304 | stand-in.js 239; money.js 114, 117, 179 |
| 2:33 | D/O | "Expense", "Expense to approve", "Receipt attached" | scenes 311; screens 593 ("Paid back") | money.js 102 ("Receipt attached"), 182 |
| 2:48 | D | "Face check", "Turn your head left", "Verified" | screens 562 | day.js 114-115 ("Verified"); stand-in.js 131 ("Face check") |
| 2:52 | O | "Driving", "DRIVING SCORE", "All 9 metrics" | screens 498 | no match for "Driving score" |
| 2:54 | D | "My driving" | screens 571 | no match |
| 3:46 | O | "Pay run", "Approve hours", "Record payment", "Raast", "Wallet", "fingerprint" | screens 161, 249, 291, 296, 298, 300 | money.js 29, 30, 40, 60, 93, 108, 189-190; home.js 60, 63; stand-in.js 556, 873; household.js 1110 |
| 3:56 | D | "Payment from your owner", "Received", "Not received" | screens 437-438; scenes 354 | money.js 321 ("Not received") |
| 4:02 | D/O | "Statement", "Statement sent", "Statement confirmed" | screens 442, 445; scenes 361, 366 | no match |
| 4:07 | O | "Rewards", "Propose a goal" | screens 507, 511 | household.js 639; money.js 19, 141, 153 |
| 4:08 | D | "A goal from your owner", "Goal accepted", "My progress" | scenes 379; screens 600, 609 | no match |
| 4:30 | D | "Goal reached", "Read the rules", "My rewards" | scenes 394-404; screens 622 | no match |
| 4:48 | O | "Reward due", "Thank-you" | scenes 403, 415; screens 520 | no match for "Thank-you" |
| 4:58 | D/O | "League", "Weekly league", "Next release", "Share my tier" | screens 630-645; scenes 433 | no match |

Other facts from the search: the owner screens of the video are drawn by `prototype\showcase` (it reuses the owner-ui look); every driver screen of the video exists only in `prototype\showcase\js\screens.js` (lines 322-650) and nowhere in `prototype\owner-ui`. The bundle search did not read whole files; "partial" and "no match" mean the exact visible string was not found.

## 6. What the video does not show or leaves unclear (questions only)

1. 0:00: What happens before 08:00 on Day 1: how each person gets and opens the app, and what "Both sign up" (passkey) looks like? (The video starts after it.)
2. 0:04: Does the code come to the driver only by being shown on the owner's phone and typed (the dot says "in person"), or can it also travel as a link, a message or a scan? (The driver's screen has "Scan QR" and the owner's screen has a block pattern; neither is used.)
3. 0:00 and 0:04: What did the speaker mean by "not on his SIM" `[?]`, and is there any message to the driver's phone number?
4. 0:05: What is checked when "Join" is tapped, and what does the driver see while it is checked or if it fails (wrong digit, expired code, no network)? The screen changes in under half a second.
5. 0:02-0:05: What happens when the 10:00 countdown ends, and what does "New code" do (is the old code cancelled)?
6. 0:06: Where does the owner get the driver's name "Imran" from, since no name was typed before "Imran joined"?
7. 0:06: Is the pairing with one driver only? Is there any screen for a second driver, a second owner or a second phone?
8. 0:13-0:16: What does the driver see if the owner presses "Decline" on the profile, and what does the owner see if the driver sends a bad photo?
9. 0:15-0:24: What does the owner do on steps "Named places", "Shifts", "Vehicle", "Pay settings" and "Face enrolment code"? The owner's screen shows only the counter changing while the clock jumps from 08:15 to 08:30.
10. 0:22: What is in the "Monitoring contract / Read and accept" row (the video never opens it), and where does "Contract accepted / Waiting for the driver" turn done (after "Accept" on the consent screen)?
11. 0:19-0:24: What does the driver see if "Not now" is chosen on Notifications, Location or Keep running? The speaker said "battery access" and "consent" were all accepted [H 4] `[?]`.
12. 0:26-0:28: Which tap starts duty (cut between 0:26 and 0:28)?
13. 1:13-1:23: Why do the checklist-finish and leave screens play a second time?
14. 1:44-2:00: What does the owner do with the "Open" button on "Closure near School", and who or what creates the traffic alert (the speaker says the driver sends alerts from the app [H 29]; the screen shows it arriving on both phones)?
15. 1:50-2:00: Why does the video stay 12 s on "What happened?" before "Breakdown" is tapped, and what do "Accident" and "Other" lead to?
16. 2:22: When does the owner confirm with a fingerprint: the video flashes the sheet on the deduction (2:22) and on "Record payment" (3:55) only; is it also asked on other approvals ("Approve" for leave, advance, expense, reward)?
17. 2:24-2:26: What do "● Delivered" and "● Seen" mean on the driver's pay notice, and what happens in the other language when "اردو" is selected (it is never tapped)?
18. 2:28-2:42: Who decides "Within your policy" and "Available Rs 22,000" for the advance?
19. 2:54-3:46: The driver's and owner's driving screens stay unchanged for 52 s; what did the speaker say about each of the nine figures and the score (the transcript of this stretch is poor)?
20. 3:58-4:05: What does the owner see if the driver presses "Not received" or "Not confirmed"?
21. 4:58-5:27: What is "Next release" on the league screens (the chip is on screen; the speaker calls it "the league I may have mentioned")?
22. 0:00-5:27: Which of the screens are meant to be real in the first Android apps and which are illustrations? The speaker says nothing about it; the page labels the driver phone "sketch".
23. 5:25-5:27: What was said at the end (the last transcript line is cut: "and with that, question [?]")?
24. 0:00-5:27: Where does the data live and how does it reach the other phone? The video shows only a dot on a dotted line; no server, internet or network state is mentioned or shown (the status bars show "4G" and a full battery on both phones).

## 7. The transcript

**How it was made.** `ffmpeg` (installed, `whisper` filter, CPU only), model `ggml-small.bin` (multilingual, 487,601,967 bytes), language `ur`, queue 15 s, output SRT; run twice (once with language auto, which was abandoned after 8 segments). Nothing left this PC. The model's Urdu is poor for this speech: colloquial Urdu mixed with English terms. The "Raw" column is exactly what the program wrote. The "Reading" column is this session's reading of the raw text, made only where the raw text allows; `[?]` = unsure, `[...]` = unreadable. Time codes are the program's chunk boundaries.

**Readings, by segment** (raw lines are in the table below the readings):

| Seg | Time | Reading |
|---|---|---|
| 0 | 0:00-0:04 | "... our owner's app will get the code, [not on his SIM?]" `[?]` |
| 1 | 0:04-0:09 | "That code he verifies, the driver from his own side; both got connected with each other." |
| 2 | 0:09-0:14 | "Now CNIC, licence, selfie and the photo: all those are prerequisites." |
| 3 | 0:14-0:15 | "He uploaded them." |
| 4 | 0:15-0:29 | "[...] and the contract setup is done. The rest: location, battery access, whatever things, and consent, all got accepted [by] the driver; duty start was done." `[?]` |
| 5 | 0:30-0:33 | "[...] duty start has happened, at what time it happened." |
| 6 | 0:33-0:35 | "and it keeps moving on" |
| 7 | 0:35-0:37 | "now call, message, all those options are inside the app" |
| 8 | 0:37-0:40 | "through the map, live geo position" |
| 9 | 0:40-0:43 | "his live location will be known" |
| 10 | 0:43-0:45 | "from home to school, reached [?]" |
| 11 | 0:45-0:53 | "if an extra errand is sent, to the pharmacy, a request goes, he accepted it ..." `[?]` |
| 12 | 0:53-0:58 | "the tracking: at the pharmacy, when it happened, when not, all done. Now the odometer ..." |
| 13 | 0:58-1:00 | "... details are included, the receipt, he will take its photo" |
| 14 | 1:00-1:03 | "... a transaction will come out and go on to the owner [?]" |
| 15 | 1:03-1:07 | "Now there is a checklist for before the trip and after the trip." |
| 16-17 | 1:07-1:12 | "when all that is complete, then ahead inside it ... and this inside it" |
| 18-19 | 1:12-1:19 | "there is also a leave request in the system; if he has to request leave for some days, he sends it on to the owner" |
| 20-21 | 1:19-1:24 | "approval [from] the owner; leave gets approved, [...]" `[?]` |
| 22 | 1:24-1:26 | "now there is a find-my-driver option" |
| 23 | 1:26-1:30 | "this app will function" |
| 24 | 1:30-1:36 | "it will give a compass direction, and how far away it is" `[?]` |
| 25 | 1:36-1:42 | "there is call and WhatsApp with it, [to ask] whether the driver is there or not" |
| 26 | 1:42-1:45 | "such, such, and" |
| 27 | 1:45-1:50 | "after that, as you saw, the traffic alert issue, [a] closure [?]" `[?]` |
| 28 | 1:50-1:53 | "near the school too, a late-traffic alert" |
| 29 | 1:53-1:57 | "and the driver sends these from his app" |
| 30 | 1:57-1:59 | "the driver gets a prompt: an accident happened, a breakdown happened" |
| 31 | 1:59-2:00 | "something, what happened" |
| 32 | 2:00-2:05 | "the driver will explain it, send it on; they [the owner] can call him" |
| 33 | 2:05-2:12 | "and this is that, we know that the driver [does not arrive] late [...]" `[?]` |
| 34 | 2:12-2:15 | "time passes, then a deduction prompt comes to him [the owner]" |
| 35 | 2:15-2:25 | "[...] then he will send the deduction confirmation; it will come in the driver's own app that you were this late so a deduction of this much is made" `[?]` |
| 36 | 2:30-2:45 | "inside it there is a system: approval [was] asked, he approved, and the receipt. Now this is an expense one: any extra expenses, a parking ticket or whatever, [for which] you [enter] an arbitrary number; he asked for its approval; he approved" `[?]` |
| 37 | 2:45-3:00 | "[...] it comes back to the driver. The face check, all those things he asked for. Now the driving score will be calculated, an aggregation of multiple metrics" `[?]` |
| 38-44 | 3:00-3:18 | "[...] 82 is the score; so [that is the] max [?]; the whole report will come to the driver; how many kilometres, what was seen, over the limit how many percent ..." `[?]` |
| 45 | 3:18-3:30 | "speed variation, harsh braking, harsh acceleration, cornering ... all of that is with him; and a score will come to the owner" `[?]` |
| 46-47 | 3:30-3:40 | "all those [figures] will not come to him; an aggregated score will come, that this is how it went; but if he wants the detail he can open all 9 metrics and look, but he doesn't have to" |
| 48 | 3:40-3:45 | "now 82 is a good score on this" |
| 49 | 3:45-4:00 | "so [...] monthly payment mechanism, the deduction is cut, the payment went to the driver [...]" `[?]` |
| 50 | 4:00-4:08 | "the statement goes; confirmed; with the approval of both [...]" `[?]` |
| 51 | 4:08-4:15 | "[...] will keep going on" `[?]` |
| 52 | 4:15-4:23 | "the weekly score will come to the driver, how good the score has been, and his baseline, how much improvement there is in it, that is also mentioned inside" |
| 53 | 4:30-4:36 | "and this goal that is coming here, an incentive should come [?]" |
| 54 | 4:36-4:42 | "clean on-time days: we set a threshold; if you work this well for this many days" |
| 55 | 4:42-4:45 | "[and come on] time, then you [get] this, an advance bonus" `[?]` |
| 56 | 4:45-4:52 | "in it you will get 3000, an arbitrary number, and he approved it; he will get whatever he gives" `[?]` |
| 57 | 4:52-4:56 | "he has extra to give too, whatever comes on his app, all of it" `[?]` |
| 58 | 5:00-5:07 | "but [...] if the drivers inside compete anonymously with each other, whose score comes out best" `[?]` |
| 59 | 5:07-5:11 | "top 5, top 10 or however many, whose score comes, their [...]" `[?]` |
| 60 | 5:11-5:15 | "will [get] a bonus. This is the league I may have mentioned." (English as heard: "this is the league i may have mentioned it") |
| 61 | 5:15-5:25 | "its ranking: [the driver] can share it, that this is how well I am doing compared with other drivers" `[?]` |
| 62 | 5:25-5:27 | "and with that, [a question?]" `[?]` |

**Raw transcript** (Urdu run; segment number, start-end, text exactly as written):

| Seg | Time | Raw (Urdu run) |
|---|---|---|
| 0 | 0:00.0-0:04.2 | لہذا ہمارا اوانر کی اپ پہ گوڑ جائے گا اس کی سم پی نہیں |
| 1 | 0:04.2-0:09.2 | کوڑ وہ ویرفائی کرے گا ڈرائور اپنے پاس سے دونوں کنکٹ ہو گیا پس میں |
| 2 | 0:09.2-0:13.8 | اب CNIC لائسن سلفی اور جو فورٹو ہے وہ سارے پری رکزیٹس ہیں |
| 3 | 0:13.8-0:14.9 | وہ اس نے اپلوڈ کر لیا |
| 4 | 0:14.9-0:28.9 | ایک بیٹری کے بات ساگی اور کانٹریکٹ سیٹپ ہو گیا۔ باکی لکیشن، بیٹرے کے ایکسس، جو بھی ساری چیزیں اور کنسنٹ وہ ساری اکھے کرا لیئے درائیور کے ترو دیوٹی سٹارٹ ہوئی۔ |
| 5 | 0:29.9-0:33.0 | انہوں کے پاس آگیا دوٹی start ہوگی ہے کس طیم ہوئی ہے |
| 6 | 0:33.0-0:34.8 | and it keeps moving on |
| 7 | 0:34.8-0:37.2 | now call message وہ ساری option ڈیپ کے اندر ہیں |
| 8 | 0:37.2-0:39.5 | map کے through live geo position |
| 9 | 0:39.5-0:43.1 | بتہ چل جائے گی اس کی live location کی طرح |
| 10 | 0:43.1-0:44.8 | home سے school تک پانچہ |
| 11 | 0:44.9-0:52.7 | اگر اکسٹر ایرنٹ پہ بھیجنے پر فارمیسی اس کا وہ ایک سرکس چلی جائے گی اس نے ایکسپٹ کر لی ساری وہ |
| 12 | 0:52.7-0:57.9 | ٹریککنگ فارمیسی پہ ہے کب ہوا کب نہیں ہوا سارا اکے ہو گیا اب جو اوڈو میٹر کی سایی |
| 13 | 0:57.9-0:59.9 | ٹیٹلز ہے انکلوڈین میں رسیب اس کی فورٹو لے گا |
| 14 | 0:59.9-1:02.6 | اسی تانسکٹ نکلیگی اور اورر کے باست چڑا جائے گا |
| 15 | 1:02.6-1:06.8 | اب بفور در ٹرپ اور after در ٹرپ کی چیکلیسٹ ہے |
| 16 | 1:06.8-1:10.1 | وہ ساری جب کمپلیٹ ہو جائے گی تو وہ آگے اس کے اندر |
| 17 | 1:10.1-1:11.6 | اور یہ اس کے اندر |
| 18 | 1:11.6-1:14.9 | لیو ریکوشٹ کا بھی ہے سسٹم کے اس نے اگر لیو |
| 19 | 1:14.9-1:18.7 | لیب رکوست کرنی ہے کچھ دنوں کیلئے تو وہ آگے اونر کو بھیجدے |
| 20 | 1:18.7-1:20.1 | اپروول لیلی اونر نے |
| 21 | 1:20.1-1:23.8 | لیب اپروگ ہوگی باقی کتن اپ میں آئرٹن نہیں ہوگے |
| 22 | 1:23.8-1:26.4 | اب find my driver کا option ہے |
| 23 | 1:26.4-1:29.8 | this app will function |
| 24 | 1:29.9-1:35.7 | ایسا کمپس دیریکشن دیگا اور ایسا کتنے کی کتنے دور ہے وہ |
| 25 | 1:35.7-1:41.5 | کال اور وٹسپ کے ساتھی اپشان ہے کہ وہ باکی درائیور وہاں پہ موجود ہے کہ نہیں ہے ایسا |
| 26 | 1:41.5-1:44.7 | ایسا ایسا اور |
| 27 | 1:44.9-1:49.5 | اس کے بعد اگر جیسے آپ نے گلہا ٹیفک الیٹس کا اشوائے ہے کلوزر نہیں ہے |
| 28 | 1:49.5-1:53.3 | اسکول میکن بھی لیٹ ٹیفک الیٹ ہے |
| 29 | 1:53.3-1:56.5 | اور یہ دریور نے اپنی آب سے بھیجے |
| 30 | 1:56.5-1:59.2 | دریور کو پرامپ دائیے اکسیڈنٹ ہوئے بریگڈون ہوئے |
| 31 | 1:59.2-1:59.9 | کچھ کیا ہوئے |
| 32 | 1:59.9-2:05.2 | دریورت اس کو اکسپین کر دے گا آگے بھیج دے گا وہ اسے کال کہ سکتے ہیں |
| 33 | 2:05.2-2:11.5 | اور یہ ہے کہ یہ جانتے ہیں کہ دریورت لیٹ آتے نہیں پوانچتا |
| 34 | 2:11.5-2:14.5 | ٹیم گزر جاتے ہیں تو اس میں دیدکشن کا پرامٹ آ جائے گا اس کو |
| 35 | 2:14.9-2:25.3 | ایسا اس کا ایک امروشش امانڈ ارپیٹ ریوی ایسا نہیں ہے۔ تو وہ اپنے دردکشن کے اس میں کنفرمیشن بھیج دے گا، ٹرائور کی اپنے ایپ میں آجے گا کہ آپ اتنا لیٹ تھے تو آپ کی ایپنے دردکشن بنتی ہے۔ |
| 36 | 2:29.9-2:44.9 | اس کی اندر سستم ہے اپروول مانگا اس نے اپروف کر دی اور ریسیب اب یہ ایک سپنس کا ہے کہ اگر کوئی ایک جو اکسٹر اکسپنسز ہیں کوئی پارکنگ ٹکٹ ہے یا کچھ پی ہے پارہ سور پر جسیں آپ ایک آرویٹری نمبرر سائنگ باوے اس کا اپروول اسر اس نے مانگ لیا ان نے اپروف کر دی |
| 37 | 2:44.9-2:59.9 | جو اپنی محقق کر دیا، واپسی ٹرائور کے باس آجا۔ فیس چیک وہ ساری چیزیں اس نے مانگلی اب ٹرائور لینگ کا نا ٹرائور لینگ سکور ایک کالکلیٹ ہوگا ایک ایک اٹھ سن آگریگیشن اف ملٹپل مٹرکس |
| 38 | 2:59.9-3:03.5 | جو کہ اس کے اس سوپی سارے کس طیم پیحیں کیا نہیں ہوا |
| 39 | 3:03.5-3:08.5 | انسان میں اپنے حالت کو ساکھا ہوں گے |
| 40 | 3:08.5-3:10.1 | کیا کیا سین ہے کیا گریشن آگی |
| 41 | 3:10.1-3:11.7 | 82 کا سکور ہے سوہ میکس ہے |
| 42 | 3:11.7-3:13.9 | ساری رپورٹ ڈرائیور کے باس آجائے گی |
| 43 | 3:13.9-3:14.9 | اس نے کتنا کیرومیٹریسر |
| 44 | 3:14.9-3:18.2 | کیا کیا سین کیا ہے اوور دلیمٹ کیتنے پرسنٹ کیا ہے سب کس اووریتنگ |
| 45 | 3:18.2-3:29.8 | سپیڈ ویریشن کیا ہے ہارش بییکنگ ہارش اکسلیریشن کندے گورنر مارنا لائے کٹ مارنا اس سارے کی اس کے پاس اجگنگ کیا آپ کے یہاں مال ہے اور وہ اونر کے پاس ایک سکور آجائے گا |
| 46 | 3:29.9-3:39.4 | اس کے پاس یہ سارے عمل نہیں آئے گے جو اس کے پاس ایک سکور اگرگیٹ ہوکے آئے گا کہ یہ اس کسین ہے بگر اس نے ان detail دیکھناو تو all 9 مٹرکسوں کھول کے دیکھ سکتا ہے |
| 47 | 3:39.4-3:40.4 | but he doesn't have to |
| 48 | 3:40.4-3:44.9 | اب اس پہ 82 ایک اچھا سکور ہے |
| 49 | 3:44.9-3:59.9 | تو ہمیں ایک ایک مجھے بہت کلی کرتے ہیں۔ بارالی پیمنٹ کا مکرزائم میں ٹیڈکشن کٹ ہوکے اس کے اندر پیمنٹ اس کو چلے گئی ٹائیور کو اور بہت کن پھر۔ |
| 50 | 3:59.9-4:08.2 | سیٹمنٹ سلیگی تنفرم ہو گیا اور دونوں کی اپرووال کے ساتھنہ ایک لیکن کونفیڈنس ستارٹ ہوتا رہ گا |
| 51 | 4:08.2-4:14.9 | اب اگن ہر کسی بہت سیدہ ہوتا رہے گا |
| 52 | 4:14.9-4:22.5 | ہفتے کا سکور آیا کرے گا ڈرائیور کے پاس کے اس کا کتنا چھا سکور گیا ہے اور اس کی بیس لائن ہے اس میں کتنی اپروویمت ہے یہ بھی منشند اس کے اندر |
| 53 | 4:29.9-4:36.3 | اور یہ جو گول آرہنا یہاں یہاں ناہی انسانٹیو آنا چاہیے |
| 54 | 4:36.3-4:41.5 | کین اونٹائم دیز ہم نے ترشوٹ رکھا و ہے اتنے میں اگر آپ اتنی اچھے سے کام کرو گے اتنے دن تک |
| 55 | 4:41.5-4:44.9 | طیم پی آگے تو آپ کو یہ ایک ادوان بونس |
| 56 | 4:44.9-4:52.2 | اس میں لیے گا 3000 کلٹ سے آبیٹریری نمبر اور وہ اس نے اپروف کر دیا اس کو مل جائے گا جتنا بھی وہ دیتا ہے |
| 57 | 4:52.2-4:55.8 | اکسٹر بھی اس نے دینہ ہوا ہے جو بھی اس کی آب پہ آتے جائیں گے سارے |
| 58 | 4:59.9-5:07.2 | لیکن میں نے ایٹ کی تک اندر کے اگر جو ڈیویرز ہیں انوانومیس لی اپس میں کمپیٹ کریں کہ سب سے اچھا سکور کس کا آتا ہے جن کا |
| 59 | 5:07.2-5:11.2 | top 5 top 10 یا جتنا بھی ایٹھنے اس میں سکور آتا تو ان کا ایک |
| 60 | 5:11.2-5:14.9 | ایک بونس میں لگا رہ گا. this is the league i may have mentioned it |
| 61 | 5:14.9-5:25.1 | اس کے رینکنگ آر یہ باقی ٹرائور کی کمپریڈن میں انہوں کو شیر کر سکتا ہے کہ میرا یہ باقی ٹرائور کی کمپریڈن میں تنا چھائی جا رہے سوستہ |
| 62 | 5:25.1-5:27.1 | اور اس کے ساتھ سوال |

**Language-auto run, first two segments** (Hindi script; kept for comparison, from `transcript-auto-partial.srt`):

| Seg | Time | Raw (auto run) |
|---|---|---|
| 0 | 0:00-0:04 | अपने बाँ मारा वोनर की आप पे कोड जाएगा वसकी सेम पे नी |
| 1 | 0:04-0:09 | कोड वो वेरफाइ करेगा द्रेवर अपने पासे दोनो कनेक्त होगे अपस में |

Both runs give "[...] owner's app [...] code [...] SIM" for segment 0 and "code [...] verify [...] driver [...] both connect [...] each other" for segment 1; the SIM remark in segment 0 is the least sure word group in the pairing speech.

**Work files** (outside the repo, left in place): `C:\my-driver-work\demo-video\` holds `ggml-small.bin`, `transcript-ur.srt` (the run used here), `transcript-auto-partial.srt`, the sampled frames `f\`, the dense frames `d\`, the contact sheets `sheets\` and the scene-change logs `sc_d.log`, `sc_o.log`.

DONE 2026-12-08 23:13 +05:00
