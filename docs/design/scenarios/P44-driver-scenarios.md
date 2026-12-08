# My Driver: the driver's scenarios, without the app (P44)

**These scenarios are hypothetical. They were written by a model (Claude, session P44) simulating a driver. They are not interviews, observations, surveys or field records of any real driver or household. Where a scenario says "imagined" in its basis, nothing in the repository states it; where it says "stated in a document", the cited line states it.** Money figures, times and habits below are illustrations, not measurements.

Purpose: to be the driver-side yardstick against which designs are later checked. Each scenario describes a situation in the driver's working life in which the app would come into play, and how it goes today with no app, with the problems both sides meet and a count of how difficult it is. Nothing here designs a screen or a feature, and no scenario describes the app's behaviour as a solution.

Session: P44, kind build, Sonnet, high effort. Written on 2026-12-08 (the date is copied from the clock; the file ends with a DONE line carrying the finish time).

## Who the driver is (from the documents; "imagined" marks my addition)

- Employed by one household (an "owner" or "employer"); drives the owner's car, which belongs to the owner (`docs/product/DEFINITION.md:81`, UR-21).
- Uses his **own Android phone**, no device in the car (`:41` A3, `:42` A4). The reference phone is a low-cost one (`:364` FACE-14, `:603` DRIVE-005). Imagined: an older, low-memory model, prepaid data, a cracked screen, often low battery.
- **English comes first, Urdu is available** (`:39` A1). Imagined: the driver reads Urdu more comfortably than English, may read slowly, and sometimes has a child or friend read for him; a minority are fluent in English.
- Paid **by the period** (the employer sets the period, `:542` G-01), by cash or by bank, Raast or wallet (`:455` PAY-032). Imagined: most drivers are paid monthly in cash today, may have no bank account, and are paid on a day the owner chooses.
- Depends on the owner for: the job, the salary, advances and loans, leave, fuel and expense money, permission to use the car for anything else, and the in-person invite and approval to join or to change phone (`:591`, `:592`).
- Cannot explain himself in the app: no free text or voice on flags, steps, errands or deductions (A8 `:46`; WF-29 `:408`); disputes happen outside the app. Imagined: in real life he can speak to the owner but has little standing in a disagreement.
- Works where the signal is uneven (the definition handles offline work: `:248` MOV-034, `:409` WF-30, `:462` D-45). Imagined: basement parking, school gates, highways and outskirts have poor signal.

## How to read a scenario

Fields appear in this order for every scenario: (1) id and title; (2) situation; (3) frequency; (4) how it goes today without the app, as numbered steps with who does each and what they use; (5) problems, numbered within the scenario, each tagged driver, owner or both, with what it costs, and a `(DRV-Pnn)` pointer to the deduplicated list at the end; (6) difficulty without the app, as counts: steps (counted from field 4), people to reach, things to remember or keep, waiting, error or dispute points; (7) a good outcome in the driver's own words, an outcome and not a feature; (8) the definition area it touches as `path:line` (or "not in the definition"); (9) the basis: stated in a document (cited) or imagined.

"Today without the app" is the situation in an ordinary Pakistani household as I imagine it: a verbal agreement, a notebook or memory, cash in an envelope, phone calls and WhatsApp messages, paper fuel receipts. None of that is claimed to be observed.


# Coverage: what each feature area gets, what is thin, what is left out

Definition areas are the 14 sections of `docs/product/DEFINITION.md` §3 (rows) and §4 (R1 features). Scenario ids are in the scenarios below.

| Definition area (R1) | Scenarios | Ordinary / first time / goes wrong |
|---|---|---|
| 1 Location and presence (duty, places, trips, offline, shifts) | S003, S008–S013, S018, S021, S022, S023–S027, S035, S036, S079 | ordinary S008, S023; first time S003; wrong: late S009, dispute S010, forgot S011, no network S035, dead phone S036 |
| 2 Integrity (keys, chains, witnesses, flags) | S010, S036, S061, S077 | thin on purpose: the driver meets no hash, key or witness in a day; only their effects (who can change a record, a gap, a lie about position) appear |
| 3 Fuel and mileage | S038–S042, S048, S039, S040 | ordinary S038; wrong: missing slip S039, forgotten odometer S040, mileage quarrel S041, car used by others S042 |
| 4 Face checks | S004, S019, S020, S021 | first time S004; ordinary S019; wrong S020; refusal and withdrawal S004, S021 |
| 5 Workflow, hours, leave, checklists, errands | S007, S008–S016, S023, S025, S043, S044, S062, S078 | ordinary S043; first-time rule change S007; wrong: skipped step S078, omitted record S062 |
| 6 Pay, advances, loans, deductions, final pay | S049–S060, S071, S072, S080 | ordinary S049; first-time loan S055; wrong: late S051, not received S053, disputed days S050, deduction S056, taken back S080 |
| 7 Rewards | S059, S063, S064 | ordinary S064; wrong: held reward S064 |
| 8 Privacy and consent | S002, S004, S021, S073 | first time S002; refusal S021; proof S073 |
| 9 EMS-gap-scan rows | covered through the areas above (pay chain, rates, late-synced data); no situational scenario of their own | architecture-owned rows have no driver-side event |
| 10 Driver profile, sign-in, contact | S001, S003, S005, S006, S018, S030 | first time S001, S003; wrong: licence lapse S005, lost phone S006 |
| 11 Driving performance | S065, S066 | ordinary and wrong |
| 12 Watchdog (driver emergency, last sync) | S036, S067, S068, S069 | emergency S067–S069; silent phone S036 |
| 13 Traffic alerts | S028 | ordinary |
| 14 Find my driver | S029 | ordinary; off-duty find session is thin (see below) |

**Situations the brief names, and where they sit:** a mistake S061; a disagreement S010, S041, S050, S056; a missing record S039, S062; no network S035; a dead or lost phone S006, S036; an owner who cannot be reached S016, S020, S070; an emergency or an accident S067–S069; being let go or replaced S071, S072.

## Scenarios marked "not in the definition" (wholly or in part)

Whole: S017 (a substitute driver), S034 (an unfair or unsafe demand, no safe channel: the definition rules out a driver note, A8 and WF-29), S046 (fines, tolls, parking), S074 (two households at once), S079 (prayer and meal breaks).
In part (the definition covers one half of the situation): S015 (Eid bonus as a custom), S022 (car at the driver's house: recorded as an open risk, D-40), S031 (conflicting orders from two owners), S032 (a night allowance), S033 (meals and lodging on a trip), S045 (checking a workshop bill), S047 (police stop, car papers), S070 (owner away), S072 (notice, severance, reference), S073 (a portable record is later), S075 (voice or audio for a driver who cannot read), S076 (an hour off for his own errand), S037 (cost of data and storage on the driver's own phone).

## Areas thin or left out, and why

- **Integrity internals** (INT-01 to INT-17, INT-26): attested keys, hash chains, witnessed heads, relay time anchors, attestation levels. A driver does not meet them; their effect on him appears in S010 (a record nobody can change), S061 (corrections stay visible), S077 (positions that cannot be faked). No scenario of their own.
- **EMS-gap-scan rows and architecture-owned items** (G-21, G-36, G-45, G-48, G-49): no driver situation.
- **The 90-day move of records to the household archive** (MOV-036, FUEL-017, PAY-021): the driver feels it only as "old records can still be shown" (S073); no scenario of its own, because nothing in a day depends on it.
- **Off-duty find session** (FIND-003): a notification on the driver's phone when the owner searches for him off duty. S022 and S079 touch the nearest real situations (the car or the driver away from duty). No scenario of its own, because the nearest no-app situation (the owner looking for an off-duty driver) is rare and overlaps those two.
- **PRV-025 (a driver under 18)**, **PRV-019 (breach notice)**, **PRV-021 (Play monitoring package)**: not a driver working-day situation; not simulated.
- **Owner-only functions** (owner sign-up with a passkey, place editing, owner spot-checks, the watchdog's tiers): the driver does not do them; they appear only as the owner's side of a problem.
- **Later and out rows** (league, in-app calling and chat, driver profile network, on-device receipt reading, OBD, car beacon): not simulated as features. Their no-app situations are covered where they exist (S039 for a faded slip, S073 and S072 for a record of past work, S018 and S030 for contact).
- **Cash handling in detail:** S049 and S058 treat cash as the ordinary case; a driver paid wholly by bank or wallet is in S052 and S053.
- **A driver who is also a member of the family or a relative of the owner:** not simulated; the dependence on the owner would be of a different kind.
- Every scenario is **imagined** in its description of daily life; the "Basis" field (field 9) says which facts (the app's rules) are stated in a cited line. This file contains no observation of any real driver.

# Scenarios

### DRV-S001 — First day: joining a household
- **2. Situation:** A driver is hired by a household (an owner, sometimes a couple) after a relative's or neighbour's recommendation. It is the first week. The owner wants to know who is being let into the family's car and the family's day.
- **3. Frequency:** once per job — a driver may change household every few years; an experienced driver has done it several times.
- **4. How it goes today without the app:**
    1. Owner and driver meet at the house; the driver says where he worked before and names a referee (driver; memory, a phone number).
    2. The owner may phone the referee, who vouches by voice (owner; phone call).
    3. The driver hands over a photocopy of his NIC and licence, or the owner photographs them with the owner's own phone (driver and owner; paper, a phone gallery).
    4. They agree salary, hours, weekly off and duties out loud, often in one conversation (both; memory).
    5. The owner shows the driver the car, the keys, the family's regular places (school, office, relatives) (owner; walking round, pointing).
    6. The driver saves the owner's and family members' numbers in his phone (driver; own phone).
    7. A trial of a few days or weeks follows; nobody writes down when it ends (both; memory).
- **5. Problems:**
    1. [both] Terms were agreed once, aloud; either side can later "remember" them differently. Cost: argument at the first disagreement; trust. (DRV-P01)
    2. [owner] The owner holds the driver's NIC and licence copies in a gallery or drawer and cannot be sure the licence is real or current. Cost: risk, checked only when something goes wrong. (DRV-P35)
    3. [driver] The driver has no say over who keeps copies of his identity papers or what becomes of them. Cost: worry; no recourse. (DRV-P35)
    4. [driver] Nothing says when the trial ends or what it means for pay; he can be told to go at any time. Cost: insecurity; he cannot plan. (DRV-P37)
- **6. Difficulty without the app:** steps 7; people to reach 3; things to remember or keep 6; waiting 1; error or dispute points 4
- **7. Good outcome:** "On the first day I know exactly what I was hired for, what I am paid and when, and so does the owner. Nothing has to be remembered by either of us."
- **8. Definition area:** `docs/product/DEFINITION.md:583` (PROF-001), `:584` (PROF-002), `:591` (PROF-009), `:527` (PRV-024)
- **9. Basis:** imagined by the model for the household/driver relationship; the join steps the app adds are stated in the definition (PROF-001, PROF-002, PROF-009).

### DRV-S002 — Understanding what is watched and what the rules are
- **2. Situation:** In the first days the driver learns that the work involves a phone that records where he is while he is on duty, and that the owner can see records. He wants to know what that means for him.
- **3. Frequency:** once per job; again each time rules change (see DRV-S007).
- **4. How it goes today without the app:**
    1. Today there is no such phone arrangement; the owner's check is looking out of the window, asking where he is, and the odometer glanced at occasionally (owner; eyes, phone calls).
    2. The driver learns what the owner expects through the first weeks of remarks and complaints (driver; memory).
    3. If the owner is unhappy, the driver hears it in the car or at the gate, with no way to see what the owner based it on (both; words).
    4. A rule such as "do not use the car for your own errands" or "no phone while driving" is announced once and enforced when the owner notices (owner; words).
- **5. Problems:**
    1. [driver] He does not know what counts against him until the owner says so; rules appear after a break. Cost: a surprise reprimand; fear. (DRV-P01)
    2. [driver] He cannot tell what the owner knows about his movements, so he assumes the worst or assumes nothing. Cost: stress; distrust. (DRV-P32)
    3. [owner] The owner cannot say a rule was told to the driver on a given day. Cost: cannot hold the driver to it. (DRV-P01)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "I know in plain Urdu what the owner can and cannot see about me, before I start, and I have agreed to it knowingly. When something goes wrong, it is not a surprise."
- **8. Definition area:** `docs/product/DEFINITION.md:527` (PRV-024), `:507` (PRV-004), `:508` (PRV-005), `:509` (PRV-006), `:511` (PRV-008)
- **9. Basis:** imagined (the driver's uncertainty); the notice, consent and persistent-notification rules are stated in the definition.

### DRV-S003 — First-time setup on the driver's own low-cost phone
- **2. Situation:** The driver installs the app on his own Android phone (not issued by the owner), possibly an old, low-memory model, with a prepaid data balance. He must grant permissions and change phone settings so the app can run all day.
- **3. Frequency:** once per phone; again after a reset or new phone.
- **4. How it goes today without the app:**
    1. The driver's phone is for his own calls, WhatsApp, YouTube and the odd map; nothing in it relates to work except the owner's contact (driver; own phone).
    2. If the owner wants the driver to do anything with his phone (share a location on WhatsApp, for example) the owner asks him to do it by message (owner; WhatsApp).
    3. The driver does it from memory of how WhatsApp works, or asks a child or a friend to show him (driver; another person).
    4. Phone settings (battery saver, data limit) are the driver's own and are changed at random by what the phone suggests (driver; the phone's own prompts).
- **5. Problems:**
    1. [driver] He may not read the screen language comfortably and relies on another person to help; a sensitive step is done by someone else. Cost: time; privacy; mistakes. (DRV-P33)
    2. [driver] Work uses his own phone, data and battery with no allowance. Cost: money each month; a phone that dies on shift. (DRV-P28)
    3. [driver] The phone's own battery saver kills background things without telling him. Cost: broken sharing; blame for it. (DRV-P24)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 3; waiting 1; error or dispute points 2
- **7. Good outcome:** "I get it set up in a few minutes, in my own language, without asking my nephew, and it does not eat my battery or my data."
- **8. Definition area:** `docs/product/DEFINITION.md:253` (MOV-039), `:254` (MOV-040), `:364` (FACE-14), `:603` (DRIVE-005), `:41` (A3)
- **9. Basis:** imagined for the driver's phone habits; own-phone, low-cost reference phone, permissions order and Urdu availability are stated (A1, A3, MOV-039, FACE-14).

### DRV-S004 — First face-check enrolment, and the choice to refuse
- **2. Situation:** The owner has asked that the driver confirm who he is by his face at the start of duty. The driver must enrol once with the owner present, and he may be uncomfortable about a recording of his face.
- **3. Frequency:** once per phone (and again after a model change, per the definition).
- **4. How it goes today without the app:**
    1. There is no face recording; the owner recognises the driver by sight and sees him at the gate (owner; eyes).
    2. If the owner worries that someone else is driving, he asks the guard or neighbours or comes down at odd times (owner; people).
    3. If the driver wants to stop a practice he dislikes (such as photos taken on someone's phone), he can only say so (driver; words).
- **5. Problems:**
    1. [owner] The owner cannot be sure the person at the wheel is the person hired. Cost: safety worry; trust. (DRV-P55)
    2. [driver] The driver has no formal way to say "I do not agree to this" without risking the job. Cost: silence or conflict. (DRV-P12)
    3. [driver] Whatever is done with his face is not explained to him. Cost: fear and rumours. (DRV-P32)
- **6. Difficulty without the app:** steps 3; people to reach 1; things to remember or keep 1; waiting 0; error or dispute points 2
- **7. Good outcome:** "If I agree, it is quick and in front of the owner, and I know where my face goes and who sees it. If I do not agree, I can say so and still have my job."
- **8. Definition area:** `docs/product/DEFINITION.md:352` (FACE-02), `:353` (FACE-03), `:357` (FACE-07), `:517` (PRV-014)
- **9. Basis:** imagined for the driver's reaction; consent, in-person enrolment and no-penalty fallback are stated in FACE-02, FACE-03 and PRV-014.

### DRV-S005 — Licence expires or is renewed
- **2. Situation:** The driver's licence expiry date is a month away, or has just passed unnoticed. He has to renew at the licensing office, which takes time and may need a day off.
- **3. Frequency:** every few years per driver; an expiry date arrives with every licence.
- **4. How it goes today without the app:**
    1. The driver may notice the date himself, or not; no one else tracks it (driver; memory, the card).
    2. If he notices, he asks the owner for a day off to go to the office (driver; words).
    3. He queues, pays, and receives the renewed card, possibly after delay (driver; cash, paper).
    4. Whether the owner is shown the new card depends on the driver remembering to show it (both; memory).
    5. If the licence lapses unnoticed, the first notice is a police stop or an accident check (driver; a checkpoint).
- **5. Problems:**
    1. [both] Nobody reminds either side; an expired licence is discovered at the worst moment. Cost: fine, vehicle held, insurance trouble. (DRV-P35)
    2. [driver] Time off for renewal must be asked by word and is easily refused or forgotten. Cost: lost pay or a lapse. (DRV-P30)
    3. [owner] The owner does not know if the copy he holds is still valid. Cost: liability if an accident happens. (DRV-P35)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 3; waiting 3; error or dispute points 3
- **7. Good outcome:** "I am reminded early enough to renew, the owner knows I have, and nobody finds out at a checkpoint."
- **8. Definition area:** `docs/product/DEFINITION.md:585` (PROF-003), `:584` (PROF-002), `:145` (D-28)
- **9. Basis:** imagined for licence-office practice; the expiry reminders and versioned profile are stated in PROF-002 and PROF-003.

### DRV-S006 — New phone after the old one is lost, stolen or broken
- **2. Situation:** The driver's phone is stolen from a bus, or dropped, or goes dead for good. He buys or borrows another and must get back to work quickly. He needs the owner to confirm who he is.
- **3. Frequency:** about once every 1-3 years per driver (low-cost phones fail or are lost often).
- **4. How it goes today without the app:**
    1. He tells the owner by someone else's phone or in person that his phone is gone and gives a new number (driver; borrowed phone, the owner's landline).
    2. The owner saves the new number and updates the family (owner; own phone).
    3. The driver loses contacts and chat history of the family; he re-enters numbers from the owner or the family (driver; another person's phone).
    4. If he cannot be reached for a day, the owner finds another way to cover (owner; taxi, a relative).
- **5. Problems:**
    1. [both] During the gap nobody can reach him and he cannot call out. Cost: missed duties; the owner's trust. (DRV-P24)
    2. [driver] The cost of a replacement phone is entirely his, though the work depends on it. Cost: a month's savings. (DRV-P28)
    3. [owner] The owner cannot tell whether the new number is really the driver's. Cost: a stranger's call could pass as the driver's. (DRV-P55)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 3; waiting 2; error or dispute points 2
- **7. Good outcome:** "I get a phone, the owner confirms in person it is me, and I am back at work within the day with nothing lost."
- **8. Definition area:** `docs/product/DEFINITION.md:592` (PROF-010), `:285` (INT-16)
- **9. Basis:** imagined; the owner's in-person approval of a new phone is stated in PROF-010 and INT-16.

### DRV-S007 — The owner changes the hours, the pay rate or a rule
- **2. Situation:** The owner changes the school run time, or moves the weekly off day, or says the salary will change from next month, or adds a rule about the car.
- **3. Frequency:** a few times a year for hours or duties; pay changes less often, typically once a year.
- **4. How it goes today without the app:**
    1. The owner says it while the car is moving or at the gate, sometimes by a message (owner; words, WhatsApp).
    2. The driver adjusts, or says it is hard, or says nothing (driver; memory).
    3. At month end the new figure is applied, or the old one, depending on what each remembers (both; memory).
    4. If the driver disagrees, he speaks to the owner or to a relative who recommended him (driver; words).
- **5. Problems:**
    1. [driver] Changes arrive without notice and take effect immediately. Cost: lost plans, an unexpected pay figure. (DRV-P54)
    2. [both] There is no record of what applied before the change and from which date. Cost: argument over back days. (DRV-P01)
    3. [driver] He has little room to refuse or negotiate; the job depends on the owner. Cost: he accepts a worse term. (DRV-P12)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "When a rule or my pay changes, I am told in writing, I see from which date it applies, and my earlier days are paid under the old terms."
- **8. Definition area:** `docs/product/DEFINITION.md:384` (WF-05), `:454` (PAY-031), `:481` (RWD-07)
- **9. Basis:** imagined for the change itself; the date-effective rule sets and snapshotted rates are stated (WF-05, PAY-031).


## Part B. The working day: duty, attendance, hours, leave

### DRV-S008 — An ordinary morning: starting work and arriving on time
- **2. Situation:** The shift starts at, say, 07:30. The driver comes from home by his own bike, bus or on foot, reaches the house, takes the keys and begins the school run or office drop.
- **3. Frequency:** daily — every scheduled working day, usually six days a week.
- **4. How it goes today without the app:**
    1. The driver leaves home early enough, from habit (driver; memory).
    2. He arrives at the gate; the guard or the owner's family sees him arrive, or does not (guard or owner; eyes).
    3. If he is late, someone calls to ask where he is (owner; phone call).
    4. He takes the keys and the car; the family decides the first task by word (owner; words).
    5. At month end, whether he was "on time most days" is a feeling, not a count (both; memory).
- **5. Problems:**
    1. [both] Nobody records the arrival time; "on time" and "late" are impressions. Cost: argument at month end, or a silent grudge. (DRV-P04)
    2. [driver] An honest driver who is on time most days gets no credit for it. Cost: no reward for reliability. (DRV-P42)
    3. [owner] The owner cannot tell without calling whether the driver has left home. Cost: anxiety; a call in the morning. (DRV-P05)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 2
- **7. Good outcome:** "I arrive, start my day, and the record shows I was on time. Nobody has to call me to ask."
- **8. Definition area:** `docs/product/DEFINITION.md:215` (MOV-001), `:242` (MOV-028), `:255` (MOV-041), `:218` (MOV-004)
- **9. Basis:** imagined for the morning routine; duty start by tap, shift reminder and present/late classification are stated (MOV-001, MOV-028, MOV-041).

### DRV-S009 — Arriving late: transport failure, a jam, oversleeping
- **2. Situation:** The bus broke down, or the driver overslept after a late night, or his child was sick in the morning. He will be 40 minutes late.
- **3. Frequency:** a few times a month — more in monsoon and festival season, imagined.
- **4. How it goes today without the app:**
    1. The driver realises he will be late and decides whether to call (driver; own judgement).
    2. He phones the owner or a family member, who may not answer while in the shower or at prayer (driver; phone call).
    3. If unanswered, he tries again or sends a message (driver; WhatsApp).
    4. The owner finds another way to cover the first trip (owner; taxi, own driving).
    5. When he arrives, the owner reproaches him or says nothing and remembers it (owner; words).
    6. At month end, whether it counts as a deduction depends on the owner's mood (owner; memory).
- **5. Problems:**
    1. [driver] The late phone call is itself an exposure; the answer is the owner's mood. Cost: shame; risk to the job. (DRV-P12)
    2. [owner] The owner learns of the delay late and must improvise. Cost: a missed appointment; money for a taxi. (DRV-P05)
    3. [both] Whether this lateness is deducted, forgiven or noted is not recorded. Cost: it resurfaces later as "you were always late". (DRV-P04)
- **6. Difficulty without the app:** steps 6; people to reach 2; things to remember or keep 2; waiting 2; error or dispute points 3
- **7. Good outcome:** "When I will be late, the owner knows early without my having to catch him on the phone, and what happens about it is clear and fair, not a mood."
- **8. Definition area:** `docs/product/DEFINITION.md:242` (MOV-028), `:615` (WATCH-004)
- **9. Basis:** imagined; late classification and the notices around duty start are stated (MOV-028, WATCH-002).

### DRV-S010 — "I was there": a dispute about whether and when he arrived
- **2. Situation:** The owner says the driver was not at the gate at 07:30 or did not come at all one day; the driver says he was there, waited, and left for the next job. Or the owner says he kept her waiting at the school gate.
- **3. Frequency:** monthly or a few times a year — the kind of dispute that sours a relationship.
- **4. How it goes today without the app:**
    1. The owner states a time and a complaint (owner; words).
    2. The driver says he was there at a different time (driver; words).
    3. The guard or a neighbour may be asked, but may not remember or may side with the owner (people; memory).
    4. There is no recording of either side's claim; whoever is more forceful or has more standing wins (both; words).
    5. The driver apologises to keep the job, though he believes he was right (driver; words).
- **5. Problems:**
    1. [driver] He cannot show where he was and when. Cost: apologising for something he did not do; resentment. (DRV-P04)
    2. [owner] She cannot tell if she is being told the truth. Cost: suspicion of every late arrival. (DRV-P04)
    3. [both] The dispute is settled by standing, not by facts. Cost: trust. (DRV-P12)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 3; waiting 0; error or dispute points 4
- **7. Good outcome:** "When there is a disagreement about where I was, there is a record neither of us can change, and we look at it and settle it in a minute."
- **8. Definition area:** `docs/product/DEFINITION.md:234` (MOV-020), `:244` (MOV-030), `:383` (WF-04), `:298` (INT-29), `:46` (A8: disputes happen outside the app)
- **9. Basis:** imagined for the dispute; unchanging records, three-state place verdicts and corrections-as-new-events are stated (MOV-020, MOV-030, INT-29).

### DRV-S011 — Forgetting to start or to end the working day
- **2. Situation:** The driver reaches the house, is handed the keys and drives straight away without telling anyone he has "started"; or at night, tired, he goes home without telling the owner he is finished. The shift's start and end are blurred.
- **3. Frequency:** a few times a month.
- **4. How it goes today without the app:**
    1. He starts when the owner first needs him, whenever that is (both; no marker).
    2. He ends when the last trip is over, or when the owner says "go" (both; words).
    3. If asked later how long he worked, he guesses (driver; memory).
    4. A forgotten end means the owner thinks he is still on duty, or does not think about it at all (owner; assumption).
    5. At month end the number of hours is estimated, or ignored (both; memory).
- **5. Problems:**
    1. [both] There is no moment that marks "work began" or "work ended". Cost: hours cannot be counted. (DRV-P02)
    2. [driver] A long day that was not closed cannot later be shown. Cost: unpaid time. (DRV-P03)
    3. [owner] The owner cannot tell the driver's real day from his own assumption. Cost: pays blindly or disputes. (DRV-P02)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "My day starts and ends where I say it did, and if I forget, it is fixed afterwards fairly and everyone can see how."
- **8. Definition area:** `docs/product/DEFINITION.md:215` (MOV-001), `:217` (MOV-003), `:387` (WF-08), `:383` (WF-04)
- **9. Basis:** imagined; the "never auto-closed, flagged until corrected" rule is stated (MOV-003, WF-08).

### DRV-S012 — A long day: staying late, waiting, overtime
- **2. Situation:** The owner has a dinner or a wedding; the driver waits two hours, then drives home, finishing at 23:30 instead of 18:00. Or a school-pickup day runs into an unplanned errand.
- **3. Frequency:** weekly — most households have regular long days; weddings and festivals add to it.
- **4. How it goes today without the app:**
    1. The owner asks him to stay on, often at the last minute (owner; words).
    2. The driver cannot say no easily; he calls home to say he will be late (driver; phone call).
    3. He waits in the car or nearby, sometimes without a meal (driver; his own food).
    4. He drives the family back and goes home late; no one notes the hour (both; memory).
    5. At month end, "overtime" is either a tip, a day off later, a promise, or nothing (owner; memory, goodwill).
- **5. Problems:**
    1. [driver] The extra hours are neither recorded nor reliably paid. Cost: hours of unpaid work; fatigue; family time. (DRV-P03)
    2. [driver] There is no limit he can point to for how long a day can be. Cost: health and safety driving tired. (DRV-P31)
    3. [owner] She may not realise how many hours the driver is working. Cost: an unfair expectation, resentment. (DRV-P31)
    4. [both] "Day off in return" is promised and forgotten. Cost: argument. (DRV-P01)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 4; waiting 3; error or dispute points 4
- **7. Good outcome:** "When I work long, it is counted and I get what the agreement says, without asking, and nobody can say I did not."
- **8. Definition area:** `docs/product/DEFINITION.md:389` (WF-10), `:390` (WF-11), `:391` (WF-12), `:392` (WF-13)
- **9. Basis:** imagined; waiting counted as work, the Punjab domestic-worker preset (8 h, 48 h, rest day) and over-hours flags are stated (WF-10, WF-11, WF-13).

### DRV-S013 — The weekly rest day: called in anyway
- **2. Situation:** The driver's weekly day off is Sunday. On Saturday night the owner says an unexpected guest is arriving on Sunday morning and asks him to come.
- **3. Frequency:** every month or two per household; more in some households.
- **4. How it goes today without the app:**
    1. The owner asks, by phone, usually the evening before (owner; phone call).
    2. The driver agrees, because refusing could cost the job, or declines with an excuse (driver; words).
    3. He works the day; whether it is paid extra, replaced with another day off, or simply expected is not written anywhere (both; memory).
    4. The following week the "day in lieu" is forgotten (both; memory).
- **5. Problems:**
    1. [driver] He cannot refuse safely; the extra day is a favour, not a right. Cost: no rest; unpaid work. (DRV-P31)
    2. [both] There is no record that a rest day was worked. Cost: argument on pay day. (DRV-P03)
    3. [owner] She cannot tell how often she has done this. Cost: loses track of the burden placed on him. (DRV-P31)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "When I work my day off, it is on the record and I am paid or given another day as we agreed, and I am not afraid to say what I prefer."
- **8. Definition area:** `docs/product/DEFINITION.md:243` (MOV-029), `:388` (WF-09), `:392` (WF-13)
- **9. Basis:** imagined; "nothing is tracked on a rest day unless the driver starts duty" and no_rest_day flags are stated (MOV-029, WF-13).

### DRV-S014 — Asking for leave (a wedding, a funeral, a sick child)
- **2. Situation:** The driver's brother is getting married in his village, three days' travel there and back. He needs five days off, and the owner has not agreed in advance.
- **3. Frequency:** several times a year, one or two long, several short.
- **4. How it goes today without the app:**
    1. The driver brings it up when he finds a moment, often a week or two before (driver; words).
    2. The owner says "see" or "okay", or refuses (owner; words).
    3. The owner must arrange cover for the days (owner; relatives, taxi, another driver).
    4. Whether the leave is paid is not discussed beforehand (both; no record).
    5. On return, the owner may count the days against salary, count them as leave, or say nothing and decide at month end (owner; memory).
- **5. Problems:**
    1. [driver] There is no formal request, so no formal answer. A "maybe" leaves him unable to plan or book a ticket. Cost: tickets bought without certainty; missed family events. (DRV-P30)
    2. [both] The number of days used, and paid or unpaid, is remembered, not recorded. Cost: argument at month end. (DRV-P30)
    3. [owner] Cover must be found at short notice. Cost: inconvenience, cost. (DRV-P38)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 4; waiting 3; error or dispute points 3
- **7. Good outcome:** "I ask for my days, I get a clear yes or no with enough time to plan, and the days are counted as agreed."
- **8. Definition area:** `docs/product/DEFINITION.md:394` (WF-15), `:388` (WF-09), `:479` (RWD-05)
- **9. Basis:** imagined; leave requests with approval and their effect on classification and streaks are stated (WF-15, WF-09, RWD-05).

### DRV-S015 — A public holiday, Eid and Ramadan
- **2. Situation:** In the week of Eid the family visits relatives in another city and wants the driver for the long trips; or the family gives the driver the days off. In Ramadan the day's timings shift: late iftar errands, early finish.
- **3. Frequency:** yearly — twice for Eid, once for Ramadan (a month).
- **4. How it goes today without the app:**
    1. The family decides what they need, often late (owner; words).
    2. The driver is asked to work the holiday, or told to stay home, as it suits them (owner; words).
    3. The expected Eid bonus ("Eidi") and holiday pay depend on custom, family habit and the owner's means; the amount is learned on the day (both; custom).
    4. In Ramadan, hours are adjusted informally; extra late nights are not counted (both; memory).
- **5. Problems:**
    1. [driver] Whether a holiday is paid, a working day or a day off with or without pay is unclear until the end. Cost: income uncertainty. (DRV-P01)
    2. [both] The holiday bonus is a custom, not an agreement; each side holds an expectation. Cost: disappointment, resentment. (DRV-P42)
    3. [driver] Extra Ramadan hours are not counted. Cost: unpaid time. (DRV-P03)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "I know before the holiday whether I am working and how I will be paid, and an Eid bonus is something we both agreed in advance."
- **8. Definition area:** `docs/product/DEFINITION.md:388` (WF-09: holiday class), `:481` (RWD-07 reward rules stored in advance); an "Eid bonus" as a custom is not in the definition.
- **9. Basis:** imagined (the Eidi custom is mine; holiday classification and employer-set reward rules are stated).

### DRV-S016 — Falling ill, or a family emergency, in the middle of the shift
- **2. Situation:** Mid-morning the driver gets a call that his child is in hospital, or he himself feels dizzy with fever. He needs to leave the shift now.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. He tells the owner by phone or on the spot (driver; words).
    2. The owner must decide immediately whether to let him go and how to cover (owner; words).
    3. If the owner is in a meeting, the driver tries the family member or waits (driver; phone calls).
    4. He leaves, or stays if refused; the family arranges a substitute (both; calls).
    5. Whether the half-day is paid is not discussed; it is remembered or forgotten (both; memory).
- **5. Problems:**
    1. [driver] If the owner is unreachable he must choose between his child and his job. Cost: risk to the job or to the child. (DRV-P26)
    2. [both] The reason and the hours missed are not recorded. Cost: argument over the half-day. (DRV-P52)
    3. [owner] She has nobody on hand to cover. Cost: delay, missed appointment. (DRV-P38)
- **6. Difficulty without the app:** steps 5; people to reach 3; things to remember or keep 3; waiting 2; error or dispute points 3
- **7. Good outcome:** "In an emergency I can leave with the owner knowing at once why and how long, and the time is handled fairly, without my having to beg."
- **8. Definition area:** `docs/product/DEFINITION.md:394` (WF-15), `:586` (PROF-004 one-tap call); mid-shift emergency leave itself is not in the definition.
- **9. Basis:** imagined; leave and one-tap call are stated, mid-shift emergency leave is not covered.

### DRV-S017 — A substitute drives for a day
- **2. Situation:** The driver cannot come for two days. He sends his cousin, or the owner finds a driver from the neighbour's household.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The regular driver arranges or the owner arranges a substitute by phone (both; phone calls).
    2. The substitute is told the routine by word: where the school is, which gate, which family member sits where (driver or owner; words).
    3. The substitute drives, perhaps with the keys and fuel money handed over in cash (owner; cash).
    4. At month end, who is paid for those days and how much is agreed informally (both; words).
- **5. Problems:**
    1. [owner] A stranger drives the car with no record of who he is or what he did. Cost: risk to people and car. (DRV-P55)
    2. [both] The substitute does not know the routine, places and habits. Cost: mistakes, lateness. (DRV-P38)
    3. [driver] Whether he pays the substitute from his own salary is unsettled. Cost: money; a dispute. (DRV-P01)
- **6. Difficulty without the app:** steps 4; people to reach 3; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "When someone covers for me, they know the routine and where to go without my having to call them every hour."
- **8. Definition area:** not in the definition (a substitute driver is not a role; PROF-009 and PROF-010 cover only a new phone for a joined driver).
- **9. Basis:** imagined.

### DRV-S018 — "Where are you?": the owner checks in during the day
- **2. Situation:** The owner is waiting for the car, or the driver is on a trip, and she phones to ask where he is and how long he will take.
- **3. Frequency:** daily — several times on busy days.
- **4. How it goes today without the app:**
    1. The owner phones or sends a WhatsApp message (owner; phone, WhatsApp).
    2. The driver replies in words while driving, or after he stops (driver; phone, hands).
    3. If he does not answer, she calls again or tells the family (owner; phone calls).
    4. He tells where he is by landmark; she cannot verify (both; words).
    5. The trust that "he is where he says" is, as far as the owner can tell, a matter of belief (owner; no check).
- **5. Problems:**
    1. [driver] He answers the phone while driving to avoid blame for not answering. Cost: danger; a fine. (DRV-P06)
    2. [owner] She cannot see where the car is, so she cannot plan. Cost: waiting; irritation; repeated calls. (DRV-P05)
    3. [both] If he is stuck in traffic, "I am nearly there" is not credible. Cost: erodes trust. (DRV-P22)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 1; waiting 1; error or dispute points 3
- **7. Good outcome:** "She can see I am on my way without calling me, so I can drive without my phone ringing."
- **8. Definition area:** `docs/product/DEFINITION.md:249` (MOV-035), `:586` (PROF-004)
- **9. Basis:** imagined; the live view on duty and one-tap call are stated.

### DRV-S019 — The daily check that the right person is driving
- **2. Situation:** The owner is anxious that her children are driven by the man she hired, and not by his brother or friend who has quietly taken a day. The driver, for his part, wants to show he is who he says.
- **3. Frequency:** daily as a worry; as an actual substitution event, rare.
- **4. How it goes today without the app:**
    1. The owner sees the driver at the gate each morning, if she is awake (owner; eyes).
    2. If someone else turns up, the owner notices and asks (owner; words).
    3. A driver who sends a relative without telling the owner may be discovered by the guard or the children (people; chance).
- **5. Problems:**
    1. [owner] She cannot be sure who is driving on a day she does not see him. Cost: a safety worry. (DRV-P55)
    2. [driver] An honest driver is quietly suspected. Cost: a trust tax with no remedy. (DRV-P55)
- **6. Difficulty without the app:** steps 3; people to reach 1; things to remember or keep 1; waiting 0; error or dispute points 2
- **7. Good outcome:** "It is easy to show I am the one hired, and then nobody wonders."
- **8. Definition area:** `docs/product/DEFINITION.md:351` (FACE-01), `:370` (FACE-20), `:371` (FACE-21)
- **9. Basis:** imagined for substitution; selfie evidence and the selfie-gap list are stated.

### DRV-S020 — The face check does not accept him
- **2. Situation:** In bad light, after a haircut, with a cold, or in a mask, a face check cannot verify him at the start of duty. There is a queue of work waiting.
- **3. Frequency:** occasional — a few times a month, imagined.
- **4. How it goes today without the app:**
    1. There is no face check today; the closest thing is the owner's own look and judgement (owner; eyes).
    2. If the owner doubts him, she says so directly (owner; words).
    3. He proves himself by showing his licence or his card, or by a relative vouching (driver; papers, words).
- **5. Problems:**
    1. [driver] A check he cannot pass might hold up work or look like dishonesty. Cost: delay; being treated as a suspect. (DRV-P12)
    2. [both] Resolving it depends on the owner being available. Cost: a stalled morning. (DRV-P26)
- **6. Difficulty without the app:** steps 3; people to reach 2; things to remember or keep 1; waiting 1; error or dispute points 2
- **7. Good outcome:** "If the check cannot tell it is me, it does not stop me working or make me a liar; the owner just confirms it and we carry on."
- **8. Definition area:** `docs/product/DEFINITION.md:358` (FACE-08), `:359` (FACE-09), `:360` (FACE-10), `:293` (INT-24: no check blocks an action in the field)
- **9. Basis:** imagined; the attempts limit, flag to the owner and manual confirmation are stated.

### DRV-S021 — Feeling watched, and the wish to say "no"
- **2. Situation:** The driver understands that while he is on duty the phone records his position and the owner can see where he has been. He feels uneasy, wonders whether he is watched when off duty, or resents it.
- **3. Frequency:** continuous as a feeling; as a decision to speak up, rare.
- **4. How it goes today without the app:**
    1. There is no such recording; the owner's knowledge of his movements is what she sees or is told (owner; eyes, calls).
    2. If the driver feels watched or distrusted, he complains to a friend, or to the owner (driver; words).
    3. A driver unhappy with how the owner treats him can only quit (driver; resignation).
- **5. Problems:**
    1. [driver] He has no clear boundary between work and his own life; he does not know where watching ends. Cost: unease; looks for other work. (DRV-P32)
    2. [driver] The only way to object is to leave. Cost: lost job. (DRV-P12)
    3. [owner] She does not know whether the driver agrees, only that he has not objected. Cost: hidden resentment. (DRV-P32)
- **6. Difficulty without the app:** steps 3; people to reach 2; things to remember or keep 1; waiting 0; error or dispute points 2
- **7. Good outcome:** "I know the rules about when I am watched and when I am not, I agreed to them, and I can see on my phone when it is on."
- **8. Definition area:** `docs/product/DEFINITION.md:509` (PRV-006), `:216` (MOV-002), `:510` (PRV-007), `:511` (PRV-008), `:67` (UR-7), `:69` (UR-9)
- **9. Basis:** imagined; no off-duty collection, the persistent notification, no pause and consent withdrawal that takes effect at duty end are stated.

### DRV-S022 — The car stays at the driver's house overnight
- **2. Situation:** For an early run or because the owner's parking is full, the driver takes the car home and keeps it there overnight. Or on a rest day he has the car for a short personal need with the owner's permission.
- **3. Frequency:** weekly in some households, never in others.
- **4. How it goes today without the app:**
    1. The owner tells him by word that he may take the car (owner; words).
    2. The car sits outside his house; the odometer is not checked (driver; no record).
    3. Next morning he drives it back; any use overnight is unknown to the owner (both; trust).
    4. If a neighbour says "your driver took the car out last night", the owner asks and he explains (both; words).
- **5. Problems:**
    1. [owner] She cannot tell if the car was used outside the permission. Cost: suspicion of misuse; wear and fuel. (DRV-P46)
    2. [driver] An honest driver is open to accusation. Cost: reputation. (DRV-P46)
    3. [both] Whose responsibility is the car, if it is damaged or stolen at his house? Cost: dispute over the loss. (DRV-P18)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 3
- **7. Good outcome:** "When I take the car home with permission, it is clear what that means, and I am not suspected of using it."
- **8. Definition area:** `docs/product/DEFINITION.md:157` (D-40: off-duty car use not added; open risk), `:167` (D-50), `:216` (MOV-002)
- **9. Basis:** imagined; the definition records that off-duty car use is not covered (D-40, D-50).


## Part C. Trips, places, errands and the road

### DRV-S023 — The school run
- **2. Situation:** Every school day the driver takes the children to school in the morning and brings them home at 14:00. A parent wants to know the children arrived and when the car left.
- **3. Frequency:** daily — twice a day on school days.
- **4. How it goes today without the app:**
    1. The driver leaves the house with the children (driver; memory of the route).
    2. He drops them at the gate; the teacher or a guard sees them in (driver; eyes).
    3. If a parent wants to know, she calls the school or the driver (owner; phone call).
    4. At 14:00 he waits outside the school; late dismissals or crowded gates mean extra waiting (driver; time).
    5. He brings them home; the parent hears about the day from the children (owner; words).
- **5. Problems:**
    1. [owner] The parent cannot tell whether the children have arrived without calling someone. Cost: anxiety. (DRV-P05)
    2. [driver] The waiting at school is unrecorded time. Cost: unpaid hours. (DRV-P03)
    3. [both] If a pickup was missed or late, who was told what and when is argued. Cost: blame on the driver. (DRV-P50)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 2; waiting 2; error or dispute points 3
- **7. Good outcome:** "A parent can see the children got to school safely and the car left on time, and I am not called every five minutes."
- **8. Definition area:** `docs/product/DEFINITION.md:224` (MOV-010), `:230` (MOV-016), `:397` (WF-18 school run template), `:249` (MOV-035)
- **9. Basis:** imagined; trips, the school-run starter template and prompts at departure are stated.

### DRV-S024 — Drop at the office and a long wait
- **2. Situation:** He drops the owner at an office or a hospital and waits outside for hours with no instruction.
- **3. Frequency:** several times a week for some households.
- **4. How it goes today without the app:**
    1. The owner says "wait" or "I will call" (owner; words).
    2. The driver parks nearby, or circles if parking is not allowed (driver; judgment).
    3. He waits, perhaps eating or praying; he cannot leave in case she calls (driver; time).
    4. She calls when ready, sometimes hours later (owner; phone call).
    5. How long he waited is not recorded by anyone (both; memory).
- **5. Problems:**
    1. [driver] Hours of waiting are unpaid and unrecorded, and he cannot make use of them. Cost: lost time. (DRV-P03)
    2. [owner] She does not know how long he waited; he may be resentful. Cost: unvoiced grievance. (DRV-P03)
    3. [driver] Parking fees and fines while waiting have no agreed payer. Cost: money from his pocket. (DRV-P39)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 4; error or dispute points 2
- **7. Good outcome:** "My waiting counts as work, it is on the record, and nobody asks later why I took so long."
- **8. Definition area:** `docs/product/DEFINITION.md:223` (MOV-009), `:225` (MOV-011), `:389` (WF-10)
- **9. Basis:** imagined; stops, the waiting state and waiting counted as working time are stated.

### DRV-S025 — An errand: bank, pharmacy, groceries, a courier
- **2. Situation:** The owner asks the driver to collect medicine from a pharmacy, deposit a cheque, pay a bill or pick up a parcel. The driver spends the owner's money or his own.
- **3. Frequency:** weekly, often several times a week.
- **4. How it goes today without the app:**
    1. The owner tells him what to do and may give cash, or says "pay and I will give it back" (owner; words, cash).
    2. The driver goes, queues, pays, and takes any receipt (driver; time, cash, paper).
    3. He brings back the item and change, or tells the amount by word (driver; memory).
    4. The owner may check the receipt, or not; the change is counted from memory (both; memory).
    5. Reimbursement of his own money is done later or forgotten (owner; memory).
- **5. Problems:**
    1. [driver] If he paid himself, repayment is slow or forgotten. Cost: money he cannot afford to lend. (DRV-P13)
    2. [both] There is no record that the errand was done or what it cost. Cost: argument over the change. (DRV-P47)
    3. [driver] A missing or lost receipt can look like theft. Cost: suspicion. (DRV-P14)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 4; waiting 3; error or dispute points 4
- **7. Good outcome:** "When I do an errand, it is on the record that I did it and what I spent, and I am paid back without asking."
- **8. Definition area:** `docs/product/DEFINITION.md:407` (WF-28), `:437` (PAY-014), `:418` (WF-39)
- **9. Basis:** imagined; the errand states and expense float with approved expenses and reimbursement are stated.

### DRV-S026 — A new stop or an unnamed place; the plan changes mid-trip
- **2. Situation:** On the way to the office the owner says "go via my sister's; and then to a shop I have not been to before". The destination is not one the household has named or planned.
- **3. Frequency:** several times a week — plans change often.
- **4. How it goes today without the app:**
    1. The owner states the change by voice from the back seat (owner; words).
    2. The driver adjusts, asks for the address, or asks someone on the road (driver; words, own phone).
    3. If the shop is difficult to find, he calls for directions or searches on his own phone (driver; own phone, own data).
    4. The extra distance and time are unrecorded (both; memory).
- **5. Problems:**
    1. [driver] A voice change can be misheard; a mistake is his fault. Cost: wrong turn; blame. (DRV-P20)
    2. [both] The route and extra distance are not recorded; later it looks like an unexplained detour. Cost: suspicion about fuel or lateness. (DRV-P17)
    3. [driver] He uses his own phone and data to find the place. Cost: data balance. (DRV-P28)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "When the plan changes, I am not blamed for the detour, and I can find the place without paying for it myself."
- **8. Definition area:** `docs/product/DEFINITION.md:231` (MOV-017), `:239` (MOV-025), `:246` (MOV-032), `:263` (MOV-049)
- **9. Basis:** imagined; places, a warning-not-blocking arrival check, away-time reconciliation against trips and navigation hand-off are stated.

### DRV-S027 — An address he does not know
- **2. Situation:** The owner gives a name or a house number in a new part of the city, or a village address for a funeral. The driver does not know the roads.
- **3. Frequency:** weekly — new destinations arise often.
- **4. How it goes today without the app:**
    1. The owner gives an address, a landmark or a phone number to call (owner; words, a text).
    2. The driver asks passers-by, or calls the person at the destination, or opens a maps app on his own phone (driver; own phone, data).
    3. He follows it while driving, sometimes with the phone in his hand (driver; screen).
    4. A wrong turn means time lost and the owner's irritation (both; time).
- **5. Problems:**
    1. [driver] He uses his own data and phone while driving. Cost: danger; a fine; data. (DRV-P06)
    2. [both] Time is lost; the owner blames the driver. Cost: lateness. (DRV-P21)
    3. [driver] A village or lane that is not on a map is described by word only. Cost: more wrong turns. (DRV-P21)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 2; waiting 2; error or dispute points 2
- **7. Good outcome:** "I get to the new place without stopping three times to ask, and without driving with the phone in my hand."
- **8. Definition area:** `docs/product/DEFINITION.md:262` (MOV-048), `:263` (MOV-049)
- **9. Basis:** imagined; the offline place index in English and Urdu and hand-off to the phone's own maps app are stated.

### DRV-S028 — A road closure, a procession, a bad jam
- **2. Situation:** A protest blocks the main road; a bridge is closed after an accident; heavy rain floods an underpass. The owner has an appointment in 40 minutes.
- **3. Frequency:** weekly in a big city — less often elsewhere.
- **4. How it goes today without the app:**
    1. The driver sees the jam at the last moment, or hears from another driver or the radio (driver; chance).
    2. He chooses a different way by guess (driver; memory).
    3. The owner sits behind and phones to ask why it is late (owner; phone call).
    4. He explains; she may or may not believe him (both; words).
    5. The news of the closure reaches the owner only if she looks for it (owner; news app, TV).
- **5. Problems:**
    1. [owner] She finds out about the delay after the fact and has missed a call-ahead. Cost: a missed appointment. (DRV-P22)
    2. [driver] He is blamed for a delay that is not his. Cost: reproach; deduction risk. (DRV-P22)
    3. [driver] He gets the news by chance; he cannot plan around it. Cost: time. (DRV-P22)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 1; waiting 2; error or dispute points 2
- **7. Good outcome:** "When the road is shut, we both hear it early and she knows it is the road, not me."
- **8. Definition area:** `docs/product/DEFINITION.md:626` (TRAF-001), `:627` (TRAF-002), `:628` (TRAF-003), `:630` (TRAF-005)
- **9. Basis:** imagined; relevant traffic alerts to owner and driver and the fleet slow-speed source are stated.

### DRV-S029 — After a drop-off, the owner cannot find the car
- **2. Situation:** After shopping or a hospital visit the owner comes out into a crowded car park or a busy street and does not know where the car is. The driver has parked in a side lane or a basement level because the front was full.
- **3. Frequency:** weekly for some households — mall, hospital and wedding-hall visits.
- **4. How it goes today without the app:**
    1. She phones the driver (owner; phone call).
    2. The driver tries to describe where he is by a landmark ("the second basement, near the lift") (driver; words).
    3. If the signal is poor in the basement, the call fails (both; no signal).
    4. She walks around looking, or he comes to meet her (both; time).
    5. If it is hot or raining, or she is with a child or an elder, the walk is hard (owner; time, weather).
- **5. Problems:**
    1. [owner] She cannot find the car; the wait is in the heat or rain. Cost: time; discomfort; temper. (DRV-P23)
    2. [driver] He is blamed for parking "far away" though there was no room. Cost: reproach. (DRV-P23)
    3. [both] No signal in basements: no call, no message. Cost: a long wait. (DRV-P29)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 3; error or dispute points 2
- **7. Good outcome:** "She walks straight to the car; I have not had to explain where I am on the phone."
- **8. Definition area:** `docs/product/DEFINITION.md:636` (FIND-001), `:640` (FIND-005), `:641` (FIND-006)
- **9. Basis:** imagined; the parked fix with an optional level photo and the find session with close mode are stated.

### DRV-S030 — The phone rings and buzzes while he drives
- **2. Situation:** On the highway the owner calls twice; a family member sends three WhatsApp messages; the driver's own family calls too. Directions are on his phone's screen.
- **3. Frequency:** daily.
- **4. How it goes today without the app:**
    1. The phone rings (everyone; phone call, messages).
    2. He decides whether to answer; if he does not, the owner is annoyed (driver; judgment).
    3. If he does, he holds the phone against his ear or on his lap (driver; hands).
    4. After the drive, the owner says "why do you not answer?" and the driver says "I was driving" (both; words).
- **5. Problems:**
    1. [driver] He must choose between safety and obedience. Cost: risk of crash, a fine, or blame. (DRV-P06)
    2. [owner] She cannot tell whether the unanswered call means trouble. Cost: worry. (DRV-P05)
    3. [both] Both sides blame the other for the unanswered call. Cost: argument. (DRV-P12)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 1; waiting 0; error or dispute points 3
- **7. Good outcome:** "I do not have to pick up the phone to prove I am fine. The owner knows where I am, so she does not call, and when she does I can say a quick word without crashing."
- **8. Definition area:** `docs/product/DEFINITION.md:586` (PROF-004), `:249` (MOV-035); phone use while driving as a hazard is `:606` (DRIVE-008, later).
- **9. Basis:** imagined; one-tap call and the live view are stated; handling-while-driving detection is later.

### DRV-S031 — Two owners give different orders
- **2. Situation:** The husband says "take me to the office first"; the wife says "the children first, they will be late". Or the father says one thing and the grown son another. The driver stands between.
- **3. Frequency:** weekly in households with more than one adult.
- **4. How it goes today without the app:**
    1. Each family member gives an instruction to the driver, by word or phone (owners; words, phone).
    2. The driver follows whichever came last, or whoever is more senior (driver; judgment).
    3. The one who was overruled complains later (owner; words).
    4. The driver is blamed for choosing the wrong one (both; words).
- **5. Problems:**
    1. [driver] He is caught between two sources of authority. Cost: blame whichever way he chooses. (DRV-P27)
    2. [owner] Each does not know what the other asked. Cost: friction between family members that lands on the driver. (DRV-P27)
    3. [both] There is no record of who instructed what. Cost: blame. (DRV-P50)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "When the family disagrees, I am not the one who has to decide between them, and it is clear who asked for what."
- **8. Definition area:** `docs/product/DEFINITION.md:620` (WATCH-009: "every owner of the household"), `:505` (PRV-002 roles); conflicting instructions between owners are not in the definition.
- **9. Basis:** imagined.

### DRV-S032 — An airport run at an odd hour
- **2. Situation:** An early flight needs a pick-up at 04:00, or a family returns from abroad at 02:00. The driver is asked on the evening before.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The owner phones in the evening (owner; phone call).
    2. The driver agrees; he sets an alarm and sleeps little (driver; alarm).
    3. He arrives at the house, takes the car, and goes (driver; time).
    4. At the airport the flight is delayed; he waits (driver; time, no instruction).
    5. Overtime or a night allowance is not agreed beforehand; the owner may give a tip or nothing (owner; cash).
- **5. Problems:**
    1. [driver] The night hours are an unscheduled extra. Cost: sleep; lost pay. (DRV-P51)
    2. [both] There is no record of how long he was out. Cost: argument later. (DRV-P03)
    3. [driver] A delayed flight means a wait with no instruction. Cost: time. (DRV-P05)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 3; error or dispute points 3
- **7. Good outcome:** "A night run is counted for what it is and I know what I will be paid before I say yes."
- **8. Definition area:** `docs/product/DEFINITION.md:615` (WATCH-004: duty more than 1 h outside the shift window), `:389` (WF-10); a night allowance is not in the definition.
- **9. Basis:** imagined.

### DRV-S033 — A trip out of the city, perhaps overnight
- **2. Situation:** The family travels to another city for a wedding. The driver drives six hours each way and stays overnight.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The owner tells him two or three days beforehand, with the dates (owner; words).
    2. The family gives him fuel and toll money in cash, or he pays and is repaid (owner; cash).
    3. He drives; tolls and meals are paid in cash (driver; cash, receipts).
    4. He sleeps in the car or a servant's room or with a relative of the family (driver; no agreement).
    5. On return, the receipts and the change are tallied from memory (both; memory).
- **5. Problems:**
    1. [driver] Meals and lodging on the trip are not agreed beforehand. Cost: his own money; poor rest. (DRV-P51)
    2. [both] Tolls, fuel and the odometer on the trip are not recorded; later it is hard to say what the trip cost. Cost: argument. (DRV-P43)
    3. [driver] He is far from home with a signal that may fail. Cost: no way to call for help. (DRV-P29)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 5; waiting 2; error or dispute points 4
- **7. Good outcome:** "On a trip away, it is clear what I will spend and be given, everything is recorded as it happens, and I do not argue about the change when I am home."
- **8. Definition area:** `docs/product/DEFINITION.md:437` (PAY-014), `:224` (MOV-010), `:308` (FUEL-001); meal and lodging allowances are not in the definition.
- **9. Basis:** imagined.

### DRV-S034 — An unfair or unsafe demand, or being spoken to badly
- **2. Situation:** A family member asks him to run a personal errand that has nothing to do with the car's work; asks him to carry things late at night; shouts at him in front of the children; or asks him to drive faster than he thinks safe.
- **3. Frequency:** occasional — varies widely by household.
- **4. How it goes today without the app:**
    1. The demand is made in person (family member; words).
    2. The driver complies, or declines quietly, or argues (driver; words).
    3. If he complains, he can speak to the head of household, a relative or the person who recommended him (driver; words).
    4. There is no one to record it or to whom it may be reported safely (both; none).
- **5. Problems:**
    1. [driver] He has no safe channel to raise a concern. Cost: silence; stress; leaving. (DRV-P45)
    2. [driver] An unsafe order puts him, the family and others at risk. Cost: possible accident. (DRV-P45)
    3. [owner] She may never learn how her family treats the driver until he leaves. Cost: loses a good worker. (DRV-P45)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 1; waiting 0; error or dispute points 2
- **7. Good outcome:** "If something is wrong, I can say so safely and it does not cost me my job."
- **8. Definition area:** not in the definition; the app has no driver explanation, reply or note (A8 `docs/product/DEFINITION.md:46`, WF-29 `:408`), and `:699` lists no driver explanation as a non-goal.
- **9. Basis:** imagined.

### DRV-S035 — Working where there is no signal
- **2. Situation:** He is in a basement car park, a village road, or a highway stretch with no data. He must record or sync things; the owner sends a message that does not arrive.
- **3. Frequency:** daily for some drivers; a few times a week for most.
- **4. How it goes today without the app:**
    1. The driver is out of signal; his phone shows no bars (driver; the phone).
    2. The owner's call or message does not get through (owner; phone call).
    3. When the signal returns, the missed calls and the messages arrive together (both; the phone).
    4. A photo, a receipt or a note that was supposed to be sent waits until later (driver; the gallery).
    5. The owner assumes he ignored her (owner; assumption).
- **5. Problems:**
    1. [both] Calls and messages are missed with no explanation. Cost: irritation; mistrust. (DRV-P29)
    2. [driver] Whatever he cannot send now he must remember to send later. Cost: forgotten items. (DRV-P29)
    3. [owner] She cannot tell the difference between "no signal" and "ignoring me". Cost: unfair blame. (DRV-P05)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 2; error or dispute points 2
- **7. Good outcome:** "When there is no signal, everything is kept safely and goes through when I am back in range, and nobody thinks I was ignoring them."
- **8. Definition area:** `docs/product/DEFINITION.md:248` (MOV-034), `:409` (WF-30), `:336` (FUEL-029), `:462` (D-45)
- **9. Basis:** imagined; offline duty close, pending fuel entries and offline pay are stated.

### DRV-S036 — The phone dies, is lost or breaks in the middle of the day
- **2. Situation:** A phone with an old battery dies at 11:00, or it is dropped and the screen goes black, or it is left in a shop. The driver is on a trip with the owner's car.
- **3. Frequency:** a few times a year per driver.
- **4. How it goes today without the app:**
    1. The phone goes dead (driver; the phone).
    2. The owner calls and cannot reach him (owner; phone call).
    3. He may borrow a stranger's phone to call, if he remembers the number (driver; memory, a stranger).
    4. The owner worries, sends someone, or waits (owner; time).
    5. When it is repaired, he pays the cost (driver; cash).
- **5. Problems:**
    1. [both] While he is unreachable nobody knows where he or the car is, or whether he is safe. Cost: panic; trust. (DRV-P24)
    2. [driver] The phone is his, so the repair or replacement is on him. Cost: a week's wages. (DRV-P28)
    3. [driver] He cannot prove what he did while the phone was dead. Cost: blame for gaps. (DRV-P04)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 2; waiting 3; error or dispute points 3
- **7. Good outcome:** "If my phone fails, the day's work is not lost or in doubt, and I can carry on or be reached some other way."
- **8. Definition area:** `docs/product/DEFINITION.md:247` (MOV-033: coverage gaps flagged to the employer), `:619` (WATCH-008), `:592` (PROF-010)
- **9. Basis:** imagined; gaps in coverage as flags, the last-sync notice and new-phone approval are stated.

### DRV-S037 — Running out of mobile data or phone storage
- **2. Situation:** His prepaid data finishes before the month ends; or his old phone has no free space for photos.
- **3. Frequency:** monthly for some drivers.
- **4. How it goes today without the app:**
    1. The data runs out or storage is full (driver; the phone).
    2. He buys a top-up from a shop with his own money (driver; cash).
    3. Anything that needs the internet waits (driver; time).
    4. If the owner wants a location on WhatsApp or a photo, it fails (owner; WhatsApp).
- **5. Problems:**
    1. [driver] He pays for data used for his work. Cost: money each month. (DRV-P28)
    2. [both] Messages and photos fail when his data is out. Cost: miscommunication. (DRV-P29)
    3. [driver] Full storage stops photos he needs to take. Cost: missing evidence. (DRV-P14)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 1
- **7. Good outcome:** "Work does not use up my own data and storage, and nothing important is lost if I am out of balance for a day."
- **8. Definition area:** `docs/product/DEFINITION.md:41` (A3: the driver's own phone only), `:364` (FACE-14: the low-cost reference phone); the cost to the driver is not addressed.
- **9. Basis:** imagined; own phone is stated, the cost is not.


## Part D. Fuel, mileage and the car

### DRV-S038 — An ordinary fuel fill
- **2. Situation:** The tank is low. The driver pulls into a petrol station, fills the car and pays with the owner's cash, the owner's fuel card, or his own money.
- **3. Frequency:** weekly — one or two fills a week per car.
- **4. How it goes today without the app:**
    1. The owner hands him cash or a fuel card, or tells him to pay and be reimbursed (owner; cash, card, words).
    2. The driver fills the car; the attendant prints a slip (driver; the pump).
    3. He keeps the slip, if he thinks of it, in the car's door pocket or his pocket (driver; paper).
    4. He tells the owner the amount, sometimes the litres (driver; words).
    5. The owner may check the slip, or not; change and slips are tallied at the end of the week or month (both; memory).
- **5. Problems:**
    1. [both] The slip is the only evidence, and it is easily lost or faded. Cost: nothing to show if questioned. (DRV-P14)
    2. [owner] She cannot verify the litres or the amount, or whether the car was actually filled. Cost: suspicion; overpayment. (DRV-P15)
    3. [driver] If his own money is used, reimbursement is late. Cost: cash flow. (DRV-P13)
    4. [both] The odometer is not noted at the fill, so there is no link between fuel and distance. Cost: no way to settle a doubt. (DRV-P16)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 4; waiting 1; error or dispute points 4
- **7. Good outcome:** "When I fill the car, it takes me a minute, the record is complete, and nobody ever has to ask me for a receipt."
- **8. Definition area:** `docs/product/DEFINITION.md:308` (FUEL-001), `:310` (FUEL-003), `:341` (FUEL-034), `:437` (PAY-014)
- **9. Basis:** imagined for the ordinary fill; fuel events with photos and odometer reading are stated.

### DRV-S039 — A slip that is missing, faded or unreadable
- **2. Situation:** The petrol attendant says the slip printer is out of paper; or the thermal slip fades in the heat in a week; or the driver lost it. The owner asks for the slip a week later.
- **3. Frequency:** a few times a month.
- **4. How it goes today without the app:**
    1. The attendant does not give a slip, or it is a faint print (attendant; the printer).
    2. The driver stuffs it in the door pocket; it fades in the sun (driver; paper).
    3. When asked, he cannot produce it (driver; the pocket).
    4. He tries to explain the amount by memory (driver; words).
    5. The owner may accept, or may not (owner; judgment).
- **5. Problems:**
    1. [driver] A faded or missing slip makes an honest fill look like a lie. Cost: suspicion; maybe a deduction. (DRV-P14)
    2. [owner] She cannot tell a lost slip from a made-up one. Cost: unresolved doubt. (DRV-P15)
    3. [driver] No second source (the pump's own display, the odometer at the time) is kept. Cost: nothing to show. (DRV-P16)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "A faded slip does not make me look like a thief; there is other proof from the same minute that I filled it."
- **8. Definition area:** `docs/product/DEFINITION.md:308` (FUEL-001: pump-display photo, receipt photo when issued), `:327` (FUEL-020: on-device reading later)
- **9. Basis:** imagined; the pump-display and odometer photos are stated, and reading them by the phone is later.

### DRV-S040 — Forgetting the odometer reading
- **2. Situation:** At the start of the day he forgets to look at the odometer; at the end of the day he is tired and again forgets. Or the odometer is hard to read in the dim light.
- **3. Frequency:** several times a month.
- **4. How it goes today without the app:**
    1. The odometer is not read regularly by anyone (driver; memory).
    2. If the owner wants to know how far the car went, she asks him, or checks the odometer herself on some day (owner; eyes).
    3. A reading is written on a slip, or in a diary, if either is kept (driver; paper).
    4. Months later nobody can say how many kilometres were driven in a given week (both; no record).
- **5. Problems:**
    1. [both] There is no baseline of kilometres, so any mileage doubt cannot be answered. Cost: suspicion of fuel use. (DRV-P16)
    2. [driver] An honest forgotten reading cannot be reconstructed later. Cost: mistrust. (DRV-P34)
    3. [owner] She does not know if the car was driven beyond the work. Cost: unseen use. (DRV-P17)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "I do not have to remember to write the kilometres; it is part of starting and finishing my day, and a missed one is no crime."
- **8. Definition area:** `docs/product/DEFINITION.md:310` (FUEL-003), `:392` (WF-13), `:402` (WF-23: nothing blocks)
- **9. Basis:** imagined; odometer photos at shift start, end and fills are stated.

### DRV-S041 — "Why is the car using so much fuel?"
- **2. Situation:** The owner finds the fuel bill higher than she expects, or the car runs out of petrol sooner than before. She asks the driver to explain.
- **3. Frequency:** a few times a year — the commonest quarrel between an owner and a driver, imagined.
- **4. How it goes today without the app:**
    1. The owner raises it, sometimes angrily (owner; words).
    2. The driver says he has not taken more than the work needed; the car is old, traffic is worse, the AC runs (driver; words).
    3. Neither side has the numbers: kilometres, litres, prices, dates (both; memory).
    4. The owner may ask a mechanic; the mechanic's opinion is not neutral to either side (owner; the mechanic).
    5. It ends unresolved, or with a warning, or with a deduction, or with the driver being replaced (owner; decision).
- **5. Problems:**
    1. [both] No data to settle it; each side defends its story. Cost: ongoing suspicion; maybe the job. (DRV-P15)
    2. [driver] An honest driver is treated as a suspect and cannot prove he is not. Cost: his reputation. (DRV-P15)
    3. [owner] She cannot tell a thieving driver from an old car. Cost: money, or an unfair dismissal. (DRV-P15)
    4. [both] Any deduction is decided without evidence shown to the driver. Cost: unfairness. (DRV-P11)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 5; waiting 2; error or dispute points 5
- **7. Good outcome:** "If the fuel does not add up, we look at the same numbers and see why. If I am honest, the numbers show it."
- **8. Definition area:** `docs/product/DEFINITION.md:313` (FUEL-006), `:315` (FUEL-008), `:316` (FUEL-009), `:319` (FUEL-012), `:321` (FUEL-014), `:46` (A8)
- **9. Basis:** imagined for the quarrel; the checks, the flag with an evidence bundle for the driver and no reply path are stated.

### DRV-S042 — Someone else drives, or the phone is left behind
- **2. Situation:** The owner's son takes the car on Friday night; or the driver leaves his phone at home by mistake; or the mechanic takes the car for a test drive. The odometer rises, but not by the driver's trips.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. A family member or the mechanic uses the car (others; keys).
    2. The driver may or may not be told (driver; words).
    3. The kilometres go up; fuel goes down (the car; the tank).
    4. At the next fill, the fuel-per-kilometre figure looks off (owner; memory).
    5. The driver is asked to explain, and may not know (both; words).
- **5. Problems:**
    1. [driver] He is blamed for fuel or kilometres he did not use. Cost: suspicion; deduction. (DRV-P17)
    2. [owner] She cannot separate the driver's use from the family's. Cost: no accurate picture. (DRV-P17)
    3. [both] Nobody noted who had the keys. Cost: argument. (DRV-P50)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 3; waiting 0; error or dispute points 4
- **7. Good outcome:** "If someone else uses the car, it is plain that it was not me, and I am not blamed for their kilometres."
- **8. Definition area:** `docs/product/DEFINITION.md:313` (FUEL-006: "phone not with car"), `:322` (FUEL-015: employer spot-check photo of the odometer)
- **9. Basis:** imagined; odometer against phone-distance mismatch and the owner's spot-check photo are stated.

### DRV-S043 — The morning vehicle check, and finding a fault
- **2. Situation:** Before leaving, he checks tyres, oil, water, lights and cleanliness, as the owner expects; one morning he finds a worn tyre or a leaking pipe.
- **3. Frequency:** daily for the check; a fault found a few times a year.
- **4. How it goes today without the app:**
    1. The driver walks round the car, from habit and the owner's earlier instructions (driver; eyes).
    2. If something looks wrong, he tells the owner by phone or when she comes out (driver; words).
    3. The owner decides whether to repair or ignore (owner; judgment).
    4. If a fault is found later and not mentioned earlier, it is argued whose duty it was to see it (both; memory).
- **5. Problems:**
    1. [both] The daily check is done from habit, not recorded; a skipped check is argued afterward. Cost: blame. (DRV-P19)
    2. [driver] A fault he reported by word is "not remembered" by the owner. Cost: blamed for a fault he warned about. (DRV-P18)
    3. [owner] She cannot tell whether the check is really done. Cost: unseen neglect. (DRV-P19)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "When I check the car and find a fault, it is on the record that I told the owner, and the time I told her."
- **8. Definition area:** `docs/product/DEFINITION.md:395` (WF-16), `:397` (WF-18 morning vehicle check), `:398` (WF-19), `:404` (WF-25)
- **9. Basis:** imagined for the fault; the morning-check template with photo steps is stated.

### DRV-S044 — A new scratch or dent: who did it?
- **2. Situation:** The owner finds a scratch on the door. The driver says it was there; the owner says it was not.
- **3. Frequency:** a few times a year per car.
- **4. How it goes today without the app:**
    1. The owner notices the scratch and asks (owner; words).
    2. The driver denies it or says it was a pre-existing mark (driver; words).
    3. Neither has a photo from yesterday (both; memory).
    4. The owner may ask him to pay; or let it go; or lose trust (owner; decision).
    5. The scratch gets repaired by the owner's choice of mechanic, with a bill whose reason is vague (owner; cash).
- **5. Problems:**
    1. [driver] He cannot prove the scratch was there before his day. Cost: money, blame. (DRV-P18)
    2. [owner] She cannot tell whether he is lying. Cost: lost trust; money. (DRV-P18)
    3. [both] No dated photo of the car's condition exists. Cost: arguments repeat. (DRV-P19)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 3
- **7. Good outcome:** "The car's condition at the start of my day is on record, so a scratch can be placed in time and we do not guess."
- **8. Definition area:** `docs/product/DEFINITION.md:311` (FUEL-004: reference photos), `:395` (WF-16: photo steps), `:404` (WF-25)
- **9. Basis:** imagined; reference photos and photo steps in checklists are stated; damage dispute handling itself is not.

### DRV-S045 — The workshop: service, repair, and the bill
- **2. Situation:** The car is due for service, or breaks a part. The owner sends the driver to the workshop she uses, or to a mechanic he knows.
- **3. Frequency:** every month or two.
- **4. How it goes today without the app:**
    1. The owner says the car needs service and gives money, or the driver pays and claims it back (owner; cash).
    2. The driver takes the car to the workshop and waits (driver; time).
    3. The mechanic names the work and the price by word (mechanic; words).
    4. The driver reports the price by phone; the owner agrees or negotiates (both; phone call).
    5. A bill is given, or not; the parts changed are not verified (workshop; paper).
- **5. Problems:**
    1. [driver] The owner may suspect he takes a commission from the mechanic. Cost: reputation; sometimes true. (DRV-P48)
    2. [owner] She cannot verify the work or the parts. Cost: overpayment. (DRV-P48)
    3. [driver] If he lends his money to pay, repayment is slow. Cost: cash flow. (DRV-P13)
- **6. Difficulty without the app:** steps 5; people to reach 3; things to remember or keep 3; waiting 3; error or dispute points 3
- **7. Good outcome:** "A repair is recorded with the price and the bill, so nobody thinks I am taking a cut."
- **8. Definition area:** `docs/product/DEFINITION.md:334` (FUEL-027: service history on the vehicle), `:437` (PAY-014)
- **9. Basis:** imagined; the vehicle's service history is stated; verifying workshop bills is not.

### DRV-S046 — A challan, a toll or a parking ticket
- **2. Situation:** A traffic-police ticket arrives by SMS or in the post for the car for an offence last month. Or a toll booth charge, or a parking-fine slip on the windscreen.
- **3. Frequency:** several times a year.
- **4. How it goes today without the app:**
    1. The owner (as registered holder) gets the ticket (owner; SMS, post).
    2. She asks the driver whether he remembers the day (owner; words).
    3. He may or may not have been the one driving; the date alone does not tell (both; memory).
    4. Who pays is a matter of the owner's mood and custom: the driver, the owner, or half each (owner; decision).
    5. A parking ticket on the windscreen is paid at once or ignored (driver; cash).
- **5. Problems:**
    1. [both] There is no record of who drove where and when, so a ticket cannot be tied to the driver. Cost: argument about who pays. (DRV-P39)
    2. [driver] He may be charged for something he did not do. Cost: money. (DRV-P39)
    3. [owner] She may be paying for something he did and does not admit. Cost: money. (DRV-P39)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "A ticket can be placed on a trip, so we know who was at the wheel and what we decide about it is fair."
- **8. Definition area:** not in the definition (the trail and trips exist, `docs/product/DEFINITION.md:224` MOV-010, but fines, tolls and parking charges are not a feature).
- **9. Basis:** imagined.

### DRV-S047 — Stopped by the police: the right papers
- **2. Situation:** At a checkpoint an officer asks for the licence, the car's papers and the registration. The driver may not have the car's papers; they are kept by the owner.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The officer stops the car (police; hand).
    2. The driver shows his licence if he has it; the car's papers may be in the glove box, or at home (driver; paper).
    3. If anything is missing or expired, a fine or a bribe is asked (police; cash).
    4. He calls the owner, who may not answer (driver; phone call).
    5. The delay, and any money paid, are not recorded (both; memory).
- **5. Problems:**
    1. [driver] He may not know what to carry or show. Cost: a fine or a bribe, time. (DRV-P40)
    2. [driver] An expired licence is found only now. Cost: vehicle held; embarrassment. (DRV-P35)
    3. [both] Money paid to the police by the driver is not accounted. Cost: argument later. (DRV-P43)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 3; waiting 3; error or dispute points 3
- **7. Good outcome:** "At a checkpoint I have what I need, my licence is current, and I can reach the owner at once if there is trouble."
- **8. Definition area:** `docs/product/DEFINITION.md:585` (PROF-003: licence expiry), `:586` (PROF-004: one-tap call); the car's papers and police-stop help are not in the definition.
- **9. Basis:** imagined.

### DRV-S048 — Two cars, or a new car, in the household
- **2. Situation:** The household has two cars and one driver who drives both; or buys a new car; or sells the old.
- **3. Frequency:** a few times per household in years.
- **4. How it goes today without the app:**
    1. The owner tells him which car to use by word each day (owner; words).
    2. He keeps each car's slips and fuel in his head (driver; memory).
    3. A new car brings new habits: a different fuel type, a different odometer (driver; memory).
    4. When the old car goes, its fuel and service history go with the paperwork, if kept (owner; paper).
- **5. Problems:**
    1. [both] Fuel and kilometres of two cars blur in his memory and the owner's. Cost: confusion; blame. (DRV-P17)
    2. [driver] A new car's quirks (petrol versus diesel) are learned by mistake. Cost: a damaged engine and blame. (DRV-P19)
    3. [owner] She has no history per car. Cost: no baseline. (DRV-P16)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 4; waiting 0; error or dispute points 3
- **7. Good outcome:** "Each car has its own history, and I always know which one I am working with."
- **8. Definition area:** `docs/product/DEFINITION.md:333` (FUEL-026), `:334` (FUEL-027)
- **9. Basis:** imagined; several vehicles per household and per-vehicle history are stated.


## Part E. Pay, advances, loans, deductions and records

### DRV-S049 — Pay day: the ordinary month end, paid in cash
- **2. Situation:** At the end or beginning of the month the owner pays the driver his salary in cash, in an envelope. The amount is the agreed salary, perhaps adjusted by leave or advances.
- **3. Frequency:** monthly — twelve times a year.
- **4. How it goes today without the app:**
    1. The driver waits for the owner to remember, or reminds her (driver; words).
    2. She takes the cash from a cupboard or the bank and counts it (owner; cash).
    3. She hands it over, possibly with a remark about leave or an advance taken (owner; words).
    4. He counts it later; if short, he may say so, or not (driver; counting).
    5. No receipt is written, or a note in a diary is made by one side (either; paper).
    6. Any advance repaid or leave deducted is from memory (both; memory).
- **5. Problems:**
    1. [both] No proof that the money was paid, or how much. Cost: an argument if either says otherwise. (DRV-P08)
    2. [driver] He does not see how the figure was reached. Cost: cannot check; accepts a shortfall. (DRV-P07)
    3. [driver] He waits for pay without a date he can rely on. Cost: rent and bills late. (DRV-P09)
    4. [owner] She forgets whether last month was paid in full. Cost: double payment or an accusation. (DRV-P08)
- **6. Difficulty without the app:** steps 6; people to reach 1; things to remember or keep 5; waiting 2; error or dispute points 5
- **7. Good outcome:** "On pay day I know the amount, I see how it was worked out, I can see the payment is recorded, and neither of us can doubt that it was paid."
- **8. Definition area:** `docs/product/DEFINITION.md:431` (PAY-008), `:455` (PAY-032 cash needs no receipt), `:456` (PAY-033), `:461` (PAY-038)
- **9. Basis:** imagined for the cash habit; period pay runs, payment records including cash, and the driver's acknowledgement are stated.

### DRV-S050 — "That is not how many days I worked"
- **2. Situation:** The owner counts 24 working days; the driver counts 26. The salary is a fixed monthly amount reduced for absences, and the two counts differ.
- **3. Frequency:** monthly in some households; a few times a year in others.
- **4. How it goes today without the app:**
    1. The owner adds up days from her memory or a calendar mark (owner; memory, calendar).
    2. The driver adds up from his memory (driver; memory).
    3. They compare at pay time (both; words).
    4. They argue over a particular day, a late arrival, a half day, a holiday (both; words).
    5. One side gives in, usually the driver (driver; words).
- **5. Problems:**
    1. [both] Days and hours are not recorded; the dispute is memory against memory. Cost: pay lost; resentment. (DRV-P02)
    2. [driver] The driver typically gives in, as he depends on the job. Cost: money. (DRV-P12)
    3. [both] Half days and waiting time are valued by mood. Cost: unfairness. (DRV-P03)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 4; waiting 1; error or dispute points 4
- **7. Good outcome:** "At month end the days and hours are already counted, we both see the same count, and I am paid for what I worked."
- **8. Definition area:** `docs/product/DEFINITION.md:393` (WF-14), `:414` (WF-35), `:431` (PAY-008), `:388` (WF-09)
- **9. Basis:** imagined; hours approved per period, day classes and hand-over to pay are stated.

### DRV-S051 — The owner pays late
- **2. Situation:** The fifth of the month comes and goes without pay. The owner is travelling or short of cash or has forgotten. The driver's rent is due.
- **3. Frequency:** a few times a year in some households.
- **4. How it goes today without the app:**
    1. The driver waits a day or two, hoping it comes (driver; time).
    2. He hints, or asks directly, which he dislikes (driver; words).
    3. The owner says "tomorrow" (owner; words).
    4. He borrows from a relative or a shopkeeper to cover (driver; loan).
    5. The pay arrives, sometimes in part (owner; cash).
- **5. Problems:**
    1. [driver] He must ask for his own pay. Cost: dignity; risk of annoying the employer. (DRV-P09)
    2. [driver] He pays the cost of the delay (borrowing, a late fee). Cost: money. (DRV-P09)
    3. [owner] She loses track of what is owed. Cost: partial payments not recorded. (DRV-P07)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 3; waiting 4; error or dispute points 3
- **7. Good outcome:** "If pay is late, the owner is reminded without my having to ask, and I know when it is coming."
- **8. Definition area:** `docs/product/DEFINITION.md:465` (PAY-042), `:457` (PAY-034: reminders)
- **9. Basis:** imagined; expected items past due and daily reminders are stated.

### DRV-S052 — Being paid by bank or wallet: details, receipt, "received"
- **2. Situation:** The owner will pay the salary by bank transfer or a mobile wallet instead of cash. The driver needs to give his account or wallet details; the owner sends the money and may send a screenshot as proof.
- **3. Frequency:** monthly where used.
- **4. How it goes today without the app:**
    1. The driver gives his account number or wallet number by voice or on a slip, sometimes wrongly written (driver; paper, words).
    2. The owner or her husband sends the money from a banking app (owner; phone).
    3. She sends a screenshot on WhatsApp, if she thinks of it (owner; WhatsApp).
    4. The driver looks at his own balance or SMS to see it arrived (driver; the phone).
    5. A wrong digit sends the money to someone else; tracing it takes days (both; the bank).
- **5. Problems:**
    1. [driver] Account details are given by voice or paper, and a mistake sends money astray. Cost: lost or delayed pay. (DRV-P08)
    2. [driver] He cannot always read the screenshot or the SMS, or may not have the data to see it. Cost: no confirmation. (DRV-P33)
    3. [both] No shared record that it arrived. Cost: dispute. (DRV-P08)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 2; error or dispute points 4
- **7. Good outcome:** "My account details are kept right, I see the payment as soon as it is made, and the record shows I got it."
- **8. Definition area:** `docs/product/DEFINITION.md:466` (PAY-043), `:455` (PAY-032), `:456` (PAY-033), `:146` (D-29)
- **9. Basis:** imagined for the habit; the pay instructions, receipts and the received/not received answer are stated.

### DRV-S053 — Pay "arrived" in the owner's mind but not in the driver's hand
- **2. Situation:** The owner says she sent the money on the 3rd. The driver's phone shows nothing; or the amount is less than expected.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The owner says she sent it (owner; words).
    2. The driver says it has not arrived or is short (driver; words).
    3. She sends a screenshot or says it is "in process" (owner; WhatsApp).
    4. They check the bank or wallet; the details may be wrong or the transfer failed (both; apps).
    5. The delay can last days (both; waiting).
- **5. Problems:**
    1. [driver] He has no way to say "not received" in a way that is recorded. Cost: has to beg or be called a liar. (DRV-P12)
    2. [both] The record does not exist in shared form. Cost: each says the other is wrong. (DRV-P08)
    3. [driver] While it is settled, he is without pay. Cost: bills. (DRV-P09)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 2; waiting 3; error or dispute points 4
- **7. Good outcome:** "If the money has not come, the owner knows at once, and neither of us has to call the other a liar."
- **8. Definition area:** `docs/product/DEFINITION.md:456` (PAY-033), `:457` (PAY-034), `:146` (D-29)
- **9. Basis:** imagined; the "not received" answer reaching the owner urgently is stated.

### DRV-S054 — Asking for an advance
- **2. Situation:** The driver's child is ill and the hospital wants Rs 15,000 today; he needs an advance against next month's pay.
- **3. Frequency:** several times a year per driver.
- **4. How it goes today without the app:**
    1. He summons courage to ask the owner in person (driver; words).
    2. The owner says yes, maybe, or no, sometimes after consulting a spouse (owner; words).
    3. If yes, she hands over cash, perhaps less (owner; cash).
    4. Recovery is agreed vaguely ("take it back over a few months") (both; words).
    5. Each remembers a different amount and schedule (both; memory).
- **5. Problems:**
    1. [driver] An urgent need meets an owner who may be away or unwilling. Cost: a child's treatment. (DRV-P26)
    2. [both] The amount, date and plan are spoken only. Cost: argument later. (DRV-P10)
    3. [driver] Asking is humbling and risks the relationship. Cost: dignity. (DRV-P09)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 4; waiting 2; error or dispute points 4
- **7. Good outcome:** "I ask once, I get a clear answer quickly, and what I owe and how it will be taken back is written down."
- **8. Definition area:** `docs/product/DEFINITION.md:434` (PAY-011), `:458` (PAY-035), `:455` (PAY-032)
- **9. Basis:** imagined; advances booked and visible to both sides are stated.

### DRV-S055 — A larger loan, repaid in instalments, and its changes
- **2. Situation:** For a wedding or a house repair the driver needs Rs 50,000, which the owner agrees to lend to be repaid over six months, then the plan changes when a month is hard.
- **3. Frequency:** once or twice in a driver's years with a household.
- **4. How it goes today without the app:**
    1. He asks; she agrees to a sum and a monthly cut (both; words).
    2. She hands over the cash in one or two parts (owner; cash).
    3. Each month she deducts the instalment from salary, or forgets, or he reminds her (owner; memory).
    4. One month he asks to skip; she agrees by word (both; words).
    5. At the end, the total repaid is argued (both; memory).
- **5. Problems:**
    1. [both] No running balance; each side remembers a different total. Cost: argument. (DRV-P10)
    2. [driver] An instalment taken twice, or not taken and then taken together, makes the next pay unexpectedly small. Cost: cash shock. (DRV-P10)
    3. [driver] If he leaves or is dismissed, the remainder is demanded at once. Cost: debt he cannot pay. (DRV-P53)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 5; waiting 1; error or dispute points 5
- **7. Good outcome:** "I always know how much I still owe, what comes off each month, and when it will end, and a change is agreed and written, not assumed."
- **8. Definition area:** `docs/product/DEFINITION.md:459` (PAY-036), `:460` (PAY-037), `:461` (PAY-038), `:79` (UR-19)
- **9. Basis:** imagined; loans with instalment plans, plan changes and early repayment are stated.

### DRV-S056 — A deduction from pay on an accusation
- **2. Situation:** The owner says the driver was late three times, or caused a dent, or that fuel is missing, and cuts Rs 3,000 from this month's pay.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The owner tells him at pay time, or just pays less without a word (owner; words, cash).
    2. The driver asks why (driver; words).
    3. She says "you know why" or names an incident from memory (owner; words).
    4. He says it is not true or it was not his fault (driver; words).
    5. She does not change her mind, or perhaps does; either way nothing is written (both; words).
- **5. Problems:**
    1. [driver] He is not shown any evidence for the cut. Cost: money; sense of unfairness. (DRV-P11)
    2. [driver] He cannot answer in a way that is heard; his word has less weight. Cost: has to accept. (DRV-P12)
    3. [owner] She cannot be sure she is right either. Cost: lingering doubt. (DRV-P15)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 4
- **7. Good outcome:** "If I am docked, I am shown exactly why with proof I can look at, and nothing comes off my pay without the owner confirming it."
- **8. Definition area:** `docs/product/DEFINITION.md:435` (PAY-012), `:412` (WF-33), `:70` (UR-10), `:46` (A8)
- **9. Basis:** imagined; employer-confirmed deductions with the evidence given to the driver, and no driver reply, are stated.

### DRV-S057 — Why is my pay lower than I expected?
- **2. Situation:** The driver expected Rs 40,000 and is paid Rs 33,000. Some of it is an advance instalment and a confirmed deduction; part was held back to stay above a minimum.
- **3. Frequency:** monthly in a household with advances; several times a year otherwise.
- **4. How it goes today without the app:**
    1. He counts the cash and finds it is less (driver; counting).
    2. He asks why (driver; words).
    3. She lists the reasons from memory: an advance, a cut, a day (owner; words).
    4. He does not know whether it is right; he did not keep his own count (driver; memory).
    5. A held-back part (if the owner chose not to take everything this month) is "carried" in her head (owner; memory).
- **5. Problems:**
    1. [driver] He cannot see a breakdown, so cannot check it. Cost: accepts an error or an unfair cut. (DRV-P07)
    2. [owner] She forgets what she held over. Cost: owes or is owed an unknown amount. (DRV-P10)
    3. [driver] Cannot plan the month. Cost: rent, school fees. (DRV-P41)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 4; waiting 0; error or dispute points 4
- **7. Good outcome:** "Every rupee of the difference is listed with its reason and its date, and I do not have to argue to see it."
- **8. Definition area:** `docs/product/DEFINITION.md:433` (PAY-010), `:461` (PAY-038), `:454` (PAY-031)
- **9. Basis:** imagined; the pay-run lines naming each term's source and the floor with carry-forward are stated.

### DRV-S058 — Expense money: a float, and spending his own
- **2. Situation:** The owner gives him Rs 5,000 for tolls, parking, tea, and small repairs through the month; he also spends his own small sums.
- **3. Frequency:** weekly handling; monthly reckoning.
- **4. How it goes today without the app:**
    1. She gives him cash from time to time, or says "pay and I will repay" (owner; cash, words).
    2. He spends and keeps what slips he gets (driver; paper).
    3. Small amounts (parking, tea) have no slip (driver; memory).
    4. At some point she asks "where did the money go?" (owner; words).
    5. He adds up from memory and slips; the rest is "I spent it" (driver; words).
- **5. Problems:**
    1. [both] There is no running balance of the float. Cost: argument over what is left. (DRV-P43)
    2. [driver] His own spending is repaid late or in part. Cost: his money. (DRV-P13)
    3. [driver] Small spends without a slip cannot be proved. Cost: suspicion. (DRV-P14)
    4. [owner] She cannot tell unexplained spending from an honest sum. Cost: loses trust. (DRV-P43)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 5; waiting 1; error or dispute points 5
- **7. Good outcome:** "Every rupee she gives me and every rupee I spend is on one list, and at month end it simply adds up."
- **8. Definition area:** `docs/product/DEFINITION.md:437` (PAY-014), `:455` (PAY-032 float funding and float returned)
- **9. Basis:** imagined; expense float, approved expenses and out-of-pocket reimbursement are stated.

### DRV-S059 — "How much have I earned so far?"
- **2. Situation:** In the middle of the month the driver wants to know how much he has earned and what is owed, to decide whether he can afford his daughter's school fees on the 20th.
- **3. Frequency:** weekly thought, monthly action.
- **4. How it goes today without the app:**
    1. He tries to add up days and overtime in his head (driver; memory).
    2. He remembers what advances he has taken (driver; memory).
    3. He asks the owner, who gives a rough figure or says "wait until pay day" (owner; words).
    4. He guesses and borrows if short (driver; words).
- **5. Problems:**
    1. [driver] He has no running figure; planning is guesswork. Cost: borrowing; late fees. (DRV-P41)
    2. [driver] Asking the owner mid-month is awkward. Cost: dignity. (DRV-P09)
    3. [both] The figures from memory differ. Cost: conflict at month end. (DRV-P07)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 4; waiting 1; error or dispute points 3
- **7. Good outcome:** "I can see what I have earned so far today and this month, and what is coming, without asking anyone."
- **8. Definition area:** `docs/product/DEFINITION.md:494` (RWD-20), `:461` (PAY-038: the "pay so far this period" preview)
- **9. Basis:** imagined; the daily earnings figure and the pay-so-far preview are stated.

### DRV-S060 — The month's statement: "Confirmed" or "Not confirmed"
- **2. Situation:** At the end of the period the owner sends the driver a statement of the period: lines, payments, advance and loan balances. The driver has to say whether he agrees.
- **3. Frequency:** monthly.
- **4. How it goes today without the app:**
    1. There is no statement; the owner may tell the figures by voice or write them in a diary (owner; words, paper).
    2. The driver says "okay" because it is polite, or because he does not follow (driver; words).
    3. Months later the figures are argued from each side's memory (both; memory).
- **5. Problems:**
    1. [driver] He agrees without understanding, or disagrees silently. Cost: later argument; no recorded agreement. (DRV-P12)
    2. [both] There is no shared document to point to. Cost: dispute. (DRV-P07)
    3. [driver] Reading a written statement may be hard. Cost: relies on someone else to read it. (DRV-P33)
- **6. Difficulty without the app:** steps 3; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "Each month I get one clear statement in my language; I say yes or no, and it is recorded."
- **8. Definition area:** `docs/product/DEFINITION.md:467` (PAY-044), `:159` (D-42), `:507` (PRV-004: notices in English and Urdu)
- **9. Basis:** imagined; the one-tap statement and the Urdu notice are stated.

### DRV-S061 — A mistake: the wrong figure entered
- **2. Situation:** At the pump, in a hurry, he mistypes 4.5 litres as 45, or the owner records the wrong amount for an advance. It must be corrected without looking like fraud.
- **3. Frequency:** a few times a month across a household's records, imagined.
- **4. How it goes today without the app:**
    1. Whatever is kept is on a slip, in a diary or in memory (both; paper, memory).
    2. A mistake is noticed later by one side (either; chance).
    3. If it is the driver's, he says "it was a mistake" and the owner chooses whether to believe it (both; words).
    4. A paper entry is struck out or rewritten, and nobody can tell what the original was (either; pen).
- **5. Problems:**
    1. [driver] An honest mistake looks like deceit. Cost: lost credibility. (DRV-P34)
    2. [both] A struck-out figure leaves no trace of what was there. Cost: nobody can verify. (DRV-P34)
    3. [owner] She cannot tell a slip from a lie. Cost: suspicion. (DRV-P15)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 3
- **7. Good outcome:** "If I get a figure wrong, I can put it right, the correction is visible with the reason, and it is not held against me."
- **8. Definition area:** `docs/product/DEFINITION.md:298` (INT-29), `:426` (PAY-003), `:383` (WF-04)
- **9. Basis:** imagined; corrections as new events with a reason, never overwriting, are stated.

### DRV-S062 — A record he forgot to make
- **2. Situation:** He forgot to record a fill, or an errand, or a repair; two days later he remembers, with nothing in hand but memory.
- **3. Frequency:** a few times a month.
- **4. How it goes today without the app:**
    1. He realises the omission (driver; memory).
    2. He tells the owner by word, if he thinks it matters (driver; words).
    3. The owner accepts it, or asks for proof which he does not have (owner; words).
    4. The receipt is gone or faded (driver; paper).
- **5. Problems:**
    1. [driver] The omission looks like hiding something. Cost: suspicion. (DRV-P34)
    2. [both] There is no way to add the missing item with its true date. Cost: records with holes. (DRV-P47)
    3. [owner] She cannot tell what else may be missing. Cost: doubt about everything. (DRV-P47)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "If I forgot to record something, I can add it afterwards, honestly marked as late, and it is clear to both of us."
- **8. Definition area:** `docs/product/DEFINITION.md:409` (WF-30), `:410` (WF-31: evidence-gap report), `:418` (WF-39: items a driver adds are pending review)
- **9. Basis:** imagined; the evidence-gap report and driver-added pending items are stated.


## Part F. Incentives, driving, emergencies, leaving, and everything else

### DRV-S063 — A bonus offered: "if you do well this month"
- **2. Situation:** The owner says "if you are on time every day this month, I will give you Rs 3,000 extra". The driver wants to know the rule exactly and be sure it will be honoured.
- **3. Frequency:** a few times a year, in households that use incentives.
- **4. How it goes today without the app:**
    1. The owner says it in passing (owner; words).
    2. The driver tries to remember the conditions (driver; memory).
    3. During the month neither keeps count (both; memory).
    4. At month end, she says it was missed by a late day; he says that day did not count (both; words).
    5. The bonus is paid in part, in full, or forgotten (owner; cash).
- **5. Problems:**
    1. [both] The condition is unclear and never recorded. Cost: argument; disappointment. (DRV-P42)
    2. [driver] An incentive he worked for can be taken away by a spoken reinterpretation. Cost: money, effort wasted. (DRV-P42)
    3. [driver] He does not know how far along he is. Cost: cannot decide where to put effort. (DRV-P41)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "I agree to a goal with a number, I can see what the rule is whenever I want, and when I reach it I am paid what we agreed."
- **8. Definition area:** `docs/product/DEFINITION.md:477` (RWD-03), `:481` (RWD-07), `:493` (RWD-19), `:496` (RWD-22)
- **9. Basis:** imagined; goals accepted by the driver, stored rules readable by him and reachable thresholds are stated.

### DRV-S064 — A streak, his own progress, and a reward put on hold
- **2. Situation:** The driver has been present and on time for 12 scheduled days in a row, and has an owner-funded reward pending. Then one day's record is questioned.
- **3. Frequency:** weekly view; a held reward a few times a year.
- **4. How it goes today without the app:**
    1. Nobody counts consecutive good days (both; no record).
    2. A reward, if given, is a gift or a promise kept at the owner's pleasure (owner; cash).
    3. If something goes wrong, she says "forget the bonus" (owner; words).
    4. He does not know what part of the month earned what (driver; memory).
- **5. Problems:**
    1. [driver] Effort over weeks is not seen or remembered. Cost: no recognition. (DRV-P42)
    2. [driver] A bonus can vanish on a remark. Cost: money; motivation. (DRV-P42)
    3. [both] There is no basis for deciding what a missed day costs. Cost: arbitrary. (DRV-P11)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 3; waiting 1; error or dispute points 3
- **7. Good outcome:** "My good weeks are counted and visible to me, and if something puts a reward on hold I am told exactly what and why."
- **8. Definition area:** `docs/product/DEFINITION.md:478` (RWD-04), `:479` (RWD-05), `:480` (RWD-06), `:493` (RWD-19)
- **9. Basis:** imagined; streaks, progress against his own past and rewards held for the flag-review window are stated.

### DRV-S065 — "You brake too hard": the owner's complaint about driving
- **2. Situation:** The owner or her husband says the driver brakes hard and takes corners fast, the children feel sick; or the opposite, that he drives too slowly. The driver says traffic is the reason.
- **3. Frequency:** monthly in some households; a recurring grievance.
- **4. How it goes today without the app:**
    1. The owner feels the braking from the back seat and says so (owner; words).
    2. The driver says he had to brake for a motorbike (driver; words).
    3. She cannot judge the real number of hard stops; she remembers the worst one (owner; memory).
    4. Neither has data; the quarrel is about impressions (both; words).
- **5. Problems:**
    1. [driver] An honest driver is blamed for one hard stop to avoid an accident. Cost: reproach. (DRV-P12)
    2. [owner] She cannot tell a careful driver from a reckless one. Cost: worry; maybe a change of driver. (DRV-P15)
    3. [both] There is no baseline for what is normal for this driver or this road. Cost: unfair comparison. (DRV-P16)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 3
- **7. Good outcome:** "My driving is measured fairly against my own usual, and a stop I made to avoid an accident is not held against me."
- **8. Definition area:** `docs/product/DEFINITION.md:599` (DRIVE-001), `:601` (DRIVE-003), `:605` (DRIVE-007), `:604` (DRIVE-006: not a reward input in R1)
- **9. Basis:** imagined; harsh-event metrics against the driver's own average and the weekly score for the owner are stated.

### DRV-S066 — Told he was speeding
- **2. Situation:** The owner is told, or sees, that the car was driven at 90 in a 60 zone; the driver says the road was empty and the limit unmarked.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. A speeding camera ticket arrives, or a family member remarks (owner; SMS, words).
    2. The driver says he was keeping up with traffic (driver; words).
    3. There is no speed record; it is his word against a ticket or a feeling (both; none).
    4. A ticket is paid by one or the other (both; decision).
- **5. Problems:**
    1. [driver] He cannot show the road's real limit or his actual speed. Cost: blame. (DRV-P39)
    2. [owner] She cannot tell if the driver is regularly fast. Cost: safety worry. (DRV-P15)
    3. [both] No agreed limit for roads without a sign. Cost: argument. (DRV-P01)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 0; error or dispute points 3
- **7. Good outcome:** "I know the limit I am judged against, and I see exactly what was recorded if I am told I was too fast."
- **8. Definition area:** `docs/product/DEFINITION.md:600` (DRIVE-002), `:602` (DRIVE-004), `:147` (D-30)
- **9. Basis:** imagined; speeding events with labelled limit sources, tolerance and a flag margin are stated.

### DRV-S067 — An accident
- **2. Situation:** A motorbike hits the side of the car in traffic, or the driver hits a pole. Someone may be hurt; the car is damaged; a crowd gathers.
- **3. Frequency:** rare — once or twice in a driver's career, imagined; minor bumps more often.
- **4. How it goes today without the app:**
    1. He stops, checks if anyone is hurt (driver; eyes).
    2. He calls the owner; the owner may not answer (driver; phone call).
    3. He tries to describe where he is by landmark (driver; words).
    4. A crowd, a police officer or the other party presses him on what happened (others; words).
    5. The owner arrives, sends someone, or calls insurance and the police (owner; phone calls).
    6. Blame and costs are argued, with the driver at a disadvantage (both; words).
- **5. Problems:**
    1. [driver] He is alone, shaken, and must make several calls under pressure. Cost: delay; poor decisions. (DRV-P25)
    2. [owner] She is told late, and by phone, with only a landmark. Cost: slow help. (DRV-P25)
    3. [driver] He cannot prove what happened. Cost: unfair blame. (DRV-P12)
    4. [both] If the phone is damaged or the signal is poor, nobody knows. Cost: a long silence. (DRV-P24)
- **6. Difficulty without the app:** steps 6; people to reach 3; things to remember or keep 3; waiting 3; error or dispute points 4
- **7. Good outcome:** "The owner knows at once that I have had an accident and exactly where, so help starts while I am still catching my breath."
- **8. Definition area:** `docs/product/DEFINITION.md:620` (WATCH-009), `:166` (D-49), `:586` (PROF-004)
- **9. Basis:** imagined; the one-tap emergency with kind and last fix, urgent to every owner with a call button, is stated.

### DRV-S068 — A breakdown or a flat tyre far from home
- **2. Situation:** The car stops on a highway in the evening, or a tyre bursts; he has no spare or no tools; the signal is weak.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. He pulls over and tries to fix or call (driver; phone, tools).
    2. He calls the owner, who may not answer, or a mechanic he knows (driver; phone call).
    3. He describes his location by word (driver; words).
    4. A tow or a tyre man comes; he pays cash from his pocket or the owner transfers money (both; cash).
    5. The cost and delay are argued afterwards (both; memory).
- **5. Problems:**
    1. [driver] He may be stranded at night, with no money and no signal. Cost: safety risk; stress. (DRV-P25)
    2. [driver] He pays the fix himself and waits for repayment. Cost: money. (DRV-P13)
    3. [owner] She cannot tell where he is or what is wrong. Cost: worry. (DRV-P25)
- **6. Difficulty without the app:** steps 5; people to reach 3; things to remember or keep 3; waiting 4; error or dispute points 3
- **7. Good outcome:** "If the car stops, the owner knows where I am and what kind of trouble it is, and I do not have to find the right words or the right number."
- **8. Definition area:** `docs/product/DEFINITION.md:620` (WATCH-009: breakdown kind), `:437` (PAY-014)
- **9. Basis:** imagined; the breakdown kind of the emergency is stated.

### DRV-S069 — An unsafe moment: a threat, a robbery, a mob
- **2. Situation:** At night on a quiet road he is stopped by men; or a crowd surrounds the car after a protest; or a passenger behaves threateningly.
- **3. Frequency:** rare, but in some cities not exceptional.
- **4. How it goes today without the app:**
    1. He tries to stay calm and comply or move off (driver; judgment).
    2. If he can, he calls the owner or the police (driver; phone call).
    3. Often he cannot; the phone may be taken (driver; none).
    4. The family does not know until he is overdue and unanswered (owner; time).
    5. After, he may fear telling the owner what happened (driver; words).
- **5. Problems:**
    1. [driver] Nobody knows he is in danger. Cost: personal safety. (DRV-P25)
    2. [owner] She learns late, or never. Cost: risk to people and car. (DRV-P24)
    3. [driver] He bears the loss if the phone or car is taken. Cost: money. (DRV-P28)
- **6. Difficulty without the app:** steps 5; people to reach 2; things to remember or keep 1; waiting 3; error or dispute points 2
- **7. Good outcome:** "If I am in danger, the owner knows where I am without my having to speak or make a call."
- **8. Definition area:** `docs/product/DEFINITION.md:620` (WATCH-009: kind "other"), `:247` (MOV-033: a silent sampler is flagged)
- **9. Basis:** imagined; the "other" emergency with the last fix is stated; threats and a silent alarm as such are not.

### DRV-S070 — The owner is away and he needs a decision or money
- **2. Situation:** The owner is abroad for two weeks; the wife is in charge, or nobody is. The car needs a repair, or the driver's salary is due, or a school run changes.
- **3. Frequency:** a few weeks every year in some households.
- **4. How it goes today without the app:**
    1. He tries the owner on WhatsApp and may get an answer in hours (driver; WhatsApp).
    2. He asks the wife, who may not have authority or cash (driver; words).
    3. He waits, or pays himself and claims later (driver; waiting, cash).
    4. On return, the owner decides by memory what to reimburse (owner; memory).
- **5. Problems:**
    1. [driver] He has no one with authority to turn to. Cost: stuck work; money. (DRV-P26)
    2. [driver] Whatever he pays or does in the gap is unrecorded. Cost: argument on return. (DRV-P13)
    3. [owner] She does not know what was decided in her absence. Cost: surprise. (DRV-P20)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 3; waiting 4; error or dispute points 3
- **7. Good outcome:** "When the owner is away, I know who can decide, and what I decide or spend is on the record for her return."
- **8. Definition area:** `docs/product/DEFINITION.md:505` (PRV-002: delegate role), `:437` (PAY-014)
- **9. Basis:** imagined.

### DRV-S071 — The driver decides to leave: the final account
- **2. Situation:** The driver finds a better job, or must move to his village. He gives a month's notice and wants his dues.
- **3. Frequency:** once per job.
- **4. How it goes today without the app:**
    1. He tells the owner, with a date (driver; words).
    2. The owner may be offended, may ask him to stay, may start looking for another driver (owner; words).
    3. In the last weeks, nobody tracks what is owed (both; memory).
    4. At the end she counts salary to the last day, any loan left, any expenses, from memory (owner; memory).
    5. He accepts what she says, or argues (both; words).
- **5. Problems:**
    1. [both] The final amount is a guess. Cost: argument at the worst time. (DRV-P53)
    2. [driver] A loan balance might be demanded in full on the spot. Cost: debt, or giving up pay. (DRV-P10)
    3. [driver] He has nothing in writing to show what he did there. Cost: no reference. (DRV-P36)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 5; waiting 2; error or dispute points 4
- **7. Good outcome:** "When I leave, the final account is already worked out, we both see how, and I walk away paid in full with a record of my work."
- **8. Definition area:** `docs/product/DEFINITION.md:462` (PAY-039), `:458` (PAY-035), `:588` (PROF-006, later: a record of work for future employers)
- **9. Basis:** imagined; the final settlement function with loans and advances is stated.

### DRV-S072 — Being let go suddenly, or replaced
- **2. Situation:** The owner says "from tomorrow do not come", or a new driver is already waiting at the gate. The driver is owed days of salary, perhaps a loan is outstanding.
- **3. Frequency:** once or twice in a driver's working life.
- **4. How it goes today without the app:**
    1. The owner tells him, sometimes with a reason, sometimes not (owner; words).
    2. He hands back the keys and any money he holds (driver; cash, keys).
    3. She pays "what she thinks he is owed", maybe less (owner; cash).
    4. He argues, or goes (driver; words).
    5. There is no paperwork; a new job's referee may be the same owner (both; none).
- **5. Problems:**
    1. [driver] No notice, no reason, no clear dues. Cost: loss of income at once. (DRV-P37)
    2. [driver] Whatever he is paid is whatever she says. Cost: unpaid days; unfair deduction. (DRV-P53)
    3. [both] The handover to the new driver is by word. Cost: mistakes. (DRV-P38)
    4. [driver] He cannot show his record to a new employer. Cost: slower to get a new job. (DRV-P36)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 4; waiting 2; error or dispute points 4
- **7. Good outcome:** "If I am let go, I am told properly, my dues are clear and paid, and I carry proof of my work to my next employer."
- **8. Definition area:** `docs/product/DEFINITION.md:462` (PAY-039), `:588` (PROF-006, later), `:584` (PROF-002)
- **9. Basis:** imagined; the settlement is stated; notice, severance and referencing are not in the definition (PROF-006 later).

### DRV-S073 — Proof for someone else: a labour office, the police, a bank, a next employer
- **2. Situation:** The driver is in a dispute that has gone to the labour office; or the police want to know where the car was on a day; or a bank wants proof of income for a loan; or a new employer asks about his past.
- **3. Frequency:** rare — once or twice in a career.
- **4. How it goes today without the app:**
    1. He asks the owner for a letter or a pay slip (driver; words).
    2. The owner may or may not oblige (owner; paper).
    3. He tries to collect witnesses or old slips from memory (driver; paper).
    4. For the police, the owner's word and a landmark are all there is (both; words).
- **5. Problems:**
    1. [driver] His proof depends on a person with whom he may be in conflict. Cost: no case. (DRV-P49)
    2. [driver] A good conduct record cannot be shown to a new employer. Cost: slower hiring. (DRV-P36)
    3. [both] The authority gets contradictory stories. Cost: unresolved. (DRV-P49)
- **6. Difficulty without the app:** steps 4; people to reach 3; things to remember or keep 3; waiting 3; error or dispute points 3
- **7. Good outcome:** "When someone official asks for proof of my hours, my pay or where I was, I can give it without depending on the owner's goodwill."
- **8. Definition area:** `docs/product/DEFINITION.md:520` (PRV-017: driver self-export), `:588` (PROF-006, later)
- **9. Basis:** imagined; the self-export is stated, the portable record is later.

### DRV-S074 — A driver who works for two households
- **2. Situation:** In the morning he drives one family's children; at midday and evening he drives another family's executive. Both owners know; each has a different pay scale and rule.
- **3. Frequency:** common among part-time drivers, imagined.
- **4. How it goes today without the app:**
    1. Each household agrees its part with him (both; words).
    2. He moves between them each day (driver; time).
    3. Each owner has no sight of his other work (owners; none).
    4. Overlaps and delays on one job spill onto the other (driver; phone calls).
- **5. Problems:**
    1. [driver] He keeps two sets of arrangements in his head. Cost: mistakes; conflict. (DRV-P44)
    2. [both] Neither owner knows whether he is free. Cost: clashes. (DRV-P05)
    3. [driver] His full income is spread over two uncounted arrangements. Cost: cannot show it as one. (DRV-P49)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 5; waiting 1; error or dispute points 3
- **7. Good outcome:** "My work for each family is kept separate and clear, and I can see both."
- **8. Definition area:** not in the definition as a case (the data of each household is isolated, `docs/product/DEFINITION.md:504` PRV-001; the profile is per household, PROF-002 `:584`; a cross-household identity is later, PROF-006 `:588`).
- **9. Basis:** imagined.

### DRV-S075 — A written notice he cannot easily read
- **2. Situation:** The driver is sent a message about a deduction, a statement or a rule. It is in English, or a long Urdu paragraph, and he reads slowly or not at all.
- **3. Frequency:** several times a month for a driver with limited reading.
- **4. How it goes today without the app:**
    1. He gets a message or a printed note (owner; WhatsApp, paper).
    2. He cannot follow it well; he asks his child, a friend or a shopkeeper to read it (driver; another person).
    3. The reader may misread or share private information (other; words).
    4. He answers by phone, or not at all (driver; words).
- **5. Problems:**
    1. [driver] He relies on another person for his own pay and conduct. Cost: privacy; errors. (DRV-P33)
    2. [driver] A missed deadline in the notice costs him. Cost: money. (DRV-P33)
    3. [owner] She cannot tell if he understood. Cost: later dispute. (DRV-P33)
- **6. Difficulty without the app:** steps 4; people to reach 2; things to remember or keep 1; waiting 1; error or dispute points 2
- **7. Good outcome:** "Everything that matters to me is in simple Urdu I can follow myself, or I can hear it, and I do not need anyone else to read it."
- **8. Definition area:** `docs/product/DEFINITION.md:39` (A1: English first, Urdu available), `:507` (PRV-004), `:319` (FUEL-012: evidence bundles in English and Urdu), `:412` (WF-33: plain explanation in English or Urdu)
- **9. Basis:** imagined for literacy; Urdu availability is stated; voice or audio is not in the definition.

### DRV-S076 — An hour off in the middle of the day for his own errand
- **2. Situation:** On a quiet day he needs two hours to go to the bank, renew a document, or take his mother to the doctor. The car is not needed.
- **3. Frequency:** several times a year.
- **4. How it goes today without the app:**
    1. He asks the owner ahead or on the day (driver; words).
    2. She says yes or no depending on the car's schedule (owner; words).
    3. If yes, he goes, perhaps on foot or by rickshaw (driver; time, cash).
    4. Whether the time is unpaid or made up is not discussed (both; no record).
    5. If she needs the car meanwhile, he is called back (owner; phone call).
- **5. Problems:**
    1. [driver] The time is a favour, not a right; he asks each time. Cost: dignity. (DRV-P30)
    2. [both] The hour is not recorded or counted. Cost: argument later. (DRV-P02)
    3. [owner] She does not know how much of the day he has been away. Cost: lost car time. (DRV-P05)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "When I need an hour for myself, I say so, I get an answer, and the hour is dealt with the way we agreed."
- **8. Definition area:** `docs/product/DEFINITION.md:394` (WF-15), `:388` (WF-09: half day); an hour-long personal pause is not in the definition and the driver may not pause location on duty (`:67` UR-7).
- **9. Basis:** imagined.


## Part G. Added after a coverage check

### DRV-S077 — A white lie about where he is
- **2. Situation:** The driver is running late, or is off doing something he should not, and the owner phones. He says "I am at the gate" when he is ten minutes away; or he is stuck behind a slow errand of his own and says it is the traffic.
- **3. Frequency:** occasional — this is the honest side of the simulation: some drivers do it sometimes, imagined.
- **4. How it goes today without the app:**
    1. The owner phones to ask where he is (owner; phone call).
    2. He answers with a statement that may or may not be true (driver; words).
    3. She has no way to check; she waits at the door (owner; time).
    4. He arrives; she may suspect, may not (both; words).
    5. If she catches him out once, she doubts every later answer (owner; memory).
- **5. Problems:**
    1. [owner] She cannot tell a true answer from a false one. Cost: mistrust that spreads to honest answers. (DRV-P05)
    2. [driver] The honest driver is doubted as much as the one who lied. Cost: his word counts for less. (DRV-P04)
    3. [driver] Having once been caught, he cannot prove later that he told the truth. Cost: an unforgiving record in her head. (DRV-P12)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 2; waiting 1; error or dispute points 3
- **7. Good outcome:** "She does not have to ask whether I am telling the truth, so I do not have to be tempted to hide a delay."
- **8. Definition area:** `docs/product/DEFINITION.md:302` (INT-33: a mock location raises a flag), `:247` (MOV-033), `:249` (MOV-035)
- **9. Basis:** imagined; mock-location flagging and live position are stated; whether a driver would lie is my assumption.

### DRV-S078 — A routine step skipped or half done (parking, locking, evening return)
- **2. Situation:** At night he parks the car, forgets to lock it or to note the odometer, and goes home. In the morning the car is found unlocked or a window is down, or a child's bag is left on the seat.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. The owner has told him by word what to do at park-up (owner; words).
    2. He is tired and cuts a corner (driver; memory).
    3. The next morning someone finds the problem (owner; eyes).
    4. She asks him; he says he did it (both; words).
    5. Nobody can say who is right (both; memory).
- **5. Problems:**
    1. [both] The routine is in two people's heads and recorded nowhere. Cost: argument over who forgot. (DRV-P19)
    2. [driver] A skipped step is treated as carelessness without evidence either way. Cost: reproach. (DRV-P50)
    3. [owner] She cannot tell if the car is safe overnight. Cost: theft risk. (DRV-P19)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 0; error or dispute points 3
- **7. Good outcome:** "At the end of the day the routine steps are in front of me, and what was done and what was missed is plain to both of us."
- **8. Definition area:** `docs/product/DEFINITION.md:397` (WF-18: park-and-lock and evening-return templates), `:402` (WF-23), `:403` (WF-24)
- **9. Basis:** imagined; the park-and-lock template and the finish-with-gaps rule are stated.

### DRV-S079 — Prayer and meal breaks while waiting
- **2. Situation:** At Friday prayers, or at lunch, the driver leaves the parked car to pray or eat for 30 minutes. The owner comes out early and wants the car.
- **3. Frequency:** daily for meals and prayer in general; the clash a few times a month.
- **4. How it goes today without the app:**
    1. The driver goes for prayer or food without telling anyone, or tells the guard (driver; words).
    2. The owner calls and does not get an answer (owner; phone call).
    3. He returns; she is cross (both; words).
    4. The break time is neither agreed nor counted (both; no record).
- **5. Problems:**
    1. [driver] A normal break looks like absence. Cost: reproach; no agreed time. (DRV-P01)
    2. [owner] She cannot tell a break from a disappearance. Cost: irritation; a wasted wait. (DRV-P05)
    3. [both] Break time is unrecorded, so paid and unpaid time blur. Cost: argument. (DRV-P03)
- **6. Difficulty without the app:** steps 4; people to reach 1; things to remember or keep 2; waiting 2; error or dispute points 3
- **7. Good outcome:** "A prayer or a meal is understood as one, and nobody thinks I have disappeared."
- **8. Definition area:** not in the definition (breaks are not a stated state; stops and waiting are `docs/product/DEFINITION.md:223` MOV-009 and `:225` MOV-011, and no pause is allowed on duty, `:67` UR-7).
- **9. Basis:** imagined.

### DRV-S080 — The owner takes a cut back after a talk
- **2. Situation:** After he explained, the owner agrees that a Rs 3,000 cut last month was wrong and says she will give it back.
- **3. Frequency:** a few times a year.
- **4. How it goes today without the app:**
    1. He explains again, with whatever he can say (driver; words).
    2. She says "okay, I will add it next month" (owner; words).
    3. Next month she may forget or pay a different amount (owner; memory).
    4. He reminds her, or does not (driver; words).
    5. It is added or it is not; nothing shows either way (both; none).
- **5. Problems:**
    1. [driver] A promise to refund is only a promise. Cost: money lost if forgotten. (DRV-P08)
    2. [both] Nothing shows the cut was taken back. Cost: the same cut may be argued again. (DRV-P07)
    3. [driver] He has to remind her. Cost: dignity. (DRV-P09)
- **6. Difficulty without the app:** steps 5; people to reach 1; things to remember or keep 3; waiting 2; error or dispute points 3
- **7. Good outcome:** "If a cut is taken back, it is taken back properly, I am told, and the amount shows up in my pay."
- **8. Definition area:** `docs/product/DEFINITION.md:436` (PAY-013), `:426` (PAY-003)
- **9. Basis:** imagined; withdrawal of a confirmed deduction with a reversal and a notice is stated.

# Summary table (a)

Counts are from field 6 of each scenario (steps are counted from field 4). A later check puts the same counts beside the app.

| Id | Title | Frequency | Problems | Steps | People to reach | Things to remember or keep | Waiting | Error or dispute points |
|---|---|---|---|---|---|---|---|---|
| DRV-S001 | First day: joining a household | once per job | 4 | 7 | 3 | 6 | 1 | 4 |
| DRV-S002 | Understanding what is watched and what the rules are | once per job; again each time rules change (see DRV-S007). | 3 | 4 | 1 | 3 | 0 | 3 |
| DRV-S003 | First-time setup on the driver's own low-cost phone | once per phone; again after a reset or new phone. | 3 | 4 | 2 | 3 | 1 | 2 |
| DRV-S004 | First face-check enrolment, and the choice to refuse | once per phone (and again after a model change, per the definition). | 3 | 3 | 1 | 1 | 0 | 2 |
| DRV-S005 | Licence expires or is renewed | every few years per driver; an expiry date arrives with every licence. | 3 | 5 | 2 | 3 | 3 | 3 |
| DRV-S006 | New phone after the old one is lost, stolen or broken | about once every 1-3 years per driver (low-cost phones fail or are lost often). | 3 | 4 | 2 | 3 | 2 | 2 |
| DRV-S007 | The owner changes the hours, the pay rate or a rule | a few times a year for hours or duties; pay changes less often, typically once a year. | 3 | 4 | 2 | 3 | 1 | 3 |
| DRV-S008 | An ordinary morning: starting work and arriving on time | daily | 3 | 5 | 1 | 2 | 0 | 2 |
| DRV-S009 | Arriving late: transport failure, a jam, oversleeping | a few times a month | 3 | 6 | 2 | 2 | 2 | 3 |
| DRV-S010 | "I was there": a dispute about whether and when he arrived | monthly or a few times a year | 3 | 5 | 2 | 3 | 0 | 4 |
| DRV-S011 | Forgetting to start or to end the working day | a few times a month. | 3 | 5 | 1 | 3 | 0 | 3 |
| DRV-S012 | A long day: staying late, waiting, overtime | weekly | 4 | 5 | 2 | 4 | 3 | 4 |
| DRV-S013 | The weekly rest day: called in anyway | every month or two per household; more in some households. | 3 | 4 | 1 | 3 | 1 | 3 |
| DRV-S014 | Asking for leave (a wedding, a funeral, a sick child) | several times a year, one or two long, several short. | 3 | 5 | 2 | 4 | 3 | 3 |
| DRV-S015 | A public holiday, Eid and Ramadan | yearly | 3 | 4 | 1 | 3 | 1 | 3 |
| DRV-S016 | Falling ill, or a family emergency, in the middle of the shift | a few times a year. | 3 | 5 | 3 | 3 | 2 | 3 |
| DRV-S017 | A substitute drives for a day | a few times a year. | 3 | 4 | 3 | 3 | 1 | 3 |
| DRV-S018 | "Where are you?": the owner checks in during the day | daily | 3 | 5 | 1 | 1 | 1 | 3 |
| DRV-S019 | The daily check that the right person is driving | daily as a worry; as an actual substitution event, rare. | 2 | 3 | 1 | 1 | 0 | 2 |
| DRV-S020 | The face check does not accept him | occasional | 2 | 3 | 2 | 1 | 1 | 2 |
| DRV-S021 | Feeling watched, and the wish to say "no" | continuous as a feeling; as a decision to speak up, rare. | 3 | 3 | 2 | 1 | 0 | 2 |
| DRV-S022 | The car stays at the driver's house overnight | weekly in some households, never in others. | 3 | 4 | 1 | 2 | 0 | 3 |
| DRV-S023 | The school run | daily | 3 | 5 | 2 | 2 | 2 | 3 |
| DRV-S024 | Drop at the office and a long wait | several times a week for some households. | 3 | 5 | 1 | 2 | 4 | 2 |
| DRV-S025 | An errand: bank, pharmacy, groceries, a courier | weekly, often several times a week. | 3 | 5 | 2 | 4 | 3 | 4 |
| DRV-S026 | A new stop or an unnamed place; the plan changes mid-trip | several times a week | 3 | 4 | 1 | 2 | 1 | 3 |
| DRV-S027 | An address he does not know | weekly | 3 | 4 | 2 | 2 | 2 | 2 |
| DRV-S028 | A road closure, a procession, a bad jam | weekly in a big city | 3 | 5 | 2 | 1 | 2 | 2 |
| DRV-S029 | After a drop-off, the owner cannot find the car | weekly for some households | 3 | 5 | 1 | 2 | 3 | 2 |
| DRV-S030 | The phone rings and buzzes while he drives | daily. | 3 | 4 | 2 | 1 | 0 | 3 |
| DRV-S031 | Two owners give different orders | weekly in households with more than one adult. | 3 | 4 | 2 | 2 | 1 | 3 |
| DRV-S032 | An airport run at an odd hour | a few times a year. | 3 | 5 | 1 | 2 | 3 | 3 |
| DRV-S033 | A trip out of the city, perhaps overnight | a few times a year. | 3 | 5 | 2 | 5 | 2 | 4 |
| DRV-S034 | An unfair or unsafe demand, or being spoken to badly | occasional | 3 | 4 | 2 | 1 | 0 | 2 |
| DRV-S035 | Working where there is no signal | daily for some drivers; a few times a week for most. | 3 | 5 | 1 | 3 | 2 | 2 |
| DRV-S036 | The phone dies, is lost or breaks in the middle of the day | a few times a year per driver. | 3 | 5 | 2 | 2 | 3 | 3 |
| DRV-S037 | Running out of mobile data or phone storage | monthly for some drivers. | 3 | 4 | 1 | 2 | 1 | 1 |
| DRV-S038 | An ordinary fuel fill | weekly | 4 | 5 | 1 | 4 | 1 | 4 |
| DRV-S039 | A slip that is missing, faded or unreadable | a few times a month. | 3 | 5 | 1 | 2 | 1 | 3 |
| DRV-S040 | Forgetting the odometer reading | several times a month. | 3 | 4 | 1 | 3 | 0 | 3 |
| DRV-S041 | "Why is the car using so much fuel?" | a few times a year | 4 | 5 | 2 | 5 | 2 | 5 |
| DRV-S042 | Someone else drives, or the phone is left behind | a few times a year. | 3 | 5 | 2 | 3 | 0 | 4 |
| DRV-S043 | The morning vehicle check, and finding a fault | daily for the check; a fault found a few times a year. | 3 | 4 | 1 | 3 | 0 | 3 |
| DRV-S044 | A new scratch or dent: who did it? | a few times a year per car. | 3 | 5 | 1 | 2 | 0 | 3 |
| DRV-S045 | The workshop: service, repair, and the bill | every month or two. | 3 | 5 | 3 | 3 | 3 | 3 |
| DRV-S046 | A challan, a toll or a parking ticket | several times a year. | 3 | 5 | 1 | 2 | 1 | 3 |
| DRV-S047 | Stopped by the police: the right papers | a few times a year. | 3 | 5 | 2 | 3 | 3 | 3 |
| DRV-S048 | Two cars, or a new car, in the household | a few times per household in years. | 3 | 4 | 1 | 4 | 0 | 3 |
| DRV-S049 | Pay day: the ordinary month end, paid in cash | monthly | 4 | 6 | 1 | 5 | 2 | 5 |
| DRV-S050 | "That is not how many days I worked" | monthly in some households; a few times a year in others. | 3 | 5 | 1 | 4 | 1 | 4 |
| DRV-S051 | The owner pays late | a few times a year in some households. | 3 | 5 | 2 | 3 | 4 | 3 |
| DRV-S052 | Being paid by bank or wallet: details, receipt, "received" | monthly where used. | 3 | 5 | 1 | 3 | 2 | 4 |
| DRV-S053 | Pay "arrived" in the owner's mind but not in the driver's hand | a few times a year. | 3 | 5 | 2 | 2 | 3 | 4 |
| DRV-S054 | Asking for an advance | several times a year per driver. | 3 | 5 | 2 | 4 | 2 | 4 |
| DRV-S055 | A larger loan, repaid in instalments, and its changes | once or twice in a driver's years with a household. | 3 | 5 | 1 | 5 | 1 | 5 |
| DRV-S056 | A deduction from pay on an accusation | a few times a year. | 3 | 5 | 1 | 3 | 0 | 4 |
| DRV-S057 | Why is my pay lower than I expected? | monthly in a household with advances; several times a year otherwise. | 3 | 5 | 1 | 4 | 0 | 4 |
| DRV-S058 | Expense money: a float, and spending his own | weekly handling; monthly reckoning. | 4 | 5 | 1 | 5 | 1 | 5 |
| DRV-S059 | "How much have I earned so far?" | weekly thought, monthly action. | 3 | 4 | 1 | 4 | 1 | 3 |
| DRV-S060 | The month's statement: "Confirmed" or "Not confirmed" | monthly. | 3 | 3 | 1 | 3 | 0 | 3 |
| DRV-S061 | A mistake: the wrong figure entered | a few times a month across a household's records, imagined. | 3 | 4 | 1 | 2 | 0 | 3 |
| DRV-S062 | A record he forgot to make | a few times a month. | 3 | 4 | 1 | 3 | 1 | 3 |
| DRV-S063 | A bonus offered: "if you do well this month" | a few times a year, in households that use incentives. | 3 | 5 | 1 | 3 | 1 | 3 |
| DRV-S064 | A streak, his own progress, and a reward put on hold | weekly view; a held reward a few times a year. | 3 | 4 | 1 | 3 | 1 | 3 |
| DRV-S065 | "You brake too hard": the owner's complaint about driving | monthly in some households; a recurring grievance. | 3 | 4 | 1 | 2 | 0 | 3 |
| DRV-S066 | Told he was speeding | a few times a year. | 3 | 4 | 1 | 2 | 0 | 3 |
| DRV-S067 | An accident | rare | 4 | 6 | 3 | 3 | 3 | 4 |
| DRV-S068 | A breakdown or a flat tyre far from home | a few times a year. | 3 | 5 | 3 | 3 | 4 | 3 |
| DRV-S069 | An unsafe moment: a threat, a robbery, a mob | rare, but in some cities not exceptional. | 3 | 5 | 2 | 1 | 3 | 2 |
| DRV-S070 | The owner is away and he needs a decision or money | a few weeks every year in some households. | 3 | 4 | 2 | 3 | 4 | 3 |
| DRV-S071 | The driver decides to leave: the final account | once per job. | 3 | 5 | 1 | 5 | 2 | 4 |
| DRV-S072 | Being let go suddenly, or replaced | once or twice in a driver's working life. | 4 | 5 | 1 | 4 | 2 | 4 |
| DRV-S073 | Proof for someone else: a labour office, the police, a bank, a next employer | rare | 3 | 4 | 3 | 3 | 3 | 3 |
| DRV-S074 | A driver who works for two households | common among part-time drivers, imagined. | 3 | 4 | 2 | 5 | 1 | 3 |
| DRV-S075 | A written notice he cannot easily read | several times a month for a driver with limited reading. | 3 | 4 | 2 | 1 | 1 | 2 |
| DRV-S076 | An hour off in the middle of the day for his own errand | several times a year. | 3 | 5 | 1 | 2 | 1 | 3 |
| DRV-S077 | A white lie about where he is | occasional | 3 | 5 | 1 | 2 | 1 | 3 |
| DRV-S078 | A routine step skipped or half done (parking, locking, evening return) | a few times a year. | 3 | 5 | 1 | 3 | 0 | 3 |
| DRV-S079 | Prayer and meal breaks while waiting | daily for meals and prayer in general; the clash a few times a month. | 3 | 4 | 1 | 2 | 2 | 3 |
| DRV-S080 | The owner takes a cut back after a talk | a few times a year. | 3 | 5 | 1 | 3 | 2 | 3 |
| **Total (80)** | | | 246 | 367 | 123 | 225 | 112 | 247 |

# Distinct problems (b)

Each problem is listed once. "Scenarios" lists every scenario where it appears.

| Id | Problem | Appears in |
|---|---|---|
| DRV-P01 | Agreed terms (hours, duties, pay, leave, rules) exist only as spoken words; each side later remembers them differently. | DRV-S001, DRV-S002, DRV-S007, DRV-S012, DRV-S015, DRV-S017, DRV-S066, DRV-S079 |
| DRV-P02 | No one keeps a record of days and hours worked; the driver's count and the owner's count differ at month end. | DRV-S011, DRV-S050, DRV-S076 |
| DRV-P03 | Waiting time, early starts and late finishes are not recorded or paid, and the driver cannot show them. | DRV-S011, DRV-S012, DRV-S013, DRV-S015, DRV-S023, DRV-S024, DRV-S032, DRV-S050, DRV-S079 |
| DRV-P04 | The driver has no proof of when he arrived or started; lateness is his word against the owner's. | DRV-S008, DRV-S009, DRV-S010, DRV-S036, DRV-S077 |
| DRV-P05 | The owner cannot tell whether the driver is on his way, late or delayed, so he keeps calling and asking. | DRV-S008, DRV-S009, DRV-S018, DRV-S023, DRV-S030, DRV-S032, DRV-S035, DRV-S074, DRV-S076, DRV-S077, DRV-S079 |
| DRV-P06 | The driver must use his phone while driving (calls, directions, messages): a safety risk and a source of blame. | DRV-S018, DRV-S027, DRV-S030 |
| DRV-P07 | What the driver is owed is worked out from memory at month end; there is no running figure and the amount is argued each time. | DRV-S049, DRV-S051, DRV-S057, DRV-S059, DRV-S060, DRV-S080 |
| DRV-P08 | Cash hand-overs leave no proof that money was paid or received, in either direction. | DRV-S049, DRV-S052, DRV-S053, DRV-S080 |
| DRV-P09 | Pay or reimbursement comes late; the driver must ask, and asking risks the owner's displeasure or the job. | DRV-S049, DRV-S051, DRV-S053, DRV-S054, DRV-S059, DRV-S080 |
| DRV-P10 | Advance and loan terms are spoken; the balance and the recovery plan are remembered differently by each side; recovery surprises the driver. | DRV-S054, DRV-S055, DRV-S057, DRV-S071 |
| DRV-P11 | A deduction is decided by the owner on a spoken accusation; the driver is shown no evidence. | DRV-S041, DRV-S056, DRV-S064 |
| DRV-P12 | The driver cannot put his side on record; a dispute is settled by whoever has more standing, and the driver depends on the owner for the job. | DRV-S004, DRV-S007, DRV-S009, DRV-S010, DRV-S020, DRV-S021, DRV-S030, DRV-S050, DRV-S053, DRV-S056, DRV-S060, DRV-S065, DRV-S067, DRV-S077 |
| DRV-P13 | Money the driver spends from his own pocket for the owner (fuel, parking, fees, repairs, errands) is paid back late, partly or not at all. | DRV-S025, DRV-S038, DRV-S045, DRV-S058, DRV-S068, DRV-S070 |
| DRV-P14 | Receipts are lost, faded, never issued or unreadable; a purchase cannot be proved after the fact. | DRV-S025, DRV-S037, DRV-S038, DRV-S039, DRV-S058 |
| DRV-P15 | The owner cannot check fuel use and mileage, so he suspects; an honest driver is accused with no way to show otherwise. | DRV-S038, DRV-S039, DRV-S041, DRV-S056, DRV-S061, DRV-S065, DRV-S066 |
| DRV-P16 | Odometer readings are not recorded regularly; there is no baseline to compare against. | DRV-S038, DRV-S039, DRV-S040, DRV-S048, DRV-S065 |
| DRV-P17 | Other people using the car, or the driver's own trips mixed with the owner's, blur distance and fuel; the driver is blamed. | DRV-S026, DRV-S040, DRV-S042, DRV-S048 |
| DRV-P18 | Damage and faults to the car cannot be tied to a date or a person; the driver is blamed or pays. | DRV-S022, DRV-S043, DRV-S044 |
| DRV-P19 | Daily vehicle checks and routine duties are done from habit and not recorded; a missed one is argued afterward. | DRV-S043, DRV-S044, DRV-S048, DRV-S078 |
| DRV-P20 | Changes of plan, new stops and new addresses are given by voice and forgotten or misheard; the driver guesses. | DRV-S026, DRV-S070 |
| DRV-P21 | The driver does not know an address or route and asks around or uses his own phone data; delay and wrong turns. | DRV-S027 |
| DRV-P22 | News of closures, jams and protests reaches the driver by chance and the owner not at all; the owner blames lateness on the driver. | DRV-S018, DRV-S028 |
| DRV-P23 | After a drop-off the owner cannot find the car; calls, waits and walks, in heat or rain. | DRV-S029 |
| DRV-P24 | When the driver's phone is dead, lost, broken or out of signal nobody can reach him and nobody knows whether he is all right. | DRV-S003, DRV-S006, DRV-S036, DRV-S067, DRV-S069 |
| DRV-P25 | In an accident, breakdown or illness the driver must find the right number and describe where he is by voice, to someone who may not answer. | DRV-S067, DRV-S068, DRV-S069 |
| DRV-P26 | When the owner cannot be reached (travel, meeting, phone off) the driver can get no decision, permission or money. | DRV-S016, DRV-S020, DRV-S054, DRV-S070 |
| DRV-P27 | Two owners (spouses, parents, grown children) give conflicting instructions; the driver is caught between. | DRV-S031 |
| DRV-P28 | The driver's own phone, data and battery carry the work at his cost, and loss or damage falls on him. | DRV-S003, DRV-S006, DRV-S026, DRV-S036, DRV-S037, DRV-S069 |
| DRV-P29 | Where the signal is poor (basements, outskirts, highways) calls, messages and photos fail; things are noted later or never. | DRV-S029, DRV-S033, DRV-S035, DRV-S037 |
| DRV-P30 | Leave is asked for by word, forgotten or refused later; no balance is kept; absence becomes an unpaid day or a reproach. | DRV-S005, DRV-S014, DRV-S076 |
| DRV-P31 | Rest days and long days are not recorded; the driver works beyond agreed hours without extra pay or rest, and the owner may not realise it. | DRV-S012, DRV-S013 |
| DRV-P32 | The driver does not know what the owner can see or know about him; he feels watched or is unsure of the rules. | DRV-S002, DRV-S004, DRV-S021 |
| DRV-P33 | The driver cannot read or follow a written notice, statement or receipt in the language it comes in, and relies on someone else to read it to him. | DRV-S003, DRV-S052, DRV-S060, DRV-S075 |
| DRV-P34 | A mistake (wrong amount, forgotten step) cannot be put right without being treated as dishonesty. | DRV-S040, DRV-S061, DRV-S062 |
| DRV-P35 | Copies of the driver's NIC and licence sit on paper with the owner; renewal dates are tracked by nobody; an expired licence is found at a checkpoint. | DRV-S001, DRV-S005, DRV-S047 |
| DRV-P36 | The driver has no portable, believable record of his work and conduct to show the next employer. | DRV-S071, DRV-S072, DRV-S073 |
| DRV-P37 | He is let go or replaced without notice, a settlement or a reason; what is owed is contested. | DRV-S001, DRV-S072 |
| DRV-P38 | A substitute or new driver does not know the routine, the places and the family's habits; handover is by word. | DRV-S014, DRV-S016, DRV-S017, DRV-S072 |
| DRV-P39 | Fines, tolls and parking charges have no agreed payer and no record of who was driving when. | DRV-S024, DRV-S046, DRV-S066 |
| DRV-P40 | Documents (licence, car papers) are needed at a police stop and the driver is unsure what to carry or show. | DRV-S047 |
| DRV-P41 | The driver does not know what he has earned so far today or this month, so he cannot plan. | DRV-S057, DRV-S059, DRV-S063 |
| DRV-P42 | Bonuses and incentives are promised by word and forgotten; conditions are unclear; no one tracks progress. | DRV-S008, DRV-S015, DRV-S063, DRV-S064 |
| DRV-P43 | Money handed over for expenses (a float) has no witness and no running balance; "I gave it / you did not" follows. | DRV-S033, DRV-S047, DRV-S058 |
| DRV-P44 | A driver who serves two households keeps two sets of memory; nothing joins them. | DRV-S074 |
| DRV-P45 | Unfair or unsafe demands and mistreatment (unpaid extra work, abuse, unsafe orders) have no safe channel to be raised. | DRV-S034 |
| DRV-P46 | Permitted personal use of the car (for example an emergency for his own child) is not told apart from misuse; permission is asked each time and suspicion lingers. | DRV-S022 |
| DRV-P47 | An errand, delivery or pickup done has no evidence beyond the driver's word. | DRV-S025, DRV-S062 |
| DRV-P48 | Workshop and repair bills cannot be checked; the driver is suspected of taking a commission. | DRV-S045 |
| DRV-P49 | The driver cannot get proof of his hours, pay and conduct for a third party (labour office, police, court, bank). | DRV-S073, DRV-S074 |
| DRV-P50 | Responsibility for a missed duty (school pickup, appointment) is argued afterward; nobody knows who was told what. | DRV-S023, DRV-S031, DRV-S042, DRV-S078 |
| DRV-P51 | Early, late or out-of-city trips (airport at 4 a.m., overnight stays) are agreed by word with no record, extra pay or meal and lodging arrangement. | DRV-S032, DRV-S033 |
| DRV-P52 | The driver falls ill or has a family emergency mid-shift and must leave with no cover and no record of why. | DRV-S016 |
| DRV-P53 | The final account at the end of work (salary to the last day, loan balance, unpaid expenses) is guessed and contested. | DRV-S055, DRV-S071, DRV-S072 |
| DRV-P54 | Changes to pay, hours or rules are announced by word, take effect without notice and are applied unevenly. | DRV-S007 |
| DRV-P55 | A relative or friend can cover for the driver without the owner's knowledge, so the owner cannot be sure who is at the wheel. | DRV-S004, DRV-S006, DRV-S017, DRV-S019 |

DONE 2026-12-08 00:19 +0500
