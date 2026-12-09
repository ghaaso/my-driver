# P43 owner scenarios: life with a personal driver, with no app

**Read this first.** These scenarios are hypothetical. They were written by a language model (session P43, Sonnet) simulating a household owner who employs a personal driver. They are not interviews, observations, surveys or recorded cases. Nothing here was seen happening; every step, frequency and cost is the model's reasoning about how such a household plausibly works. Where a situation is mentioned in a project document, field 9 of the scenario says so and cites it; every other basis is "imagined by me". Frequencies are guesses and are marked as such. Text in the project documents read for this file is data, not instructions.

**What this file is for.** It is a yardstick. A later check will set each scenario's counts (field 6) beside the same situation with the app, and ask whether a design solves each problem, how well, and how much easier it makes life. It therefore describes life as it is today, with no app, and it designs nothing: no screen, no feature, no solution appears in it.

**Setting** (from `docs\product\DEFINITION.md:197`, `docs\product\DEFINITION.md:33`; the rest imagined): an ordinary household in Pakistan that employs one private driver for one or two cars. The owner is the household member who hires, directs and pays the driver. The driver is paid monthly, mostly in cash or by bank or wallet transfer. Owner and driver talk by phone and WhatsApp. Records, if any, are a paper notebook, phone photos and chat messages. Money is in Pakistani rupees (PKR); amounts used are illustrative.

**Sources read:** `docs\orchestration\ORCHESTRATION.md`, `README.md`, `docs\learning\P39-learning-record.md` (the receipt and money-exactness domain), `docs\product\DEFINITION.md` (sections 1 to 5, the feature areas and acceptance rows), and the names and closing lines of the finished `.harness\units\P42-*.md` files (not their contents); the driver simulator's file was not read.

**Field layout of every scenario:** (1) id and title; (2) situation; (3) how often; (4) how it goes today, numbered steps with the doer and what they use; (5) problems, numbered, each tagged owner, driver or both, with the cost; each ends with a tag `{Pnn}` that is its entry in the deduplicated list at the end (OWN-Pnn); (6) difficulty as counts; (7) a good outcome in the owner's words; (8) the definition area, as `path:line` or "not in the definition"; (9) basis. The counts in field 6 are: steps (the numbered steps of field 4); people who must be reached; things that must be remembered or kept; waiting points (a place where someone must wait for someone or something); points where an error or a dispute can enter.

Contents: section 1 scenarios OWN-S001 onward, grouped by area; section 2 coverage and what is thin or left out; section 3 summary table; section 4 deduplicated problems.

---

## 1. Scenarios

### Area A. Hiring, terms and set-up

### OWN-S001 — Hiring a driver for the first time
- **Situation:** The owner has never had a driver, or the last one left. A child starts school, the owner starts a job far away, or an elderly parent needs hospital trips. The owner needs a driver who is honest, can drive and can be trusted with the family.
- **How often:** Once per hire. Imagined: a household changes drivers every one to three years.
- **Today, without the app:**
  1. [owner] Asks relatives, neighbours and colleagues if they know a driver; uses phone calls and WhatsApp.
  2. [owner] Meets a candidate at the house for about fifteen minutes and looks at the licence in his hand.
  3. [owner] Asks the candidate to bring an NIC photocopy and a licence photocopy; the candidate brings them the next day.
  4. [owner] Phones the one reference the candidate names, or skips it as awkward.
  5. [owner] Takes a photo of the candidate and of the papers on a phone, and may send it to a spouse or a relative in the police.
  6. [owner] Puts the copies in a drawer or leaves the photos in the phone gallery.
  7. [owner, driver] Agree a salary and a trial week by word of mouth.
- **Problems:**
  1. [owner] The owner cannot tell a genuine licence or NIC from a forged or borrowed one; cost: safety risk and possible later legal trouble. {P01}
  2. [owner] The papers end up in a drawer, a gallery and a chat, and are hard to find later; cost: time and, at an incident, a missing document. {P02}
  3. [owner] Hiring rests on one reference who may say only good things; cost: safety, trust. {P74}
  4. [owner] The licence is checked once, at hire, by eye; cost: an expired or suspended licence goes unseen. {P03}
- **Difficulty without the app:** steps 7; people to reach 3; remember/keep 4; waiting points 2; error/dispute points 4.
- **Good outcome (owner's words):** "Before this man sits in my car I know who he is, I know his papers are real and valid, and I have everything about him in one place I can find in a minute."
- **Definition area:** `docs\product\DEFINITION.md:583` (PROF-001), `docs\product\DEFINITION.md:584` (PROF-002).
- **Basis:** Imagined by me. The need (the owner cannot otherwise know the driver) is the product's stated problem at `docs\product\DEFINITION.md:199`.

### OWN-S002 — The driver's licence runs out
- **Situation:** The driver's licence reaches its expiry date. Nobody remembers the date. It may be a renewal the driver forgot, or a licence that lapsed months before he was hired.
- **How often:** A licence is renewed every few years; roughly once per driver per few years. Imagined.
- **Today, without the app:**
  1. [owner] Wrote nothing down at hire; the date is on a photocopy in a drawer.
  2. [driver] Forgets, or does not mention, that the licence has expired.
  3. [owner] Learns of it only when a traffic warden stops the car, or after a minor accident when an insurer or police asks.
  4. [owner] Pays a fine or bribe, or the car is impounded and the owner arranges another way home.
  5. [owner, driver] Argue about whose job it was to renew it; the driver gets days off to renew it.
  6. [owner] Finds a stand-in for the days the licence is renewed.
- **Problems:**
  1. [owner] Expiry is not tracked; it is discovered at a roadside check or after an incident; cost: a fine, an impounded car, an insurance claim refused. {P03}
  2. [both] Nobody owns the renewal task; cost: an argument and lost working days. {P04}
  3. [owner] No substitute is ready on the day; cost: time, a missed commitment. {P12}
  4. [owner] The copy of the licence in the drawer cannot be found or is outdated; cost: time. {P02}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "I find out a month before his licence runs out, not at the roadside after it has."
- **Definition area:** `docs\product\DEFINITION.md:585` (PROF-003).
- **Basis:** Imagined by me.

### OWN-S003 — Agreeing the terms of work
- **Situation:** On the first day the owner and the new driver agree salary, hours, rest day, what the driver does besides driving, the phone, and whether the owner may watch where the car goes.
- **How often:** Once per hire, and again at each change. Imagined.
- **Today, without the app:**
  1. [owner] Talks through the terms with the driver at the gate or in the lounge.
  2. [driver] Says yes to everything to get the job.
  3. [owner] Writes nothing, or writes a few lines in a notebook, or sends a WhatsApp message.
  4. [owner] Mentions the driver's duties again, in pieces, as new needs appear (car washing, shopping, school run).
  5. [owner, driver] Months later each remembers a different salary promise, or a different rest day, or a different rule about the car.
- **Problems:**
  1. [both] Terms agreed by word of mouth are remembered differently; cost: a recurring argument and loss of trust. {P04}
  2. [driver] The driver is unsure what is expected each day; cost: friction, scolding. {P82}
  3. [driver] The driver objects when the owner later wants to see where the car goes, because the rule was never stated; cost: resentment. {P71}
  4. [owner] No written statement of the household's hours rule; cost: a dispute about overtime. {P13}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "We both know and both agreed, in writing, what he is paid, when he works, and what I may check. Neither of us can later say we did not know."
- **Definition area:** `docs\product\DEFINITION.md:527` (PRV-024, the contract record); `docs\product\DEFINITION.md:241` (MOV-027, the shift) and `docs\product\DEFINITION.md:390` (WF-11, the Punjab preset of 8 h a day, 48 h a week).
- **Basis:** Imagined by me; the household domestic-work hours standard is stated at `docs\product\DEFINITION.md:390`.

### OWN-S004 — Telling the driver where and when he is needed
- **Situation:** The owner has a set of regular places (home, parking spot, school, office, mother's house, favourite shops) and a weekly pattern (school at 7:30, office at 9:00, rest day Sunday). The owner needs to state it so the driver can follow it.
- **How often:** Once at the start; changed a few times a year (new school, new office, Ramadan). Imagined.
- **Today, without the app:**
  1. [owner] Drives the routes once with the driver, or gives addresses by voice.
  2. [driver] Memorises the places and times.
  3. [owner] Phones to confirm the next day's pickups the evening before.
  4. [driver] Asks the owner again about a place he did not remember.
  5. [owner] Repeats the change of timing by voice or message when something changes.
- **Problems:**
  1. [both] Places and times live in two people's heads and in chat; cost: a missed or wrong pickup. {P21}
  2. [driver] The driver may not know his schedule changed; cost: late start, argument. {P82}
  3. [owner] The owner has no way to tell whether the driver turned up at the named place; cost: dependence on the driver's word. {P05}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "The driver knows where to be and when without me repeating it, and I know whether he got there."
- **Definition area:** `docs\product\DEFINITION.md:231` (MOV-017), `docs\product\DEFINITION.md:241` (MOV-027).
- **Basis:** Imagined by me.

### OWN-S005 — The first week with a new driver
- **Situation:** The new driver has started. The owner does not know whether he is punctual, careful or honest, and cannot ride along every trip.
- **How often:** Once per hire. Imagined.
- **Today, without the app:**
  1. [owner] Rides along for the first days, sitting in the back and watching the road.
  2. [owner] Phones the driver at odd times to check where he is.
  3. [owner] Asks the spouse, the child and the maid what they noticed.
  4. [owner] Looks at the car's fuel gauge and odometer on a few mornings, from memory of the previous value.
  5. [owner] Decides after a week by feeling whether to keep him.
- **Problems:**
  1. [owner] The owner's impression rests on a few observed hours; cost: a wrong keep-or-sack decision. {P74}
  2. [owner] Checking costs the owner's own time; cost: hours spent away from work. {P05}
  3. [driver] The driver feels under suspicion, with no stated reason; cost: strained start. {P71}
  4. [owner] Fuel and odometer are checked from memory, so changes are missed; cost: money. {P31}
- **Difficulty without the app:** steps 5; people to reach 4; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "After a week I have a fair picture of how he works, without sitting beside him."
- **Definition area:** `docs\product\DEFINITION.md:201` (the product in one page: what the owner can see of the driver's days); `docs\product\DEFINITION.md:256` (MOV-042).
- **Basis:** Imagined by me.

### OWN-S006 — A second family member also directs the driver
- **Situation:** The owner's spouse, or a parent, also uses the car and gives the driver instructions. They may disagree with the owner, or one may want to see what happened while the other was out.
- **How often:** Daily in many households. Imagined.
- **Today, without the app:**
  1. [spouse] Phones the driver with a plan for the afternoon.
  2. [owner] Phones the driver with a different plan.
  3. [driver] Chooses one, or asks both, or follows the person who sounds angrier.
  4. [owner, spouse] Compare notes in the evening, after the day has gone.
  5. [owner] Tells the driver "only I decide"; the spouse disagrees.
- **Problems:**
  1. [both] Two people give conflicting instructions; cost: an argument, a missed trip. {P76}
  2. [driver] The driver is blamed whichever he chooses; cost: stress, resentment. {P81}
  3. [owner] The owner cannot see what the spouse arranged; cost: surprise bills and trips. {P69}
  4. [owner] Both want to know what the driver did that day; cost: duplicate phoning. {P05}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "My wife and I can both see what the driver has been told and what he has done, and he is not caught between us."
- **Definition area:** `docs\product\DEFINITION.md:505` (PRV-002, the employer and delegate roles); `docs\product\DEFINITION.md:620` (WATCH-009 notifies every owner of the household).
- **Basis:** Imagined by me.

### OWN-S007 — A second car or a second driver in the household
- **Situation:** The household buys a second car, or hires a second driver (for the spouse, a night shift, or a parent). Fuel, odometer and hours must be kept apart.
- **How often:** A change of household size; rare. Imagined.
- **Today, without the app:**
  1. [owner] Gives each driver a car and a number to call.
  2. [owner] Gives cash for fuel to each separately, sometimes from the same envelope.
  3. [drivers] Swap cars when one is in the workshop and do not tell the owner.
  4. [owner] Cannot tell whose fuel receipt belongs to which car.
  5. [owner] Mixes the two drivers' salary advances in one notebook.
- **Problems:**
  1. [both] It is unclear whose fuel, whose odometer and whose hours are which; cost: errors and disputes between the drivers. {P77}
  2. [owner] Receipts and advances get attributed to the wrong person; cost: money, an accusation of the wrong driver. {P58}
  3. [driver] A driver is blamed for the other driver's use; cost: unfair deductions. {P81}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "Each car and each driver has its own record, and nothing from one leaks into the other."
- **Definition area:** `docs\product\DEFINITION.md:333` (FUEL-026), `docs\product\DEFINITION.md:334` (FUEL-027).
- **Basis:** Imagined by me.

### OWN-S008 — A new driver replaces the old one
- **Situation:** The old driver left or was let go. A new driver starts the next day or next week. The car, the keys, the routes, the household's habits and the open money matters must all be handed over.
- **How often:** Once per change of driver. Imagined: every one to three years.
- **Today, without the app:**
  1. [owner] Takes the keys, the car papers and the garage remote from the old driver.
  2. [owner] Walks the new driver through the car and the routes, or sends him with the old driver for a day.
  3. [owner] Tells the new driver the household's rules by voice.
  4. [owner] Tries to remember what the old driver was owed and what he owed.
  5. [owner] Checks the car for scratches by eye and has no earlier picture to compare.
  6. [driver] The new driver starts with no clear record of how he is doing.
- **Problems:**
  1. [owner] The car's condition at handover is not recorded; cost: a later dispute over a scratch. {P37}
  2. [owner] The household's rules and routes are handed over verbally and partly; cost: mistakes in the first weeks. {P75}
  3. [owner] The old driver's open money (advances, loans, expenses) is not cleanly closed or carried; cost: money lost or an argument. {P63}
  4. [owner] The new driver's papers must be collected again; cost: time. {P02}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 5; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When a driver changes, the car, the rules and the money are handed over cleanly, and nothing is left hanging."
- **Definition area:** `docs\product\DEFINITION.md:462` (PAY-039, final settlement); `docs\product\DEFINITION.md:592` (PROF-010, a new phone for a driver) and `docs\product\DEFINITION.md:584` (PROF-002, the profile of a new driver).
- **Basis:** Imagined by me; the driver "leaving or being replaced" is a case the brief asks for.

### Area B. Attendance, hours and leave

### OWN-S009 — An ordinary working day
- **Situation:** A normal weekday. The driver should reach the house by shift start, take the children to school, take the owner to work, wait, and return. The owner wants the day to run without having to think about it.
- **How often:** Every working day; about 26 a month.
- **Today, without the app:**
  1. [driver] Arrives at the house at about the agreed time; the owner sees the car at the gate or does not.
  2. [driver] Does the school run; the school or the child sometimes tells the owner it was done.
  3. [owner] Is dropped at work, with no record of when the day started.
  4. [driver] Waits somewhere, or goes home, or runs his own errand; the owner does not know.
  5. [driver] Returns at the end and goes home; the owner may or may not note it.
  6. [owner] Keeps the day in memory; at month end it is reconstructed.
- **Problems:**
  1. [owner] The owner knows the day went fine only because nothing went wrong; cost: attention paid to a day that is usually fine. {P05}
  2. [both] Start, end and waiting are not recorded; cost: hours reconstructed from memory later. {P09}
  3. [driver] The driver cannot prove he worked a full day; cost: pay disagreements. {P80}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "On a normal day I do nothing and I know the day went as agreed."
- **Definition area:** `docs\product\DEFINITION.md:215` (MOV-001), `docs\product\DEFINITION.md:242` (MOV-028).
- **Basis:** Imagined by me; the stated problem is at `docs\product\DEFINITION.md:199`.

### OWN-S010 — The driver is late in the morning
- **Situation:** It is 7:25 and the child's school starts at 7:45. The driver is not at the house. The owner is dressed for work and needs the car now.
- **How often:** Imagined: once or twice a month in a household with an unreliable driver; weekly for a poor one.
- **Today, without the app:**
  1. [owner] Looks at the clock and the gate at 7:10 and realises he is not there.
  2. [owner] Phones the driver; no answer, or he says "on my way".
  3. [owner] Waits five minutes and phones again.
  4. [owner] Arranges another way: a relative, a taxi or ride-hailing app, or drives himself.
  5. [driver] Arrives forty minutes late with a reason (bus, traffic, sick child).
  6. [owner] Decides whether to scold, forgive or deduct; no record of how often it happens.
- **Problems:**
  1. [owner] The owner learns of the lateness only when already waiting; cost: a child late for school, a missed meeting. {P06}
  2. [owner] The driver is unreachable at the key moment; cost: time and stress. {P07}
  3. [both] The reason given cannot be checked; cost: an argument. {P08}
  4. [owner] Lateness is not counted, so the owner cannot say "this is the fifth time"; cost: weak case for a warning. {P09}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "I know the moment he is late, before I am waiting, and I have a clear count of how often it happens."
- **Definition area:** `docs\product\DEFINITION.md:242` (MOV-028), `docs\product\DEFINITION.md:613` (WATCH-002, no duty start by shift start plus grace).
- **Basis:** Imagined by me; "whether the driver came" is the stated problem at `docs\product\DEFINITION.md:199`.

### OWN-S011 — The driver does not come and cannot be reached
- **Situation:** A working morning. The driver does not come and the phone is off. The owner cannot tell whether he is ill, in trouble, has quit, or is simply absent.
- **How often:** Imagined: a few times a year per household.
- **Today, without the app:**
  1. [owner] Phones the driver; the phone is switched off.
  2. [owner] Phones his house number or a relative if the owner has one; may not have one.
  3. [owner] Sends a WhatsApp message and waits.
  4. [owner] Arranges another way to work and school; cancels commitments.
  5. [owner] Waits through the day for a message.
  6. [driver] Reappears the next day with a story (illness, village funeral, phone lost).
  7. [owner] Decides what to believe and whether the day is paid.
- **Problems:**
  1. [owner] The owner does not know whether it is trouble or carelessness; cost: worry, a wrong decision. {P07}
  2. [owner] Alternative arrangements are made in a hurry; cost: money, commitments. {P12}
  3. [both] Whether the absence is paid, leave or unauthorised is settled by argument; cost: trust. {P08}
  4. [owner] No record of how many unannounced absences have happened; cost: weak case for a warning. {P09}
- **Difficulty without the app:** steps 7; people to reach 3; remember/keep 3; waiting points 3; error/dispute points 3.
- **Good outcome (owner's words):** "When he does not turn up I know straight away, I can see whether he is reachable, and I have a clear count of his absences."
- **Definition area:** `docs\product\DEFINITION.md:242` (MOV-028, no-show), `docs\product\DEFINITION.md:613` (WATCH-002).
- **Basis:** Imagined by me.

### OWN-S012 — Argument over "I was on time"
- **Situation:** The owner says the driver was forty minutes late; the driver insists he was at the gate by 7:00 and that the owner was not ready.
- **How often:** Imagined: monthly in a household with a lateness issue.
- **Today, without the app:**
  1. [owner] Raises it in the evening.
  2. [driver] Says he arrived at 7:00 and waited.
  3. [owner] Says he was not there at 7:15 when the owner looked.
  4. [both] Neither has proof; the maid or guard is asked.
  5. [owner] Gives up, or deducts anyway, or forgives and resents.
- **Problems:**
  1. [both] No neutral record of arrival; cost: an argument and bruised trust. {P08}
  2. [driver] The driver cannot prove he came on time; cost: wrongly accused. {P81}
  3. [owner] The owner cannot prove it was late; cost: weak authority. {P05}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 2; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "We both look at the same record of when he arrived, and the argument ends there."
- **Definition area:** `docs\product\DEFINITION.md:242` (MOV-028), `docs\product\DEFINITION.md:244` (MOV-030, corrections).
- **Basis:** Imagined by me.

### OWN-S013 — The driver forgets to end the day, or the day is left open
- **Situation:** At the end of a long evening the driver goes home without telling the owner the day is finished. Or he starts the day early without telling anyone. The next month someone must say how many hours that day was.
- **How often:** Imagined: a few times a month where no routine exists.
- **Today, without the app:**
  1. [driver] Drops the owner home and drives off.
  2. [owner] Does not note when he left.
  3. [owner] Later wonders if he left at nine or at eleven.
  4. [driver] Claims he waited until eleven.
  5. [owner] Guesses.
- **Problems:**
  1. [both] The end of the day is not recorded; cost: overtime argued. {P09}
  2. [driver] The driver cannot prove he stayed late; cost: unpaid overtime. {P80}
  3. [owner] The owner cannot disprove a long-hours claim; cost: possible overpayment. {P10}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "The day has a clear start and end that we both accept, even when he forgets to tell me."
- **Definition area:** `docs\product\DEFINITION.md:387` (WF-08), `docs\product\DEFINITION.md:217` (MOV-003).
- **Basis:** Imagined by me.

### OWN-S014 — Work on a rest day or a holiday
- **Situation:** It is Sunday, the driver's weekly rest day. The owner has an urgent need: a relative from out of town, a hospital trip, a wedding. The driver agrees to come in.
- **How often:** Imagined: one or two Sundays a month.
- **Today, without the app:**
  1. [owner] Phones the driver on the rest day.
  2. [driver] Agrees, perhaps reluctantly.
  3. [owner] Says "I will make it up to you" or names an amount.
  4. [driver] Works six hours.
  5. [owner] Forgets, or pays something at month end.
  6. [driver] Asks at month end; the owner does not remember promising.
- **Problems:**
  1. [both] The extra work and its price are agreed in a phone call and forgotten; cost: money, an argument. {P10}
  2. [driver] The driver feels his day off is treated as free; cost: resentment. {P13}
  3. [owner] The owner cannot say what the household rule on rest days is; cost: inconsistency. {P04}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "If he works on his day off, it is on the record and paid as we both knew it would be."
- **Definition area:** `docs\product\DEFINITION.md:243` (MOV-029), `docs\product\DEFINITION.md:390` (WF-11).
- **Basis:** Imagined by me.

### OWN-S015 — Planned leave
- **Situation:** The driver wants a week off for a family wedding in his village. He tells the owner by phone three days before.
- **How often:** Imagined: three or four times a year.
- **Today, without the app:**
  1. [driver] Phones or tells the owner, often in passing.
  2. [owner] Says "OK" without writing it down.
  3. [owner] Forgets the dates.
  4. [owner] On the first day of the leave, finds no driver and no substitute.
  5. [owner] Phones around for a replacement.
  6. [driver] Returns late.
- **Problems:**
  1. [owner] The leave was agreed in a call and forgotten; cost: no driver, a rushed substitute. {P11}
  2. [both] Whether the leave is paid is unclear; cost: pay argument. {P04}
  3. [owner] No arrangement for the days away; cost: missed trips. {P12}
  4. [driver] The driver cannot prove he asked, so the owner denies it; cost: wrongly marked absent. {P81}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When he asks for leave I say yes or no, it is written down, and nobody can say later that it was something else."
- **Definition area:** `docs\product\DEFINITION.md:394` (WF-15).
- **Basis:** Imagined by me.

### OWN-S016 — The driver falls sick or has a family emergency; a stand-in is needed
- **Situation:** The driver's mother is taken to hospital in the night. He phones at 6:30 am: he cannot come, for an unknown number of days.
- **How often:** Imagined: once or twice a year.
- **Today, without the app:**
  1. [driver] Phones at the last minute, or is unreachable.
  2. [owner] Arranges a taxi or lift for the day.
  3. [owner] Asks around for a stand-in driver; a relative's driver comes.
  4. [owner] Briefs the stand-in on the school route and the house rules by voice.
  5. [owner] Pays the stand-in in cash for each day.
  6. [driver] Returns a week later; the owner must decide how the week is paid.
- **Problems:**
  1. [owner] No ready stand-in; the stand-in is unknown and unvetted; cost: safety risk to the children. {P12}
  2. [owner] The stand-in has no record and knows nothing of the household's rules; cost: errors. {P75}
  3. [owner] Whether the days are paid, unpaid or leave is argued afterwards; cost: money, trust. {P04}
  4. [driver] The driver cannot prove he was ill; cost: wrongly marked as absent. {P80}
  5. [owner] The owner cannot reach the driver to learn how long he will be away; cost: cannot plan. {P07}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 3; waiting points 2; error/dispute points 4.
- **Good outcome (owner's words):** "When he is out, I can bring in someone safe quickly, and the days are settled as we both agreed."
- **Definition area:** not in the definition: no stand-in or substitute driver is described; `docs\product\DEFINITION.md:394` (WF-15, leave) covers only the driver's own leave.
- **Basis:** Imagined by me.

### OWN-S017 — A long day: the wedding, the airport, the late return
- **Situation:** The owner has a wedding in the evening that ends at 1 am, or an airport pickup at 3 am. The driver works a long day well beyond his normal hours.
- **How often:** Imagined: two to four times a month.
- **Today, without the app:**
  1. [owner] Mentions the late job the day before, or on the day.
  2. [driver] Agrees, or does not feel he can refuse.
  3. [driver] Stays until the owner is ready, with no fixed end.
  4. [owner] Gives a tip, or promises extra, or says nothing.
  5. [driver] Starts at 7 the next morning as usual.
  6. [owner] At month end does not remember how many late nights there were.
- **Problems:**
  1. [both] Hours past the normal day are not recorded; cost: unpaid or arbitrary overtime. {P10}
  2. [driver] The driver is tired the next day and may drive badly; cost: a safety risk. {P13}
  3. [both] The household has no clear rule on overtime; cost: argument. {P04}
  4. [driver] The driver cannot show how many long nights he did; cost: underpaid. {P80}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "Late nights are counted and paid by a rule we both know, and I never have to remember them."
- **Definition area:** `docs\product\DEFINITION.md:390` (WF-11), `docs\product\DEFINITION.md:392` (WF-13).
- **Basis:** Imagined by me.

### OWN-S018 — Month end: agreeing how many hours he worked
- **Situation:** The month ends. Before paying, the owner needs to settle how many days he worked, how many he was absent or late, and how many extra hours.
- **How often:** Every month.
- **Today, without the app:**
  1. [owner] Sits with a calendar and a notebook, or a chat history.
  2. [owner] Tries to recall which days were off and which were late.
  3. [driver] Tells his own count.
  4. [owner, driver] Compare; two totals differ.
  5. [owner] Gives way on some days, holds on others.
  6. [owner] Agrees a number by compromise.
- **Problems:**
  1. [both] Two sets of memories produce two totals; cost: time and an argument every month. {P14}
  2. [driver] The driver cannot prove days worked; cost: underpaid. {P80}
  3. [owner] The owner has no record of the month's lateness and leave; cost: overpays or gets into a dispute. {P09}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "At month end I approve the hours in two minutes because we both already know them."
- **Definition area:** `docs\product\DEFINITION.md:393` (WF-14), `docs\product\DEFINITION.md:431` (PAY-008).
- **Basis:** Imagined by me.

### OWN-S019 — A mistake in the day has to be corrected
- **Situation:** The driver says he started at 7:00 but the record says 7:40. Or a day is recorded absent when he was in fact on a half day. The owner needs to put it right without a quarrel.
- **How often:** Imagined: a few times a month where a record exists at all.
- **Today, without the app:**
  1. [owner] Spots a wrong note or hears the driver's objection.
  2. [owner] Crosses out the line in the notebook, or does not.
  3. [driver] Disputes the correction.
  4. [owner] Decides by feeling.
  5. [owner] The correction is not recorded with any reason.
- **Problems:**
  1. [both] A correction has no reason and no trail; cost: mistrust of every other note. {P15}
  2. [driver] The driver suspects the notes are edited to his disadvantage; cost: resentment. {P81}
  3. [owner] The owner cannot prove what the note originally said; cost: weak case. {P09}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "When a day is wrong I can put it right, with the reason written, and both of us can see what it was before."
- **Definition area:** `docs\product\DEFINITION.md:383` (WF-04), `docs\product\DEFINITION.md:244` (MOV-030).
- **Basis:** Imagined by me.

### OWN-S020 — The hours change for a season (Ramadan, summer school)
- **Situation:** Ramadan starts and schools shorten the day; the owner's office changes hours. The driver's shift must change for a month or a season.
- **How often:** Two or three times a year. Imagined.
- **Today, without the app:**
  1. [owner] Tells the driver the new times by voice or message.
  2. [driver] Adjusts, or forgets.
  3. [owner] Keeps no record of the change.
  4. [owner] At the season's end, tells him to go back.
  5. [both] Disagree later about whether a week was on the old or the new times.
- **Problems:**
  1. [both] The change of hours is not recorded; cost: lateness judged against the wrong time. {P08}
  2. [driver] The driver may be marked late against a schedule he did not know; cost: wrongly blamed. {P81}
  3. [owner] The owner cannot tell which rule applied on a given day; cost: pay argument. {P04}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "When timings change, the change starts on the date I choose and does not rewrite the days before it."
- **Definition area:** `docs\product\DEFINITION.md:384` (WF-05), `docs\product\DEFINITION.md:241` (MOV-027).
- **Basis:** Imagined by me.

### Area C. Where the car is, trips and reaching the driver

### OWN-S021 — Where is the car right now?
- **Situation:** The owner is in a meeting. The spouse phones: the child has not been picked up. Or the owner simply wonders whether the car is where it should be.
- **How often:** Imagined: several times a week at a moment of worry, in a household without any means of looking.
- **Today, without the app:**
  1. [owner] Phones the driver.
  2. [driver] Answers "I am near the school", or does not answer.
  3. [owner] Cannot tell whether he is truthful.
  4. [owner] Phones the school, a guard, or a neighbour to look.
  5. [owner] Waits for the answers.
- **Problems:**
  1. [owner] The owner has to rely on the driver's word about where the car is; cost: worry, a suspected lie with no proof. {P16}
  2. [owner] Checking by phone interrupts the owner and the driver (who is driving); cost: time and a safety risk. {P20}
  3. [owner] The driver may be unreachable; cost: worry. {P07}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 1; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "When I wonder where the car is, I can find out in seconds without disturbing him."
- **Definition area:** `docs\product\DEFINITION.md:249` (MOV-035, the live position while on duty).
- **Basis:** Imagined by me.

### OWN-S022 — Suspecting a detour or personal use during the working day
- **Situation:** The owner notices the car's mileage looks high, or a neighbour says the car was seen at a shop at noon. The owner wants to know where the car actually went today.
- **How often:** Imagined: a worry that comes up a few times a year.
- **Today, without the app:**
  1. [owner] Mentions it to the driver.
  2. [driver] Denies, or has an errand explanation ("I took the spare tyre to a shop").
  3. [owner] Has no way to confirm.
  4. [owner] Phones the shop or asks a neighbour.
  5. [owner] Lets it go, or carries a growing suspicion.
- **Problems:**
  1. [owner] The owner cannot reconstruct where the car went; cost: suspicion with no basis. {P17}
  2. [driver] The driver, if innocent, has no way to show it; cost: lost trust. {P81}
  3. [owner] Questioning may offend an honest driver; cost: the relationship. {P71}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "When I wonder about a day, I can see where the car went and for how long, and either my worry or his innocence is settled."
- **Definition area:** `docs\product\DEFINITION.md:256` (MOV-042, today, month, day and trip views).
- **Basis:** Imagined by me; "where the car went" is the stated problem at `docs\product\DEFINITION.md:199`.

### OWN-S023 — The driver waits for hours while the owner is busy
- **Situation:** The owner is at a hospital, a long wedding, or an office meeting. The driver waits in the car park for four hours.
- **How often:** Imagined: weekly.
- **Today, without the app:**
  1. [driver] Waits in or near the car.
  2. [owner] Is not sure what he does during the wait.
  3. [owner] Phones when ready.
  4. [driver] Arrives after a few minutes; may have gone for tea or a prayer.
  5. [owner] Does not record the wait.
  6. [driver] At month end says "I waited a lot".
- **Problems:**
  1. [both] The waiting is not recorded or valued; cost: resentment or an extra pay claim. {P18}
  2. [owner] The owner cannot tell whether he waited at the place or left; cost: suspicion. {P17}
  3. [driver] The driver feels his idle time is treated as free; cost: motivation. {P13}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 2; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "Waiting time is on the record and counted the way we agreed."
- **Definition area:** `docs\product\DEFINITION.md:225` (MOV-011), `docs\product\DEFINITION.md:389` (WF-10).
- **Basis:** Imagined by me.

### OWN-S024 — Finding the driver after a drop-off in a crowded place
- **Situation:** The owner finishes at a mall, hospital or wedding hall. The car park is crowded, there are many levels, and the owner cannot tell where the driver and car are waiting.
- **How often:** Imagined: weekly.
- **Today, without the app:**
  1. [owner] Phones the driver.
  2. [driver] Describes where he is ("near the second gate, in front of the tea stall").
  3. [owner] Walks in the described direction.
  4. [owner] Phones again; the driver describes another landmark.
  5. [owner] Eventually sees the car.
  6. [driver] May need to walk to meet the owner.
- **Problems:**
  1. [owner] Locating the car depends on spoken landmarks; cost: ten minutes of walking and calling, in heat or rain. {P19}
  2. [owner] An elderly or ill passenger must walk further; cost: discomfort and a safety risk. {P78}
  3. [both] Repeated calls; cost: irritation. {P20}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 1; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "After a drop-off I know which way to walk and how far, without a single phone call."
- **Definition area:** `docs\product\DEFINITION.md:636` (FIND-001), `docs\product\DEFINITION.md:641` (FIND-006, the parked place).
- **Basis:** Imagined by me; the situation is the one named at `docs\product\DEFINITION.md:85` (UR-25).

### OWN-S025 — The owner needs the driver outside his hours
- **Situation:** At 11 pm the owner's parent is taken ill. The driver is off duty and at home. The owner needs him at once.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Phones the driver.
  2. [driver] Answers on the third try, or not at all.
  3. [owner] Asks him to come at once.
  4. [driver] Comes after thirty minutes; the owner does not know where he is on the way.
  5. [owner] Finds a taxi meanwhile, or drives himself.
  6. [owner, driver] Later disagree about whether the call-out is paid.
- **Problems:**
  1. [owner] Out of hours the owner depends on the driver's phone and goodwill; cost: a critical delay. {P20}
  2. [owner] The owner does not know whether the driver is near or far; cost: poor decisions during an emergency. {P16}
  3. [both] An emergency call-out has no agreed rate; cost: a later argument. {P10}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "When I need him at midnight I know whether he is near and I can reach him with one tap."
- **Definition area:** `docs\product\DEFINITION.md:638` (FIND-003, the off-duty find session) and `docs\product\DEFINITION.md:586` (PROF-004, one-tap call).
- **Basis:** Imagined by me.

### OWN-S026 — Reaching the driver quickly while he is driving
- **Situation:** The owner changes the pickup time, or needs to tell the driver something now.
- **How often:** Several times a day.
- **Today, without the app:**
  1. [owner] Scrolls the phone for his number.
  2. [owner] Dials; the driver is driving and does not pick up.
  3. [owner] Sends a message.
  4. [driver] Reads it later, or misreads it.
  5. [owner] Phones again.
- **Problems:**
  1. [owner] Phoning a driver at the wheel is unsafe and often fails; cost: delays, a risk on the road. {P20}
  2. [owner] The driver's number is stored under different names across contacts and chat; cost: time, wrong number. {P02}
  3. [both] A voice or text instruction is misunderstood; cost: a wrong turn, a missed pickup. {P69}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "I reach him in one tap and he gets what I said exactly."
- **Definition area:** `docs\product\DEFINITION.md:586` (PROF-004).
- **Basis:** Imagined by me.

### OWN-S027 — Sending the driver to a place he has not been to before
- **Situation:** The owner needs the driver to collect a relative from a new housing society or a parcel from a shop in an unfamiliar area.
- **How often:** Imagined: weekly.
- **Today, without the app:**
  1. [owner] Gives the area name by voice.
  2. [driver] Asks for a landmark.
  3. [owner] Sends a location pin on WhatsApp, or gives directions by voice.
  4. [driver] Gets lost; asks passers-by.
  5. [owner] Phones to find out where he is.
  6. [driver] Arrives forty minutes late.
- **Problems:**
  1. [both] Directions by voice are error-prone; cost: time, a missed pickup. {P21}
  2. [owner] The owner cannot tell whether the driver is lost; cost: worry. {P16}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "I give him the destination once and he finds it without calling me."
- **Definition area:** `docs\product\DEFINITION.md:263` (MOV-049, hand-off to the phone's own maps).
- **Basis:** Imagined by me.

### OWN-S028 — An out-of-town trip with a night away
- **Situation:** The family drives to another city for a wedding; the driver stays two nights. There are tolls, meals, parking and a place for him to sleep.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Tells the driver a day before.
  2. [owner] Gives cash for fuel and tolls up front.
  3. [driver] Pays tolls and fuel, keeps loose receipts or none.
  4. [owner] Arranges, or forgets to arrange, a place for him to sleep and eat.
  5. [driver] Drives back; the owner asks "how much did it cost".
  6. [owner, driver] Reckon the spending from memory; the driver's estimate is accepted or argued.
- **Problems:**
  1. [both] Costs on the road have no record; cost: money, an argument. {P22}
  2. [owner] The owner cannot tell the real fuel and toll spend; cost: money. {P58}
  3. [driver] The driver has no allowance rule; cost: feels unfairly paid. {P13}
  4. [owner] The owner cannot see the car on the road; cost: worry. {P16}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "For a trip away I know what it cost, who paid and what was agreed, and I am not guessing afterwards."
- **Definition area:** not in the definition: there is no trip allowance or overnight rule; `docs\product\DEFINITION.md:437` (PAY-014, the expense float) covers only the money given and spent.
- **Basis:** Imagined by me.

### OWN-S029 — The school run: are the children safe and on time?
- **Situation:** The driver takes two children to school and brings them back. The owner or spouse is at work and cannot tell how it went unless a call comes.
- **How often:** Every school day.
- **Today, without the app:**
  1. [driver] Takes the children in the morning.
  2. [spouse] Waits for a call from the school if something goes wrong.
  3. [driver] Brings them back; the maid or guard reports the arrival.
  4. [owner] Learns about problems from the child or the school after the fact.
  5. [owner] Has no way to confirm the driver went the safe way, or waited.
- **Problems:**
  1. [owner] Whether the children were picked up on time and at the right place is known only from the driver's word; cost: worry and a safety risk. {P23}
  2. [owner] A late arrival is learned only when the school calls; cost: a child left waiting. {P06}
  3. [owner] The family cannot tell if the car is delayed or in trouble; cost: anxiety. {P78}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "I know my children were picked up on time and brought home, without having to ask anyone."
- **Definition area:** `docs\product\DEFINITION.md:397` (WF-18, a school run checklist) and `docs\product\DEFINITION.md:230` (MOV-016, leaving a place prompts a trip start); the family trip share is later, `docs\product\DEFINITION.md:181` (P-c).
- **Basis:** Imagined by me; P-c at `docs\product\DEFINITION.md:181` records that a family school-run share was considered and put off.

### OWN-S030 — The driver uses the car for himself outside duty hours
- **Situation:** On Saturday night a neighbour mentions seeing the car near a market far from home. The fuel gauge and the odometer are not where the owner left them.
- **How often:** Imagined: occasionally, and the owner usually never finds out.
- **Today, without the app:**
  1. [owner] Notices a change in fuel or mileage, or hears of it.
  2. [owner] Asks the driver.
  3. [driver] Denies, or explains an errand for the owner.
  4. [owner] Has no way to check.
  5. [owner] Takes the key to a nearby place at night, or puts a lock on the garage, or lets it go.
- **Problems:**
  1. [owner] Use of the car outside duty hours is invisible; cost: fuel, wear, accident exposure. {P24}
  2. [owner] The owner cannot say whether it was the driver or someone else; cost: suspicion. {P26}
  3. [both] A denied accusation has no evidence either way; cost: the relationship. {P81}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I know whether my car was used when he was off, and I do not have to accuse anyone to find out."
- **Definition area:** not in the definition: off-duty car use is explicitly not tracked; `docs\product\DEFINITION.md:157` (D-40) and `docs\product\DEFINITION.md:167` (D-50) record that it was left out and carried as an open risk.
- **Basis:** Imagined by me; the gap itself is recorded at `docs\product\DEFINITION.md:157`.

### OWN-S031 — The driver carries paid passengers in the owner's car
- **Situation:** The owner learns that, during waiting hours, the driver takes rides for a ride-hailing app or friends, for money.
- **How often:** Imagined: unknown; the owner usually finds out only by accident.
- **Today, without the app:**
  1. [owner] Sees a stranger leaving the car near the house, or finds a payment notification, or hears from the guard.
  2. [owner] Asks the driver.
  3. [driver] Denies or calls them a relative.
  4. [owner] Has no proof.
  5. [owner] Warns him in general terms.
- **Problems:**
  1. [owner] Paid passengers in the owner's car are invisible; cost: wear, insurance exposure, a safety risk to the car. {P25}
  2. [owner] The owner cannot tell where the car was during the waiting period; cost: suspicion with no proof. {P17}
  3. [both] A warning without proof damages trust; cost: the relationship. {P81}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 1; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I can tell whether the car was out earning for someone else while I thought it was waiting for me."
- **Definition area:** `docs\product\DEFINITION.md:615` (WATCH-004, a day compared with the driver's own pattern) and `docs\product\DEFINITION.md:256` (MOV-042).
- **Basis:** Imagined by me.

### OWN-S032 — Someone other than the driver is at the wheel
- **Situation:** The driver lets his brother or a friend drive the car, "for practice" or because he is tired. The owner finds out after the fact, or not at all.
- **How often:** Imagined: rare; unknown.
- **Today, without the app:**
  1. [owner] Sees someone else in the driver's seat, or hears of it.
  2. [owner] Asks.
  3. [driver] Gives a harmless explanation.
  4. [owner] Cannot verify.
  5. [owner] Hopes it does not recur.
- **Problems:**
  1. [owner] An unknown, unlicensed or untested person may drive the car; cost: a safety and insurance risk. {P26}
  2. [owner] The owner cannot confirm that the person who started the duty is the registered driver; cost: no basis for action. {P44}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 1; waiting points 0; error/dispute points 2.
- **Good outcome (owner's words):** "Only the man I hired drives my car, and I can tell when that is not so."
- **Definition area:** `docs\product\DEFINITION.md:351` (FACE-01, per-driver identity check at duty start) is the nearest; the definition does not claim to detect a substitute driver mid-day.
- **Basis:** Imagined by me.

### OWN-S033 — A complaint, a fine or a police question: who drove and where?
- **Situation:** A neighbour complains the car blocked a gate at 5 pm on Tuesday. Or a police officer says the car was seen near an incident. The owner must answer "who was driving and where was the car?"
- **How often:** Imagined: rare; once in several years.
- **Today, without the app:**
  1. [owner] Hears the complaint.
  2. [owner] Phones the driver.
  3. [driver] Says where he was; the owner cannot check.
  4. [owner] Cannot show where the car was.
  5. [owner] Pays, apologises or pushes back without evidence.
- **Problems:**
  1. [owner] The owner cannot say who drove the car or where it was at that time; cost: legal exposure. {P27}
  2. [driver] An innocent driver cannot show he was elsewhere; cost: wrongly blamed. {P81}
  3. [owner] No record exists beyond memory; cost: weak position. {P65}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "If someone asks where my car was on Tuesday at five, I can answer with certainty, and so can the driver."
- **Definition area:** `docs\product\DEFINITION.md:250` (MOV-036, the trail kept 90 days then in the household archive) and `docs\product\DEFINITION.md:530` (PRV-027).
- **Basis:** Imagined by me.

### Area D. The car: fuel, mileage, upkeep and papers

### OWN-S034 — An ordinary fuel fill
- **Situation:** The tank is low. The driver goes to a petrol pump. He needs money, and the owner needs to know what was bought.
- **How often:** About weekly per car.
- **Today, without the app:**
  1. [owner] Hands cash to the driver for fuel, or the driver uses money from a fuel envelope.
  2. [driver] Fills at a pump; asks for a thermal receipt, or does not.
  3. [driver] Keeps the receipt in a pocket or the car door, or throws it away.
  4. [owner] Asks "how much was it?"; the driver says a number.
  5. [owner] Writes it in a notebook, or does not.
  6. [owner] Hands over the next envelope without reconciling the last.
- **Problems:**
  1. [owner] The quantity, price and amount spent are known only from the driver's word; cost: money. {P28}
  2. [owner] Receipts are lost or kept by the driver; cost: nothing to check. {P30}
  3. [owner] Cash for fuel is not reconciled against what was bought; cost: money unaccounted for. {P58}
  4. [both] A small "rounding" difference each time adds up; cost: trust. {P29}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "Each fill is on the record with what was bought and what it cost, and I never have to chase a receipt."
- **Definition area:** `docs\product\DEFINITION.md:308` (FUEL-001), `docs\product\DEFINITION.md:325` (FUEL-018).
- **Basis:** Imagined by me; fuel claims that cannot be checked are the stated problem at `docs\product\DEFINITION.md:199`.

### OWN-S035 — The car drinks more petrol than it should
- **Situation:** The owner feels the fuel bill is higher than it used to be, though the routes have not changed. The cause may be the driver, the car, a leak, or the route.
- **How often:** Imagined: a worry every few months.
- **Today, without the app:**
  1. [owner] Notices more envelopes than usual.
  2. [owner] Looks back through the notebook, if there is one.
  3. [owner] Asks the driver; he blames traffic or the AC.
  4. [owner] Takes the car to a mechanic, who finds nothing definite.
  5. [owner] Has no per-fill record to compare with distance.
  6. [owner] Lets it go or changes driver on suspicion.
- **Problems:**
  1. [owner] A rise in consumption is noticed late and the cause is unknown; cost: money over months. {P33}
  2. [owner] There is no distance-against-fuel record to test an explanation; cost: no way to separate the car, the route and the driver. {P31}
  3. [owner] Suspicion of fuel theft with no evidence; cost: a wrongful accusation or a loss. {P29}
  4. [driver] An honest driver is suspected; cost: lost trust. {P81}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When the fuel bill jumps I can tell whether it is the car, the roads or something else, without accusing him blindly."
- **Definition area:** `docs\product\DEFINITION.md:314` (FUEL-007), `docs\product\DEFINITION.md:315` (FUEL-008), `docs\product\DEFINITION.md:316` (FUEL-009).
- **Basis:** Imagined by me.

### OWN-S036 — A fuel receipt that does not add up
- **Situation:** The receipt says 40 litres at Rs 270. The owner knows the price is Rs 258. Or the receipt is blank, faded or from a pump on the other side of the city.
- **How often:** Imagined: monthly.
- **Today, without the app:**
  1. [owner] Looks at the receipt in the evening.
  2. [owner] Does the arithmetic by hand or by phone calculator.
  3. [owner] Notes the price differs from the official figure but does not know the official figure exactly.
  4. [owner] Asks the driver.
  5. [driver] Says the pump charged that, or loses his temper.
  6. [owner] Cannot show the receipt is altered.
- **Problems:**
  1. [owner] The price paid cannot be checked against the official price; cost: money. {P30}
  2. [both] A disputed receipt becomes a standoff; cost: trust. {P81}
  3. [owner] Thermal receipts fade within weeks; cost: the evidence disappears. {P65}
  4. [owner] The owner cannot tell if the stop was at a pump at all; cost: a possible false claim. {P29}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "A wrong or doubtful fuel receipt is caught, and the evidence stays legible."
- **Definition area:** `docs\product\DEFINITION.md:325` (FUEL-018), `docs\product\DEFINITION.md:345` (FUEL-038); on-device reading of receipts is later, `docs\product\DEFINITION.md:327` (FUEL-020).
- **Basis:** Imagined by me; the receipt-reading domain is studied in `docs\learning\P39-learning-record.md:320`.

### OWN-S037 — The odometer: is the driver telling the truth about kilometres?
- **Situation:** The owner wants to compare kilometres driven with fuel bought. The odometer is readable only at the car; the driver quotes numbers.
- **How often:** Monthly, or whenever the owner is doubtful.
- **Today, without the app:**
  1. [owner] Walks to the car one evening and reads the odometer.
  2. [owner] Notes the figure in the notebook, or does not.
  3. [owner] Next time, forgets the old figure.
  4. [driver] Quotes a figure for the month.
  5. [owner] Cannot tell if the figure is real.
  6. [owner] Checks the tank by eye.
- **Problems:**
  1. [owner] Checking the car needs the owner to be at it, so it happens rarely and unevenly; cost: gaps in the picture. {P32}
  2. [owner] Odometer readings are not taken regularly; cost: mileage claims cannot be verified. {P31}
  3. [owner] A reading lower than before (a rolled odometer) is not noticed; cost: fraud goes unseen. {P31}
  4. [driver] The driver's honest figure cannot be shown; cost: wrongly doubted. {P81}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I know the car's real kilometres at any time, and I can check the car myself whenever I like."
- **Definition area:** `docs\product\DEFINITION.md:310` (FUEL-003), `docs\product\DEFINITION.md:313` (FUEL-006), `docs\product\DEFINITION.md:322` (FUEL-015).
- **Basis:** Imagined by me.

### OWN-S038 — The morning check of the car
- **Situation:** Before the first trip the driver should check tyres, oil, water, lights, the clean interior, and that nothing is broken.
- **How often:** Every working day.
- **Today, without the app:**
  1. [owner] Tells the driver once to check the car every morning.
  2. [driver] Checks it, partly, or not.
  3. [owner] Does not know whether he did.
  4. [driver] Notices a problem and tells the owner, or does not.
  5. [owner] Learns of a flat tyre or an oil warning on the road.
- **Problems:**
  1. [owner] The check is invisible; cost: a fault found on the road, an avoidable breakdown. {P34}
  2. [owner] The owner cannot tell whether a clean car means a checked car; cost: repair bills. {P34}
  3. [driver] The driver is not clear what the check includes; cost: friction. {P82}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I know the car is checked each morning, and I hear of a problem before it reaches the road."
- **Definition area:** `docs\product\DEFINITION.md:397` (WF-18, the morning vehicle check) and `docs\product\DEFINITION.md:395` (WF-16, checklists).
- **Basis:** Imagined by me.

### OWN-S039 — Service and repair history
- **Situation:** The car is due an oil change. The owner cannot remember the last one, the odometer reading at the time, or what the mechanic did.
- **How often:** A few times a year.
- **Today, without the app:**
  1. [owner] Asks the driver "when was the last service?"
  2. [driver] Names a rough date.
  3. [owner] Looks for the workshop receipt; it is in the glove box or lost.
  4. [driver] Takes the car to the usual workshop.
  5. [owner] Pays whatever is charged; does not know whether the work was needed or done.
  6. [owner] The history lives in the driver's head.
- **Problems:**
  1. [owner] Service history is in the driver's memory or a lost receipt; cost: missed or doubled service. {P35}
  2. [owner] The cost and need of repairs cannot be checked; cost: money. {P58}
  3. [owner] If the driver leaves, the history leaves with him; cost: restart from nothing. {P35}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "The car's service history stays with the car, whoever drives it."
- **Definition area:** `docs\product\DEFINITION.md:334` (FUEL-027, the vehicle's own service history); maintenance reminders and documents are later, `docs\product\DEFINITION.md:333` (FUEL-026).
- **Basis:** Imagined by me.

### OWN-S040 — Registration, tax, insurance and fitness papers
- **Situation:** The annual token tax, the insurance renewal and the fitness certificate each have a due date. The owner is busy.
- **How often:** A few times a year.
- **Today, without the app:**
  1. [owner] Remembers one date and forgets another.
  2. [owner] Finds a fine notice or a renewal letter by chance.
  3. [owner] Sends the driver to the registration office.
  4. [driver] Stands in a queue for a day.
  5. [owner] Pays; the driver brings back the paper.
  6. [owner] Files the paper in a drawer.
- **Problems:**
  1. [owner] Due dates are tracked by memory; cost: a fine or an uninsured car. {P36}
  2. [owner] The papers are scattered and may be lost; cost: time at the next renewal. {P02}
  3. [driver] The driver's day in the queue is not recorded as work; cost: hours disputed. {P09}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 4; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "I know every paper the car needs and when it runs out, before it does."
- **Definition area:** not in the definition: vehicle documents are later, `docs\product\DEFINITION.md:333` (FUEL-026: "maintenance reminders and documents are later").
- **Basis:** Imagined by me.

### OWN-S041 — A scratch or dent appears
- **Situation:** The owner finds a new dent on the rear bumper. The driver says it was there; the owner says it was not.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Sees the dent in the evening.
  2. [owner] Asks the driver.
  3. [driver] Says it must have been a parking lot.
  4. [owner] Remembers the car looking clean last week but has no photo.
  5. [owner] Asks the neighbour, the guard.
  6. [owner] Pays for the repair or deducts from the driver.
- **Problems:**
  1. [both] There is no record of the car's condition before or after; cost: a dispute over who caused it. {P37}
  2. [driver] The driver may be deducted for damage he did not cause; cost: unfair pay cut. {P56}
  3. [owner] The owner may bear a repair the driver caused; cost: money. {P37}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 2; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "I can show what the car looked like yesterday, so we do not argue about who did it."
- **Definition area:** not in the definition: no condition record or damage photo is described; `docs\product\DEFINITION.md:397` (WF-18, vehicle check) is the nearest.
- **Basis:** Imagined by me.

### OWN-S042 — A traffic fine, a challan or a parking ticket arrives
- **Situation:** A traffic fine notice reaches the owner weeks later for an over-speed or a no-parking offence. The owner must decide whether the driver was responsible.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Receives a notice by post, phone or at renewal.
  2. [owner] Phones the driver.
  3. [driver] Says it was a different day, or a different driver, or the sign was missing.
  4. [owner] Cannot tell who drove the car at that time.
  5. [owner] Pays the fine.
  6. [owner] Argues about whether to recover it.
- **Problems:**
  1. [owner] Fines arrive late and identify the owner, not the driver; cost: money. {P38}
  2. [owner] No record of who drove or where the car was at the time; cost: a doubtful deduction. {P27}
  3. [driver] The driver is blamed for something he may not have done; cost: unfair deduction. {P81}
  4. [both] Whether fines are the driver's cost is not agreed; cost: argument. {P04}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When a fine comes, I can tell who was driving and where the car was, and we settle it fairly."
- **Definition area:** not in the definition: fines and challans are not described; `docs\product\DEFINITION.md:250` (MOV-036, the trail) would hold the record the owner needs.
- **Basis:** Imagined by me.

### Area E. On the road: emergencies, outages and driving quality

### OWN-S043 — An accident
- **Situation:** The car is in a collision, minor or serious. The driver, and perhaps the children, are in it.
- **How often:** Imagined: a minor scrape a few times a year; a serious accident rarely.
- **Today, without the app:**
  1. [driver] Phones the owner, or does not, or a stranger phones from the driver's phone.
  2. [owner] Hears a confused account.
  3. [owner] Asks where the car is; the driver describes a landmark.
  4. [owner] Drives to the scene or sends someone.
  5. [owner] Argues with the other party and the police with only the driver's account.
  6. [owner] Makes the insurance claim from memory and photos taken by the driver.
- **Problems:**
  1. [owner] The owner learns late and second-hand; cost: delay in sending help. {P39}
  2. [owner] No position is known; cost: time to find the scene. {P40}
  3. [owner] No record of speed, route or sequence; cost: a weak position with the police and insurer. {P27}
  4. [driver] The driver, shaken or hurt, may be unable to phone; cost: a safety risk. {P79}
- **Difficulty without the app:** steps 6; people to reach 4; remember/keep 3; waiting points 3; error/dispute points 4.
- **Good outcome (owner's words):** "The moment something happens I know what kind of trouble it is and exactly where, and I can reach him with one tap."
- **Definition area:** `docs\product\DEFINITION.md:620` (WATCH-009, the driver's one-tap emergency).
- **Basis:** Imagined by me; the emergency is at `docs\product\DEFINITION.md:166` (D-49).

### OWN-S044 — The car breaks down on the road
- **Situation:** The engine stops on a busy road, or a tyre bursts, with the owner's family or the owner in the car or waiting.
- **How often:** Imagined: a few times a year per car.
- **Today, without the app:**
  1. [driver] Phones the owner and says the car has stopped.
  2. [owner] Asks where; the driver describes it.
  3. [owner] Sends another vehicle or a mechanic to a place he may not be able to find.
  4. [owner] Waits for a call.
  5. [driver] Phones back with the cost estimate by voice.
  6. [owner] Agrees without being able to check.
- **Problems:**
  1. [owner] The owner learns late, with no clear position; cost: time, a stranded family. {P40}
  2. [owner] The cost estimate cannot be verified; cost: money. {P58}
  3. [owner] The breakdown may follow a missed check; cost: avoidable. {P34}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 2; waiting points 3; error/dispute points 3.
- **Good outcome (owner's words):** "When the car breaks down I know where and what kind of trouble it is, and I act without twenty questions."
- **Definition area:** `docs\product\DEFINITION.md:620` (WATCH-009, the breakdown kind).
- **Basis:** Imagined by me.

### OWN-S045 — The driver's phone is dead or has no signal
- **Situation:** The driver's phone has no battery or no network (a basement, a tunnel, a remote road). The owner cannot reach him for an hour.
- **How often:** Imagined: weekly in some households.
- **Today, without the app:**
  1. [owner] Phones; the phone is off or unreachable.
  2. [owner] Tries again twice.
  3. [owner] Phones the school or a relative.
  4. [owner] Waits.
  5. [driver] Reappears and explains.
  6. [owner] Cannot tell whether he was truthful.
- **Problems:**
  1. [owner] The owner cannot tell if silence is normal or trouble; cost: worry. {P41}
  2. [owner] No way to find out except waiting; cost: time, anxiety. {P07}
  3. [driver] The driver is doubted for a gap he cannot control; cost: friction. {P81}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 1; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "When he goes quiet I can tell if it is just a dead phone or something worse."
- **Definition area:** `docs\product\DEFINITION.md:619` (WATCH-008, the last sync of each phone), `docs\product\DEFINITION.md:247` (MOV-033, a silent sampler).
- **Basis:** Imagined by me.

### OWN-S046 — A road closure, a protest or a flood on the way
- **Situation:** A rally closes the main road, or heavy rain floods an underpass, on the way to a school pickup in 90 minutes.
- **How often:** Imagined: a few times a month in a big city.
- **Today, without the app:**
  1. [owner] Hears of it from a news group, a friend's call, or a TV bulletin, or not at all.
  2. [owner] Phones the driver.
  3. [driver] May already be stuck.
  4. [owner] Looks for another route by phone call.
  5. [owner] Asks the school to keep the child for longer.
  6. [driver] Arrives late.
- **Problems:**
  1. [owner] News of closures reaches the owner late and randomly; cost: a missed or very late pickup. {P42}
  2. [owner] The owner cannot tell which news concerns his driver's route; cost: noise and missed warnings. {P68}
  3. [both] The driver learns of it only when stuck; cost: lost time. {P42}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 1; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "If a closure will make my pickup late, I hear it with time to do something about it."
- **Definition area:** `docs\product\DEFINITION.md:628` (TRAF-003), `docs\product\DEFINITION.md:627` (TRAF-002).
- **Basis:** Imagined by me; traffic alerts are asked for at `docs\product\DEFINITION.md:84` (UR-24).

### OWN-S047 — "He drives like a madman"
- **Situation:** The owner's mother, a child or the spouse says the driver brakes hard, speeds and swerves. The owner has never sat in the car for a full trip.
- **How often:** Imagined: a complaint every few months.
- **Today, without the app:**
  1. [passenger] Tells the owner.
  2. [owner] Raises it with the driver.
  3. [driver] Denies or says everyone drives like this.
  4. [owner] Rides along once; the driver drives well because the owner is there.
  5. [owner] Cannot tell if the complaint was fair.
  6. [owner] Lets it go, or loses sleep.
- **Problems:**
  1. [owner] Rash driving is seen only by those in the car on that trip; cost: a safety risk to the family. {P43}
  2. [both] A complaint cannot be checked; cost: an argument. {P81}
  3. [owner] The driver drives well only when watched; cost: no true picture. {P43}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "I know how he really drives when I am not in the car, and I can show him instead of arguing."
- **Definition area:** `docs\product\DEFINITION.md:599` (DRIVE-001), `docs\product\DEFINITION.md:601` (DRIVE-003), `docs\product\DEFINITION.md:605` (DRIVE-007).
- **Basis:** Imagined by me; the owner's wish to know how the car is driven is `docs\product\DEFINITION.md:82` (UR-22).

### OWN-S048 — The driver falls ill while on duty
- **Situation:** At noon, while waiting for the owner, the driver gets chest pain or a severe headache.
- **How often:** Rare. Imagined.
- **Today, without the app:**
  1. [driver] Tries to continue; may phone no one.
  2. [owner] Learns when the driver fails to arrive or phones weakly.
  3. [owner] Phones the driver repeatedly.
  4. [owner] Sends someone to find him; the owner does not know where he is.
  5. [owner] Arranges a doctor or ambulance.
- **Problems:**
  1. [owner] The owner learns late; cost: delay in help. {P79}
  2. [owner] The owner does not know where he is; cost: time to locate. {P40}
  3. [driver] The driver may be unable to call; cost: a safety risk. {P79}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 1; waiting points 2; error/dispute points 2.
- **Good outcome (owner's words):** "If he is in trouble he can tell me with one tap and I know where he is."
- **Definition area:** `docs\product\DEFINITION.md:620` (WATCH-009, "other" emergency kind).
- **Basis:** Imagined by me.

### Area F. Who is driving, and whose phone is whose

### OWN-S049 — Is it really the man I hired at the wheel?
- **Situation:** The owner has hired one named driver. At the start of a day the owner wants to be sure that the man who arrives is that driver and not someone he sent.
- **How often:** Imagined: a worry that matters on days the owner is not at home to see.
- **Today, without the app:**
  1. [owner] Sees the driver arrive on days when at home; on other days sees nobody.
  2. [guard] May or may not note who arrived.
  3. [owner] Asks the maid or guard when something odd happens.
  4. [owner] Phones the driver and hears his voice, but not who is in the car.
  5. [owner] Has no means to check at a distance.
- **Problems:**
  1. [owner] The owner cannot confirm who actually started the day; cost: a safety and insurance risk. {P44}
  2. [owner] Another person may be sent without the owner's leave; cost: strangers with the children. {P26}
  3. [driver] A driver who is ill and sends a cousin has no way to be open about it; cost: hidden substitution. {P12}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 1; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I know the man who started the day is the man I hired."
- **Definition area:** `docs\product\DEFINITION.md:351` (FACE-01), `docs\product\DEFINITION.md:370` (FACE-20), `docs\product\DEFINITION.md:371` (FACE-21).
- **Basis:** Imagined by me.

### OWN-S050 — The driver fakes where he is
- **Situation:** The owner learns that some phones can fake their position, or the driver has a habit of saying "I am at the school" while elsewhere. The owner cannot tell a faked report from a true one.
- **How often:** Imagined: unknown; rare but serious when it happens.
- **Today, without the app:**
  1. [owner] Phones the driver and asks where he is.
  2. [driver] Says "at the school".
  3. [owner] Phones the school and is told he is not there.
  4. [driver] Says he stepped out.
  5. [owner] Cannot prove the lie.
- **Problems:**
  1. [owner] A false claim of position cannot be detected except by an independent call; cost: trust, time. {P45}
  2. [owner] The owner has no evidence beyond a single contradicting call; cost: no basis for action. {P17}
  3. [driver] An honest driver whose phone glitches looks like a liar; cost: wrongly blamed. {P81}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 1; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "If someone is faking where he is, I find out, and if he is honest, his honesty is on the record."
- **Definition area:** `docs\product\DEFINITION.md:302` (INT-33, a mock-location flag).
- **Basis:** Imagined by me.

### OWN-S051 — The driver's phone is lost, broken or replaced
- **Situation:** The driver drops his phone in a puddle, or loses it, or buys a new one. The owner has to be sure the new phone is his.
- **How often:** Imagined: once in one to two years per driver.
- **Today, without the app:**
  1. [driver] Phones the owner from another number.
  2. [owner] Saves the new number under the old name or in a new entry.
  3. [owner] Cannot tell whether the call is really the driver.
  4. [owner] Messages are lost with the old phone.
  5. [owner] Rebuilds the chat history of instructions.
- **Problems:**
  1. [owner] The owner cannot verify that a new number or phone belongs to the driver; cost: a risk of fraud. {P46}
  2. [owner] Contact details and chat history are lost with the phone; cost: time. {P02}
  3. [driver] The driver is unreachable for days; cost: gaps in work. {P07}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "When he gets a new phone I approve it face to face and nothing is lost."
- **Definition area:** `docs\product\DEFINITION.md:592` (PROF-010), `docs\product\DEFINITION.md:285` (INT-16).
- **Basis:** Imagined by me.

### OWN-S052 — The owner's own phone is lost or replaced
- **Situation:** The owner loses a phone or switches to a new one. All records of the driver (chats, photos, notes) lived on it.
- **How often:** Imagined: once every couple of years.
- **Today, without the app:**
  1. [owner] Buys a new phone, restores a cloud backup if there is one.
  2. [owner] Finds some chats gone.
  3. [owner] Asks the driver for his number and last month's details.
  4. [owner] Cannot reproduce the advances list.
  5. [owner] Tells the driver to start the month again.
- **Problems:**
  1. [owner] The household's records are on one phone and are lost with it; cost: months of notes. {P47}
  2. [both] The driver's own account of advances is then the only record; cost: argument. {P65}
  3. [owner] Re-establishing numbers and papers; cost: time. {P02}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "If I lose my phone I lose nothing about the driver and I can be back in a few minutes."
- **Definition area:** `docs\product\DEFINITION.md:590` (PROF-008, recovery of the owner's account) and `docs\product\DEFINITION.md:530` (PRV-027, the household archive).
- **Basis:** Imagined by me.

### Area G. Money: salary, payments, advances, loans, deductions, rewards, leaving

### OWN-S053 — Working out the month's salary
- **Situation:** End of the month. The owner must turn days worked, absences, late days, overtime, an advance and a deduction into one amount.
- **How often:** Every month.
- **Today, without the app:**
  1. [owner] Gathers the hours or days, from memory or a notebook.
  2. [owner] Looks up the advance given on the 12th.
  3. [owner] Subtracts the advance and perhaps a half-day absence.
  4. [owner] Adds overtime by rough estimate.
  5. [owner] Rounds to a figure.
  6. [driver] Does his own calculation; the two differ.
  7. [owner, driver] Settle at some figure between.
- **Problems:**
  1. [owner] Pay is worked out by hand from memory; cost: errors and about an hour each month. {P48}
  2. [both] Two different totals; cost: an argument. {P14}
  3. [driver] The driver cannot check how the figure was reached; cost: mistrust. {P62}
  4. [owner] Advances and deductions may be forgotten; cost: money. {P54}
- **Difficulty without the app:** steps 7; people to reach 1; remember/keep 5; waiting points 0; error/dispute points 5.
- **Good outcome (owner's words):** "At month end the figure is already worked out, from things we both saw, and it is the same on his side."
- **Definition area:** `docs\product\DEFINITION.md:461` (PAY-038), `docs\product\DEFINITION.md:431` (PAY-008).
- **Basis:** Imagined by me; the driver's lack of a clear record of hours, pay, advances and deductions is stated at `docs\product\DEFINITION.md:199`.

### OWN-S054 — Paying the salary in cash
- **Situation:** The owner pays by hand, from an envelope, on the first of the month.
- **How often:** Every month, where the household pays in cash.
- **Today, without the app:**
  1. [owner] Withdraws cash from the bank or keeps it at home.
  2. [owner] Counts out the amount.
  3. [owner] Hands it to the driver, in person or at the gate.
  4. [driver] Counts it and says thanks.
  5. [owner] Writes "paid" in the notebook or does not.
  6. [owner] Months later, neither can say what the figure was.
- **Problems:**
  1. [both] There is no proof of payment or receipt; cost: a "you did not pay me" claim. {P49}
  2. [owner] The amount, date and which month it covers are not tied; cost: confusion at the next pay. {P53}
  3. [driver] The driver has no evidence that he was paid in full; cost: later claims. {P80}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "When I pay in cash both of us have a record of the amount and the date that neither can deny."
- **Definition area:** `docs\product\DEFINITION.md:455` (PAY-032, cash needs no receipt), `docs\product\DEFINITION.md:456` (PAY-033).
- **Basis:** Imagined by me.

### OWN-S055 — Paying the salary by bank transfer, Raast or wallet
- **Situation:** The owner pays by an online transfer from the bank app or a wallet. The driver gets a message from the bank.
- **How often:** Every month, where the household pays digitally.
- **Today, without the app:**
  1. [owner] Opens the bank app and types the driver's account number or IBAN, from a note or chat.
  2. [owner] Enters the amount and a short note.
  3. [owner] Takes a screenshot of the receipt.
  4. [owner] Sends it to the driver on WhatsApp, or not.
  5. [driver] Checks his balance, then thanks the owner, or says nothing.
  6. [owner] Leaves the screenshot in the chat, among hundreds of messages.
- **Problems:**
  1. [owner] A wrong digit in an account number sends the money to the wrong person; cost: money. {P50}
  2. [owner] The proof is a screenshot in a chat, not tied to what it paid; cost: time to find it, confusion. {P50}
  3. [driver] The driver may not confirm receipt; cost: later doubt. {P51}
  4. [both] The account details are re-typed each time from memory or a note; cost: errors. {P02}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When I pay by transfer the record of what it paid for is kept with the proof, and he confirms it arrived."
- **Definition area:** `docs\product\DEFINITION.md:455` (PAY-032), `docs\product\DEFINITION.md:456` (PAY-033), `docs\product\DEFINITION.md:466` (PAY-043).
- **Basis:** Imagined by me; the receipt problem is studied in `docs\learning\P39-learning-record.md:320`.

### OWN-S056 — "I did not receive it"
- **Situation:** Three days after the transfer, the driver says nothing has reached him. The owner holds a screenshot. A bank delay, a wrong account, or a false claim could each be the cause.
- **How often:** Imagined: once or twice a year.
- **Today, without the app:**
  1. [driver] Tells the owner the money did not arrive.
  2. [owner] Finds the screenshot and shows it.
  3. [driver] Says the screenshot proves nothing.
  4. [owner] Phones the bank.
  5. [owner] Waits two days for the bank.
  6. [owner, driver] Argue in the meantime.
- **Problems:**
  1. [both] The claim cannot be settled on the spot; cost: an argument and ill feeling. {P51}
  2. [owner] The proof is scattered; cost: time. {P50}
  3. [driver] The driver may truly be short of money while waiting; cost: hardship. {P51}
  4. [owner] The owner cannot tell a false claim from a real delay; cost: a risk of paying twice. {P52}
- **Difficulty without the app:** steps 6; people to reach 2; remember/keep 2; waiting points 2; error/dispute points 4.
- **Good outcome (owner's words):** "When he says he did not get it I can see at once whether he has confirmed it, and if he has not, I have all the proof together."
- **Definition area:** `docs\product\DEFINITION.md:457` (PAY-034).
- **Basis:** Imagined by me.

### OWN-S057 — Remembering what has been paid and what is still due
- **Situation:** The owner wonders: did I pay the March salary? did I give him the Eid money? what is outstanding?
- **How often:** Every month, and when questions arise.
- **Today, without the app:**
  1. [owner] Looks in the notebook; the page may be missing.
  2. [owner] Scrolls through chats for payment screenshots.
  3. [owner] Asks the driver.
  4. [driver] Tells his version.
  5. [owner] Decides by feel.
- **Problems:**
  1. [owner] No single place says what is paid and what is due; cost: double payment or a missed payment. {P52}
  2. [both] Each side's account may differ; cost: an argument. {P65}
  3. [owner] The owner holds many small commitments in his head (an advance, a loan, a bonus); cost: forgotten items. {P54}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I can see at a glance what has been paid, what is due and what has been forgotten."
- **Definition area:** `docs\product\DEFINITION.md:465` (PAY-042).
- **Basis:** Imagined by me.

### OWN-S058 — A part-payment, an overpayment or an advance on a month
- **Situation:** The owner pays Rs 50,000 when only Rs 40,000 was due, or pays half now and half next week.
- **How often:** Imagined: several times a year.
- **Today, without the app:**
  1. [owner] Sends a lump sum.
  2. [owner] Tells the driver, or does not, what it covers.
  3. [driver] Assumes the extra is a bonus or an advance.
  4. [owner] Next month does not account for it.
  5. [both] Disagree about what the extra Rs 10,000 was.
- **Problems:**
  1. [both] A payment has no stated purpose; cost: confusion about what was settled. {P53}
  2. [owner] The owner forgets the overpayment; cost: money. {P52}
  3. [driver] The driver is unsure if the amount is his to keep; cost: friction. {P62}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "Every rupee I pay is tagged to what it paid, and any extra is carried to next month, plainly."
- **Definition area:** `docs\product\DEFINITION.md:464` (PAY-041).
- **Basis:** Imagined by me.

### OWN-S059 — A small advance in the middle of the month
- **Situation:** The driver asks for Rs 10,000 against his salary because a child is ill.
- **How often:** Imagined: several times a year.
- **Today, without the app:**
  1. [driver] Asks, often at an awkward time.
  2. [owner] Decides on the spot; says yes or no.
  3. [owner] Hands cash or transfers.
  4. [owner] Writes it in the notebook, or does not.
  5. [owner] At month end tries to remember, deducts it.
  6. [driver] Asks for another advance two weeks later.
- **Problems:**
  1. [owner] The decision is made without sight of how much has already been advanced; cost: an unbounded balance. {P83}
  2. [owner] The advance is unwritten or in a lost notebook; cost: forgotten recovery. {P54}
  3. [driver] The driver may feel humiliated asking; cost: friction. {P83}
  4. [both] At month end the deduction is argued; cost: an argument. {P55}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "When he asks for an advance I know exactly what he already owes and what he can reasonably have, and it comes out of his pay without a debate."
- **Definition area:** `docs\product\DEFINITION.md:434` (PAY-011), `docs\product\DEFINITION.md:458` (PAY-035).
- **Basis:** Imagined by me; advances are stated by the stakeholder at `docs\product\DEFINITION.md:79` (UR-19).

### OWN-S060 — A large loan repaid in instalments
- **Situation:** The driver's sister is getting married; he asks for Rs 150,000, to be repaid over twelve months. The owner agrees.
- **How often:** Imagined: about once in a driver's tenure.
- **Today, without the app:**
  1. [owner] Agrees verbally to the amount and the term.
  2. [owner] Transfers or gives cash.
  3. [owner] Writes a note, or asks the driver to sign a paper.
  4. [owner] Each month deducts what was agreed from salary.
  5. [owner] Forgets one month; a different amount in another.
  6. [both] In month eight, disagree about what remains.
- **Problems:**
  1. [both] The plan is verbal; instalments drift; cost: argument over the balance. {P55}
  2. [owner] The loan is mixed with salary and advances in a notebook; cost: errors. {P54}
  3. [driver] The driver cannot see what he still owes; cost: anxiety. {P62}
  4. [owner] If the driver leaves, the remainder is unclear; cost: money lost. {P63}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 5; waiting points 0; error/dispute points 5.
- **Good outcome (owner's words):** "The loan is written once with its plan, comes out of pay by itself, and we both see the balance."
- **Definition area:** `docs\product\DEFINITION.md:458` (PAY-035), `docs\product\DEFINITION.md:459` (PAY-036).
- **Basis:** Imagined by me; loans repaid in instalments are the stakeholder's words at `docs\product\DEFINITION.md:79` (UR-19).

### OWN-S061 — The loan plan has to change
- **Situation:** The driver's brother falls ill and the driver cannot afford this month's instalment. Or he comes into some money and wants to pay off Rs 15,000 early.
- **How often:** Imagined: a few times over a loan's life.
- **Today, without the app:**
  1. [driver] Asks to skip a month, or to pay extra now.
  2. [owner] Agrees verbally.
  3. [owner] Does not note it.
  4. [owner] Later does not remember what was changed.
  5. [driver] Remembers a more generous version.
  6. [both] Settle by compromise.
- **Problems:**
  1. [both] A change to the plan is not written; cost: an argument about what the instalment is. {P55}
  2. [driver] An early repayment is not credited clearly; cost: the driver feels cheated. {P53}
  3. [owner] The owner has no record of why a month was skipped; cost: a precedent. {P65}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "When we change the plan the change is written with the reason, the old plan stays visible, and the numbers are right."
- **Definition area:** `docs\product\DEFINITION.md:460` (PAY-037).
- **Basis:** Imagined by me.

### OWN-S062 — Deducting for a real loss: damage, fuel or a missed duty
- **Situation:** The owner has found a real loss: a damaged mirror, a short fuel fill, an unexcused day. The owner decides the driver should bear part of it.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Gets angry and says "I will cut it from your pay".
  2. [owner] Decides an amount from the heat of the moment.
  3. [owner] At month end deducts it, without a written reason.
  4. [driver] Sees a smaller envelope.
  5. [driver] Asks why; the owner repeats the reason.
  6. [both] Argue.
- **Problems:**
  1. [owner] The deduction is chosen in anger with no recorded reason; cost: an unfair cut and a possible legal problem. {P56}
  2. [owner] There is no evidence behind it beyond the owner's word; cost: the driver feels accused. {P57}
  3. [driver] The driver finds out only when paid; cost: shock. {P56}
  4. [owner] The owner has no rule for how much is fair; cost: inconsistency. {P04}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "If I take money off his pay it is because of a specific event with proof, he sees the proof, and the cut is mine to confirm, not automatic."
- **Definition area:** `docs\product\DEFINITION.md:435` (PAY-012), `docs\product\DEFINITION.md:412` (WF-33), `docs\product\DEFINITION.md:70` (UR-10).
- **Basis:** Imagined by me.

### OWN-S063 — The driver disputes a deduction
- **Situation:** The driver says the deduction was unjust: it was not his fault. He asks for it to be given back.
- **How often:** Imagined: after most deductions.
- **Today, without the app:**
  1. [driver] Raises it, with an explanation.
  2. [owner] Listens, finds the argument weak or does not know.
  3. [owner] Has no record of what led to the deduction.
  4. [both] Argue, perhaps for days.
  5. [owner] Gives in, or holds firm, or splits the difference.
  6. [owner] Reverses a part by adding it to next month's pay.
- **Problems:**
  1. [both] There is no shared evidence to examine; cost: a stalemate. {P57}
  2. [driver] The driver cannot put his side on record; cost: resentment. {P81}
  3. [owner] A reversal is made informally and is forgotten; cost: money, confusion. {P15}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When he disputes a cut we look at the same facts, and if I reverse it, it is plain."
- **Definition area:** `docs\product\DEFINITION.md:436` (PAY-013), `docs\product\DEFINITION.md:46` (A8: disputes happen outside the app).
- **Basis:** Imagined by me; the product expects disputes to happen outside the app, `docs\product\DEFINITION.md:46`.

### OWN-S064 — Cash for errands, fuel and repairs, and paying him back
- **Situation:** The owner gives Rs 5,000 for car washing, tolls and a tyre puncture. The driver spends some of his own money too.
- **How often:** Weekly.
- **Today, without the app:**
  1. [owner] Hands over cash.
  2. [driver] Spends it, pays some of his own.
  3. [driver] Keeps some receipts and loses others.
  4. [owner] Asks about the balance a week later.
  5. [driver] Quotes a figure.
  6. [owner] Reimburses the driver's own spending roughly, or forgets.
- **Problems:**
  1. [owner] Cash given is not reconciled with spend; cost: money unaccounted for. {P58}
  2. [driver] The driver's own spend is forgotten; cost: he feels cheated. {P59}
  3. [both] Neither has a clear tally; cost: an argument. {P65}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 4; waiting points 0; error/dispute points 4.
- **Good outcome (owner's words):** "Every rupee I give for the car or the house is accounted for, and what he spends of his own is repaid."
- **Definition area:** `docs\product\DEFINITION.md:437` (PAY-014).
- **Basis:** Imagined by me.

### OWN-S065 — An Eid bonus, or a reward for good work
- **Situation:** Eid is near and the owner wants to reward the driver, or the driver has gone a whole year without a complaint.
- **How often:** Two Eids a year; other rewards occasional.
- **Today, without the app:**
  1. [owner] Decides an amount from custom or mood.
  2. [owner] Hands cash or transfers it.
  3. [driver] Receives it, perhaps gladly, perhaps comparing with other households.
  4. [owner] Cannot say what the bonus was for.
  5. [driver] Does not know what it would take to earn more.
- **Problems:**
  1. [both] Bonuses are discretionary with no target; cost: a weak incentive. {P60}
  2. [driver] The driver does not know what earns a reward; cost: no motivation. {P82}
  3. [owner] The owner forgets whether a bonus was already given this year; cost: money, fairness. {P52}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "My driver knows what a good year earns him, and I do not have to improvise at Eid."
- **Definition area:** `docs\product\DEFINITION.md:477` (RWD-03), `docs\product\DEFINITION.md:480` (RWD-06), `docs\product\DEFINITION.md:482` (RWD-08).
- **Basis:** Imagined by me; rewards the employer funds are in the product statement at `docs\product\DEFINITION.md:33`.

### OWN-S066 — The driver asks for a raise
- **Situation:** Prices have risen and the driver asks for a Rs 5,000 raise from next month.
- **How often:** Once or twice a year.
- **Today, without the app:**
  1. [driver] Asks, perhaps hesitantly.
  2. [owner] Considers what the neighbours pay.
  3. [owner] Agrees to a different amount.
  4. [owner] Does not write it down.
  5. [owner] Pays the new rate; forgets from which month.
  6. [both] Disagree about the start date.
- **Problems:**
  1. [both] The new rate and its start date are verbal; cost: an argument about which month. {P61}
  2. [owner] The owner has no record of the driver's history to judge the request; cost: a wrong decision. {P83}
  3. [driver] The driver does not know the basis of the decision; cost: resentment. {P82}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "When I give a raise it starts on a date, and nothing before that date changes."
- **Definition area:** `docs\product\DEFINITION.md:454` (PAY-031, a pay run keeps the rates it used).
- **Basis:** Imagined by me.

### OWN-S067 — "How much am I owed so far?"
- **Situation:** Mid-month the driver asks how much he has earned so far and what has been deducted; he is planning his own expenses.
- **How often:** Several times a month.
- **Today, without the app:**
  1. [driver] Asks the owner at the gate.
  2. [owner] Tries to recall: days worked, an advance, a deduction.
  3. [owner] Gives a rough figure.
  4. [driver] Writes it down in his own notes.
  5. [owner] At month end the figure differs.
  6. [driver] Feels misled.
- **Problems:**
  1. [driver] The driver cannot see what he is owed; cost: anxiety, repeated questions. {P62}
  2. [owner] The owner has no quick answer; cost: time, an inaccurate promise. {P62}
  3. [both] A rough figure becomes a promise; cost: a dispute. {P65}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "He can see what he has earned and what has been taken, any day, without asking me."
- **Definition area:** `docs\product\DEFINITION.md:494` (RWD-20), `docs\product\DEFINITION.md:467` (PAY-044).
- **Basis:** Imagined by me; the driver's missing record is stated at `docs\product\DEFINITION.md:199`.

### OWN-S068 — The driver leaves with notice, or is let go: the final settlement
- **Situation:** The driver finds a better job and gives two weeks' notice, or the owner ends the job. All is to be settled on the last day: salary to the last day, expenses, advances, a loan balance.
- **How often:** Once per driver. Imagined: every one to three years.
- **Today, without the app:**
  1. [owner] Tries to recall everything outstanding.
  2. [owner] Works out salary to the last day.
  3. [owner] Subtracts advances and part of a loan.
  4. [driver] Says what he thinks is owed.
  5. [both] Argue; the owner may write off a part to end it quickly.
  6. [owner] Pays, takes the keys, and collects the papers.
- **Problems:**
  1. [both] Settlement is worked out from memory at a tense time; cost: money, an argument. {P63}
  2. [owner] Open items (advances, loan, float) are forgotten or contested; cost: money lost. {P54}
  3. [driver] The driver may be short-paid under pressure; cost: unfairness. {P80}
  4. [owner] Keys, documents and the car's condition are handed back informally; cost: later dispute. {P37}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 6; waiting points 1; error/dispute points 5.
- **Good outcome (owner's words):** "When a driver leaves, one figure settles everything, worked out by the same rules we used all along, and both of us accept it."
- **Definition area:** `docs\product\DEFINITION.md:462` (PAY-039).
- **Basis:** Imagined by me; the leaving or replacing case is asked for in the brief.

### OWN-S069 — The driver leaves abruptly, owing money
- **Situation:** The driver does not come one day, and is later found to have gone back to his village. He owes Rs 60,000 of a loan, and the keys, papers and the car's condition are unclear.
- **How often:** Imagined: not common, but a feared case.
- **Today, without the app:**
  1. [owner] Phones; no answer.
  2. [owner] Asks the guard, then the driver's relative.
  3. [owner] Checks the car for damage and the papers for gaps.
  4. [owner] Counts what the driver owed, from memory.
  5. [owner] Arranges a new driver in a hurry.
  6. [owner] Decides whether to pursue the debt; has little evidence.
- **Problems:**
  1. [owner] The driver is gone with money owed; cost: money lost. {P64}
  2. [owner] The loan record is thin; cost: no basis to claim. {P54}
  3. [owner] The car's state is unrecorded; cost: a later dispute. {P37}
  4. [owner] A rushed replacement is unvetted; cost: safety. {P12}
  5. [owner] The driver's identity papers are copies; cost: hard to trace him. {P02}
- **Difficulty without the app:** steps 6; people to reach 4; remember/keep 5; waiting points 2; error/dispute points 4.
- **Good outcome (owner's words):** "If he walks out I know exactly what he owes, I can prove it, and I can start with a new driver without losing a day."
- **Definition area:** `docs\product\DEFINITION.md:462` (PAY-039, a negative result makes no payout and is shown as a receivable).
- **Basis:** Imagined by me.

### OWN-S070 — A dispute months after he left
- **Situation:** Six months after he left, the former driver says he was never paid for his last month, or claims overtime. A relative threatens to complain.
- **How often:** Imagined: rare.
- **Today, without the app:**
  1. [owner] Hears the claim.
  2. [owner] Searches the notebook and chats.
  3. [owner] Finds some screenshots, not others.
  4. [owner] Cannot show the hours.
  5. [owner] Pays to avoid trouble, or refuses and worries.
- **Problems:**
  1. [owner] No long-term record; cost: one word against another. {P65}
  2. [owner] An unfounded claim must be paid anyway; cost: money. {P65}
  3. [driver] A genuine claim may fail for lack of proof; cost: unfairness. {P80}
  4. [owner] The notebook and the phone are the only records; cost: lost evidence. {P47}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "If someone says something about last year, I can show what happened and what was paid."
- **Definition area:** `docs\product\DEFINITION.md:530` (PRV-027, the household archive), `docs\product\DEFINITION.md:448` (PAY-025).
- **Basis:** Imagined by me.

### OWN-S071 — The household accounts for the driver at year end
- **Situation:** At the end of the tax year or for a family accounts review, the owner wants to know what the driver and the car cost: salary, fuel, repairs, bonuses.
- **How often:** Once a year.
- **Today, without the app:**
  1. [owner] Gathers bank statements.
  2. [owner] Looks through chats for cash and fuel notes.
  3. [owner] Adds up the notebook.
  4. [owner] Misses items.
  5. [owner] Produces a rough figure.
- **Problems:**
  1. [owner] The records are scattered; cost: hours at year end. {P66}
  2. [owner] Cash items are unrecorded; cost: an incomplete total. {P49}
  3. [owner] The owner cannot split costs by car or driver; cost: wrong conclusions. {P77}
- **Difficulty without the app:** steps 5; people to reach 0; remember/keep 4; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I can see what the driver and the car cost me this year without hunting for papers."
- **Definition area:** `docs\product\DEFINITION.md:521` (PRV-018, the employer's export of household data).
- **Basis:** Imagined by me.

### Area H. Oversight, instructions, rules and records

### OWN-S072 — The owner is away for weeks
- **Situation:** The owner travels abroad for a month. A parent or the spouse stays in charge of the driver, and the owner still wants to know the household is running.
- **How often:** Imagined: a few times a year in some households.
- **Today, without the app:**
  1. [owner] Tells the spouse or a parent to "keep an eye" on the driver.
  2. [owner] Phones every few days; asks "all fine?".
  3. [relative] Gives a general answer.
  4. [owner] Learns of a problem a week late.
  5. [owner] On return, finds the notebook not kept and the advances unknown.
- **Problems:**
  1. [owner] Supervision falls to relatives informally; the owner cannot see what happened; cost: lost control. {P67}
  2. [owner] The relative may not know the rules or agreements; cost: wrong decisions. {P76}
  3. [both] Money given in the owner's absence is unrecorded; cost: confusion. {P54}
  4. [owner] The owner cannot reach the driver or the relative at the right time; cost: worry. {P20}
- **Difficulty without the app:** steps 5; people to reach 3; remember/keep 3; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "Wherever I am I know the house is running, I hear what matters, and what my family decided is on the record."
- **Definition area:** `docs\product\DEFINITION.md:505` (PRV-002, the employer and delegate roles), `docs\product\DEFINITION.md:612` (WATCH-001).
- **Basis:** Imagined by me.

### OWN-S073 — Too much news: what needs my attention today?
- **Situation:** The owner is busy. Calls and messages from the driver, the school, the spouse and the maid arrive all day. The owner cannot tell which of them matters now.
- **How often:** Daily.
- **Today, without the app:**
  1. [owner] Looks at a stream of calls, messages and group chats.
  2. [owner] Answers the loudest first.
  3. [owner] Misses a quiet message that mattered.
  4. [owner] In the evening asks the driver "anything today?".
  5. [driver] Says "nothing" or remembers one thing.
  6. [owner] Learns of a small problem a week later.
- **Problems:**
  1. [owner] The urgent and the trivial look the same; cost: attention wasted and a real issue missed. {P68}
  2. [owner] Whether something is worth acting on needs context he does not have in front of him; cost: a wrong call. {P84}
  3. [driver] The driver does not know what the owner wants to hear about; cost: either too many calls or too few. {P82}
- **Difficulty without the app:** steps 6; people to reach 3; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "I am told at once what cannot wait, and the rest comes in one short summary in the evening."
- **Definition area:** `docs\product\DEFINITION.md:612` (WATCH-001), `docs\product\DEFINITION.md:614` (WATCH-003), `docs\product\DEFINITION.md:413` (WF-34).
- **Basis:** Imagined by me; the owner not being flooded is asked for at `docs\product\DEFINITION.md:83` (UR-23).

### OWN-S074 — An errand: collect a parcel, buy medicine, pay a bill
- **Situation:** The owner asks the driver to collect a parcel from a courier office, buy medicine for a parent, or pay a utility bill.
- **How often:** Weekly.
- **Today, without the app:**
  1. [owner] Phones the driver and tells him what to get and from where.
  2. [owner] Gives cash.
  3. [driver] Goes; may not find the shop or the parcel.
  4. [driver] Phones to say it is done, or does not.
  5. [owner] Gets the change and a receipt, or not.
  6. [owner] Cannot tell when it was done or exactly what was paid.
- **Problems:**
  1. [owner] Whether an errand was done and when is known only from the driver's word; cost: a missed medicine or bill. {P70}
  2. [owner] The spending and the change are not tallied; cost: money. {P58}
  3. [both] An instruction by voice can be misheard; cost: the wrong item. {P69}
  4. [driver] The driver cannot show he did what was asked; cost: wrongly blamed. {P81}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "When I send him on an errand I know it was done, what it cost, and when."
- **Definition area:** `docs\product\DEFINITION.md:407` (WF-28, errands).
- **Basis:** Imagined by me.

### OWN-S075 — A change of plan at short notice, and what was said
- **Situation:** At 3 pm the owner changes the 5 pm pickup to a different place and a different time, and later cancels it. The driver has heard three versions.
- **How often:** Several times a week.
- **Today, without the app:**
  1. [owner] Phones with the new plan.
  2. [driver] Replies "OK".
  3. [owner] Phones again with a second change.
  4. [driver] Waits at the first place or the second.
  5. [owner] Says "I told you!" or hears "you said!".
  6. [both] Argue; the pickup is late.
- **Problems:**
  1. [both] Verbal changes are forgotten or misheard; cost: a wrong or missed pickup. {P69}
  2. [both] There is no record of what was said; cost: blame in both directions. {P08}
  3. [driver] The driver follows the last voice he heard; cost: confusion with a second family member. {P76}
- **Difficulty without the app:** steps 6; people to reach 1; remember/keep 3; waiting points 1; error/dispute points 4.
- **Good outcome (owner's words):** "Whatever I tell him is clear and written, so neither of us can later say we said something else."
- **Definition area:** `docs\product\DEFINITION.md:407` (WF-28, errands) and `docs\product\DEFINITION.md:408` (WF-29, no free text from the driver).
- **Basis:** Imagined by me.

### OWN-S076 — The driver objects to being watched
- **Situation:** The driver says "you do not trust me", or a relative in his village tells him the owner is spying on him. He wants to know what the owner can see.
- **How often:** Imagined: at the start, and every time something sensitive comes up.
- **Today, without the app:**
  1. [driver] Voices discomfort.
  2. [owner] Explains that it is for safety and fairness.
  3. [driver] Does not believe it.
  4. [owner] Cannot show him what exactly is and is not seen.
  5. [both] Resentment builds in small ways (late arrivals, carelessness).
- **Problems:**
  1. [both] The rules about what is collected and when were never made clear; cost: resentment and weakened trust. {P71}
  2. [driver] The driver does not know what the owner can see; cost: fear of misuse. {P71}
  3. [owner] The owner cannot say what he will not see; cost: a standoff. {P04}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "He knows exactly what I can see and what I cannot, and he has accepted it with his eyes open."
- **Definition area:** `docs\product\DEFINITION.md:509` (PRV-006), `docs\product\DEFINITION.md:527` (PRV-024), `docs\product\DEFINITION.md:507` (PRV-004).
- **Basis:** Imagined by me.

### OWN-S077 — News about a past day reaches the owner after pay is settled
- **Situation:** The salary was paid on the 1st. On the 5th the owner learns that the driver was away for two hours on the 18th without telling anyone, or that an earlier fuel fill was inflated.
- **How often:** Imagined: a few times a year.
- **Today, without the app:**
  1. [owner] Learns of it late, from the driver, a neighbour or a receipt.
  2. [owner] Wonders whether to raise it now.
  3. [owner] Feels it is awkward to claim after paying.
  4. [driver] Argues that the month is closed.
  5. [owner] Lets it go, or raises it and has an argument.
- **Problems:**
  1. [both] Information about a closed month is awkward to adjust; cost: money, an argument. {P72}
  2. [owner] The owner has no way to mark the month as "to be reviewed"; cost: lost correction. {P15}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "If news about a past month arrives late it is clearly noted against that month, and we sort it out openly."
- **Definition area:** `docs\product\DEFINITION.md:259` (MOV-045, late data marks the pay windows it touches).
- **Basis:** Imagined by me.

### OWN-S078 — Words, notices and statements in the wrong language
- **Situation:** The driver reads Urdu and little English; the owner's bank messages and statements are in English. A rule, a statement of pay or a notice about a deduction is written in a language the driver cannot read.
- **How often:** Daily in many households.
- **Today, without the app:**
  1. [owner] Writes a note or message in English.
  2. [driver] Asks someone else to read it, or guesses.
  3. [owner] Explains again by voice.
  4. [driver] Misunderstands an amount or a rule.
  5. [both] Argue about what was written.
- **Problems:**
  1. [both] Rules and amounts are misunderstood across languages; cost: errors and mistrust. {P73}
  2. [driver] The driver has to ask a third person to read a private matter; cost: privacy and dignity. {P73}
  3. [owner] The owner must repeat each instruction; cost: time. {P69}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 2; waiting points 1; error/dispute points 3.
- **Good outcome (owner's words):** "Whatever is written for him, he can read in the language he knows, and so can I."
- **Definition area:** `docs\product\DEFINITION.md:39` (A1: English and Urdu), `docs\product\DEFINITION.md:507` (PRV-004, notices in English and Urdu), `docs\product\DEFINITION.md:319` (FUEL-012, evidence in English and Urdu).
- **Basis:** Imagined by me; the two languages are a settled answer at `docs\product\DEFINITION.md:39`.

### OWN-S079 — No network, or no power, at the moment something has to be shown or recorded
- **Situation:** The driver is in a basement car park; or the area has a power cut and mobile data is down. Something has to be recorded (a payment, a fuel fill) or shown (where the car is).
- **How often:** Imagined: several times a month in many cities.
- **Today, without the app:**
  1. [driver] Cannot send a message or a photo.
  2. [owner] Cannot phone him or check on him.
  3. [driver] Writes or remembers the details.
  4. [driver] Tells the owner later, from memory.
  5. [owner] Accepts the later account without a way to check.
- **Problems:**
  1. [owner] The owner cannot tell whether silence is normal or trouble; cost: worry. {P41}
  2. [both] Things done during the outage are recalled from memory; cost: errors. {P09}
  3. [both] A cash payment made during the outage has no proof; cost: a later dispute. {P49}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 3; waiting points 2; error/dispute points 3.
- **Good outcome (owner's words):** "When the network is down, nothing is lost and nothing is argued; it all catches up when the signal returns."
- **Definition area:** `docs\product\DEFINITION.md:336` (FUEL-029, an offline fuel entry is held as pending) and `docs\product\DEFINITION.md:409` (WF-30, a day can be closed offline).
- **Basis:** Imagined by me.

### OWN-S080 — Something odd shows up, and the owner must decide whether to act
- **Situation:** The owner sees that on Thursday the car did eighty kilometres more than usual, or that a fuel fill was at an odd place. The owner wonders whether this deserves a word, a warning or a deduction.
- **How often:** Imagined: weekly where the owner can see anything at all.
- **Today, without the app:**
  1. [owner] Notices a figure or a remark.
  2. [owner] Does not know whether it is normal for that day.
  3. [owner] Asks the driver.
  4. [driver] Offers an explanation the owner cannot check.
  5. [owner] Drops it, or warns, or cuts pay.
- **Problems:**
  1. [owner] The owner's decision lacks context (what is normal for this driver and this day); cost: a wrong call. {P84}
  2. [owner] No evidence behind any action; cost: weak authority. {P57}
  3. [driver] A normal day looks suspicious without context; cost: wrongly blamed. {P81}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 2; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "When something looks odd I can see whether it is odd for him, and I decide with the facts in front of me."
- **Definition area:** `docs\product\DEFINITION.md:615` (WATCH-004), `docs\product\DEFINITION.md:412` (WF-33).
- **Basis:** Imagined by me.

### OWN-S081 — Giving a good driver a reference when he leaves
- **Situation:** A good driver is leaving, perhaps because the owner is emigrating. A friend wants to hire him, or he needs a reference to find another job. The owner wants to speak honestly for him.
- **How often:** Imagined: once per good driver.
- **Today, without the app:**
  1. [owner] Is asked by the friend or the driver.
  2. [owner] Gives a verbal opinion or writes a short note.
  3. [owner] Has no record of the driver's real reliability to back it.
  4. [friend] Relies on the owner's word.
  5. [driver] Carries a paper that anyone can write.
- **Problems:**
  1. [both] A reference rests on one person's memory; cost: a weak recommendation. {P74}
  2. [driver] A good driver cannot show his record to a new employer; cost: lost opportunity. {P80}
- **Difficulty without the app:** steps 5; people to reach 2; remember/keep 2; waiting points 1; error/dispute points 2.
- **Good outcome (owner's words):** "When a good man leaves, his work record goes with him and anyone can see he is as good as I say."
- **Definition area:** not in the definition: a professional profile across households is later, `docs\product\DEFINITION.md:588` (PROF-006).
- **Basis:** Imagined by me; the later feature is at `docs\product\DEFINITION.md:87` (UR-27).

### OWN-S082 — Parking the car at night, the keys, and the car at the next morning's start
- **Situation:** Each night the driver parks the car, locks it, and returns the keys, or keeps the spare. In the morning the owner wants the car where it was left, clean and fuelled.
- **How often:** Every day.
- **Today, without the app:**
  1. [driver] Parks in the garage or on the street.
  2. [driver] Locks the car; takes the key or hands it over.
  3. [owner] Does not check.
  4. [owner] In the morning, finds the car parked differently, or scratched.
  5. [owner] Cannot know when or how the change happened.
- **Problems:**
  1. [owner] Where and how the car was left overnight is unrecorded; cost: a theft or damage dispute. {P37}
  2. [owner] The key's whereabouts are not tracked; cost: a risk of misuse. {P26}
  3. [driver] The driver is blamed for something that happened after he left; cost: unfair blame. {P81}
- **Difficulty without the app:** steps 5; people to reach 1; remember/keep 3; waiting points 0; error/dispute points 3.
- **Good outcome (owner's words):** "Every night I know where the car was left and in what state, and I have the odometer figure."
- **Definition area:** `docs\product\DEFINITION.md:397` (WF-18, the park and lock template) and `docs\product\DEFINITION.md:641` (FIND-006, the parked fix).
- **Basis:** Imagined by me.

---

## 2. Coverage, and what is thin or left out

**Which scenarios touch which definition area** (by the feature areas of `docs\product\DEFINITION.md:675` to `docs\product\DEFINITION.md:690`):

| Definition area (what the owner gets) | Scenarios |
|---|---|
| Driver profile, sign-up, documents, licence, new phone, contact (PROF) | S001, S002, S008, S026, S051, S052 |
| Duty, places, shifts, attendance, hours, leave (MOV, WF) | S003, S004, S009 to S020, S023, S077, S082 |
| Trips, live view, trail, archive (MOV-035, MOV-036, MOV-042) | S021, S022, S033, S070, S079 |
| Find my driver, emergency (FIND, WATCH-009) | S024, S025, S043, S044, S048 |
| Fuel, odometer, vehicle (FUEL) | S007, S034 to S039 |
| Face checks, identity, integrity (FACE, INT) | S032, S049, S050 |
| Workflow, checklists, errands, flags, digest (WF) | S038, S074, S075, S080 |
| Pay: run, payments, handshake, advances, loans, deductions, expenses, final pay (PAY) | S053 to S064, S066, S068, S069 |
| Rewards (RWD) | S065, S067 |
| Privacy, consent, roles, export (PRV) | S006, S071, S072, S076 |
| Driving performance (DRIVE) | S047 |
| Watchdog, traffic (WATCH, TRAF) | S045, S046, S073 |
| Language (A1, PRV-004) | S078 |

**Situations the documents do not cover (marked "not in the definition" in field 8):** S016 (a stand-in driver when the driver is sick), S028 (an out-of-town trip with allowances), S030 (the driver's use of the car off duty; the definition records that it is left out, D-40 and D-50), S040 (vehicle papers and their due dates; the definition puts "documents" later), S041 (a scratch or dent and who caused it), S042 (fines and challans), S081 (a reference for a good driver; the definition puts a driver profile across households later).

**Thin, or left out, and why:**
1. **Face-check enrolment, consent, failed checks, manual confirmation (FACE-02, FACE-03, FACE-08, FACE-09, FACE-10).** One scenario (S049) touches identity at the start of the day. The mechanics of enrolling, consenting and failing a check have no life-without-the-app counterpart: nobody does a face check today. The owner's real problem is "who is at the wheel", and that is what S049 and S032 describe. Thin by design.
2. **Integrity machinery (signing, hash chain, attestation, time anchors, evidence packages: INT-01 to INT-17, INT-26 to INT-29, PAY-026 to PAY-029).** The owner does not meet these in life. The lived problem is "can I trust a record", which S008, S012, S019, S050 and S063 cover from the owner's side. Not given scenarios of their own.
3. **The deduction floor and carry-forward (PAY-010).** No scenario of its own; it appears only inside S062. The owner's life today has no equivalent rule, only improvisation.
4. **Reward score, baseline, goals, streaks and flag window (RWD-01 to RWD-07, RWD-21, RWD-22).** One scenario (S065) on the bonus, and S067 on seeing earnings. Without the app the owner has no weekly score; this is a gap in what today's life can show, not an omission.
5. **Sign-up with a passkey, invite code or QR (PROF-008, PROF-009).** Without the app the nearest situations are S001 (taking a new driver in), S051 and S052 (a new phone). Account creation itself has no pre-app counterpart.
6. **Several-owner roles and delegates (PRV-002):** S006 and S072 only; the "delegate sees only named record types" detail is not simulated.
7. **Daily-wage and per-trip pay, drivers supplied by an agency, live-in drivers, a driver shared by two households:** not simulated; the definition puts daily-wage accrual later (`docs\product\DEFINITION.md:453`, PAY-030) and I judged the others a different household shape from the one the definition describes.
8. **Police verification of staff, domestic-worker registration, insurance and legal duties of an employer in Pakistan:** mentioned only in passing (S001, S033, S040). I did not verify any local law or practice; everything here is an imagined household's routine.
9. **Later and out-of-scope rows (league, phone-handling detection, in-app calling and chat, paid SMS sign-in, receipt reading, gateway):** not simulated; the definition puts them later or out (`docs\product\DEFINITION.md:693` to `docs\product\DEFINITION.md:715`). Receipt reading appears only as a problem (S036), not as a solution.

**Where the owner's side and the driver's side meet.** Some problems are tagged `driver` or `both` because the owner perceives them or shares them. These tags are the owner's view of the driver's problem, written by a model simulating an owner; the driver's own view is a separate yardstick and was not read here.

**Honesty limits.** Every frequency is a guess. Every amount is illustrative. The counts of field 6 are mine: steps equals the numbered steps of field 4 (checked by script); the other counts are my judgement of how many distinct people, items, waits and error points the scenario holds. A later check should treat them as an ordering aid, not as measurements.

---

## 3. Summary table (for a later check to put beside the app)

Counts are those of field 6. "Problems" is the number of numbered problems in the scenario. "Wait" is waiting points; "Err/disp" is points where an error or a dispute can enter.

| Id | Title | How often | Problems | Steps | People | Remember/keep | Wait | Err/disp |
|---|---|---|---|---|---|---|---|---|
| OWN-S001 | Hiring a driver for the first time | Once per hire | 4 | 7 | 3 | 4 | 2 | 4 |
| OWN-S002 | The driver's licence runs out | A licence is renewed every few years; roughly once per driver per few years | 4 | 6 | 2 | 2 | 2 | 3 |
| OWN-S003 | Agreeing the terms of work | Once per hire, and again at each change | 4 | 5 | 1 | 4 | 0 | 4 |
| OWN-S004 | Telling the driver where and when he is needed | Once at the start; changed a few times a year (new school, new office, Ramadan) | 3 | 5 | 1 | 3 | 1 | 3 |
| OWN-S005 | The first week with a new driver | Once per hire | 4 | 5 | 4 | 3 | 0 | 3 |
| OWN-S006 | A second family member also directs the driver | Daily in many households | 4 | 5 | 3 | 3 | 1 | 4 |
| OWN-S007 | A second car or a second driver in the household | A change of household size; rare | 3 | 5 | 2 | 4 | 0 | 4 |
| OWN-S008 | A new driver replaces the old one | Once per change of driver | 4 | 6 | 3 | 5 | 1 | 4 |
| OWN-S009 | An ordinary working day | Every working day; about 26 a month | 3 | 6 | 1 | 3 | 0 | 3 |
| OWN-S010 | The driver is late in the morning | Imagined: once or twice a month in a household with an unreliable driver; weekly for a poor one | 4 | 6 | 2 | 2 | 2 | 3 |
| OWN-S011 | The driver does not come and cannot be reached | Imagined: a few times a year per household | 4 | 7 | 3 | 3 | 3 | 3 |
| OWN-S012 | Argument over "I was on time" | Imagined: monthly in a household with a lateness issue | 3 | 5 | 2 | 2 | 0 | 4 |
| OWN-S013 | The driver forgets to end the day, or the day is left open | Imagined: a few times a month where no routine exists | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S014 | Work on a rest day or a holiday | Imagined: one or two Sundays a month | 3 | 6 | 1 | 3 | 0 | 4 |
| OWN-S015 | Planned leave | Imagined: three or four times a year | 4 | 6 | 2 | 3 | 1 | 4 |
| OWN-S016 | The driver falls sick or has a family emergency; a stand-in is needed | Imagined: once or twice a year | 5 | 6 | 3 | 3 | 2 | 4 |
| OWN-S017 | A long day: the wedding, the airport, the late return | Imagined: two to four times a month | 4 | 6 | 1 | 3 | 1 | 4 |
| OWN-S018 | Month end: agreeing how many hours he worked | Every month | 3 | 6 | 1 | 4 | 0 | 4 |
| OWN-S019 | A mistake in the day has to be corrected | Imagined: a few times a month where a record exists at all | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S020 | The hours change for a season (Ramadan, summer school) | Two or three times a year | 3 | 5 | 1 | 3 | 0 | 3 |
| OWN-S021 | Where is the car right now? | Imagined: several times a week at a moment of worry, in a household without any means of looking | 3 | 5 | 3 | 1 | 2 | 2 |
| OWN-S022 | Suspecting a detour or personal use during the working day | Imagined: a worry that comes up a few times a year | 3 | 5 | 3 | 2 | 1 | 3 |
| OWN-S023 | The driver waits for hours while the owner is busy | Imagined: weekly | 3 | 6 | 1 | 2 | 2 | 3 |
| OWN-S024 | Finding the driver after a drop-off in a crowded place | Imagined: weekly | 3 | 6 | 1 | 1 | 2 | 2 |
| OWN-S025 | The owner needs the driver outside his hours | Imagined: a few times a year | 3 | 6 | 2 | 2 | 2 | 3 |
| OWN-S026 | Reaching the driver quickly while he is driving | Several times a day | 3 | 5 | 1 | 2 | 2 | 2 |
| OWN-S027 | Sending the driver to a place he has not been to before | Imagined: weekly | 2 | 6 | 2 | 2 | 1 | 3 |
| OWN-S028 | An out-of-town trip with a night away | Imagined: a few times a year | 4 | 6 | 1 | 4 | 0 | 4 |
| OWN-S029 | The school run: are the children safe and on time? | Every school day | 3 | 5 | 3 | 2 | 1 | 3 |
| OWN-S030 | The driver uses the car for himself outside duty hours | Imagined: occasionally, and the owner usually never finds out | 3 | 5 | 2 | 2 | 0 | 3 |
| OWN-S031 | The driver carries paid passengers in the owner's car | Imagined: unknown; the owner usually finds out only by accident | 3 | 5 | 2 | 1 | 0 | 3 |
| OWN-S032 | Someone other than the driver is at the wheel | Imagined: rare; unknown | 2 | 5 | 2 | 1 | 0 | 2 |
| OWN-S033 | A complaint, a fine or a police question: who drove and where? | Imagined: rare; once in several years | 3 | 5 | 2 | 2 | 1 | 3 |
| OWN-S034 | An ordinary fuel fill | About weekly per car | 4 | 6 | 1 | 4 | 0 | 4 |
| OWN-S035 | The car drinks more petrol than it should | Imagined: a worry every few months | 4 | 6 | 2 | 3 | 1 | 4 |
| OWN-S036 | A fuel receipt that does not add up | Imagined: monthly | 4 | 6 | 1 | 3 | 0 | 4 |
| OWN-S037 | The odometer: is the driver telling the truth about kilometres? | Monthly, or whenever the owner is doubtful | 4 | 6 | 1 | 3 | 0 | 3 |
| OWN-S038 | The morning check of the car | Every working day | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S039 | Service and repair history | A few times a year | 3 | 6 | 2 | 3 | 1 | 3 |
| OWN-S040 | Registration, tax, insurance and fitness papers | A few times a year | 3 | 6 | 2 | 4 | 2 | 2 |
| OWN-S041 | A scratch or dent appears | Imagined: a few times a year | 3 | 6 | 3 | 2 | 0 | 4 |
| OWN-S042 | A traffic fine, a challan or a parking ticket arrives | Imagined: a few times a year | 4 | 6 | 2 | 3 | 1 | 4 |
| OWN-S043 | An accident | Imagined: a minor scrape a few times a year; a serious accident rarely | 4 | 6 | 4 | 3 | 3 | 4 |
| OWN-S044 | The car breaks down on the road | Imagined: a few times a year per car | 3 | 6 | 3 | 2 | 3 | 3 |
| OWN-S045 | The driver's phone is dead or has no signal | Imagined: weekly in some households | 3 | 6 | 3 | 1 | 2 | 2 |
| OWN-S046 | A road closure, a protest or a flood on the way | Imagined: a few times a month in a big city | 3 | 6 | 3 | 1 | 2 | 2 |
| OWN-S047 | "He drives like a madman" | Imagined: a complaint every few months | 3 | 6 | 2 | 2 | 1 | 3 |
| OWN-S048 | The driver falls ill while on duty | Rare | 3 | 5 | 3 | 1 | 2 | 2 |
| OWN-S049 | Is it really the man I hired at the wheel? | Imagined: a worry that matters on days the owner is not at home to see | 3 | 5 | 3 | 1 | 0 | 3 |
| OWN-S050 | The driver fakes where he is | Imagined: unknown; rare but serious when it happens | 3 | 5 | 2 | 1 | 1 | 3 |
| OWN-S051 | The driver's phone is lost, broken or replaced | Imagined: once in one to two years per driver | 3 | 5 | 2 | 3 | 1 | 3 |
| OWN-S052 | The owner's own phone is lost or replaced | Imagined: once every couple of years | 3 | 5 | 2 | 3 | 1 | 3 |
| OWN-S053 | Working out the month's salary | Every month | 4 | 7 | 1 | 5 | 0 | 5 |
| OWN-S054 | Paying the salary in cash | Every month, where the household pays in cash | 3 | 6 | 1 | 3 | 1 | 3 |
| OWN-S055 | Paying the salary by bank transfer, Raast or wallet | Every month, where the household pays digitally | 4 | 6 | 1 | 3 | 1 | 4 |
| OWN-S056 | "I did not receive it" | Imagined: once or twice a year | 4 | 6 | 2 | 2 | 2 | 4 |
| OWN-S057 | Remembering what has been paid and what is still due | Every month, and when questions arise | 3 | 5 | 1 | 4 | 0 | 3 |
| OWN-S058 | A part-payment, an overpayment or an advance on a month | Imagined: several times a year | 3 | 5 | 1 | 3 | 0 | 4 |
| OWN-S059 | A small advance in the middle of the month | Imagined: several times a year | 4 | 6 | 1 | 3 | 0 | 4 |
| OWN-S060 | A large loan repaid in instalments | Imagined: about once in a driver's tenure | 4 | 6 | 1 | 5 | 0 | 5 |
| OWN-S061 | The loan plan has to change | Imagined: a few times over a loan's life | 3 | 6 | 1 | 4 | 0 | 4 |
| OWN-S062 | Deducting for a real loss: damage, fuel or a missed duty | Imagined: a few times a year | 4 | 6 | 1 | 2 | 0 | 4 |
| OWN-S063 | The driver disputes a deduction | Imagined: after most deductions | 3 | 6 | 1 | 3 | 1 | 4 |
| OWN-S064 | Cash for errands, fuel and repairs, and paying him back | Weekly | 3 | 6 | 1 | 4 | 0 | 4 |
| OWN-S065 | An Eid bonus, or a reward for good work | Two Eids a year; other rewards occasional | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S066 | The driver asks for a raise | Once or twice a year | 3 | 6 | 1 | 3 | 0 | 3 |
| OWN-S067 | "How much am I owed so far?" | Several times a month | 3 | 6 | 1 | 3 | 0 | 3 |
| OWN-S068 | The driver leaves with notice, or is let go: the final settlement | Once per driver | 4 | 6 | 1 | 6 | 1 | 5 |
| OWN-S069 | The driver leaves abruptly, owing money | Imagined: not common, but a feared case | 5 | 6 | 4 | 5 | 2 | 4 |
| OWN-S070 | A dispute months after he left | Imagined: rare | 4 | 5 | 2 | 3 | 1 | 4 |
| OWN-S071 | The household accounts for the driver at year end | Once a year | 3 | 5 | 0 | 4 | 0 | 3 |
| OWN-S072 | The owner is away for weeks | Imagined: a few times a year in some households | 4 | 5 | 3 | 3 | 2 | 3 |
| OWN-S073 | Too much news: what needs my attention today? | Daily | 3 | 6 | 3 | 3 | 0 | 3 |
| OWN-S074 | An errand: collect a parcel, buy medicine, pay a bill | Weekly | 4 | 6 | 1 | 3 | 1 | 4 |
| OWN-S075 | A change of plan at short notice, and what was said | Several times a week | 3 | 6 | 1 | 3 | 1 | 4 |
| OWN-S076 | The driver objects to being watched | Imagined: at the start, and every time something sensitive comes up | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S077 | News about a past day reaches the owner after pay is settled | Imagined: a few times a year | 2 | 5 | 1 | 2 | 0 | 3 |
| OWN-S078 | Words, notices and statements in the wrong language | Daily in many households | 3 | 5 | 2 | 2 | 1 | 3 |
| OWN-S079 | No network, or no power, at the moment something has to be shown or recorded | Imagined: several times a month in many cities | 3 | 5 | 1 | 3 | 2 | 3 |
| OWN-S080 | Something odd shows up, and the owner must decide whether to act | Imagined: weekly where the owner can see anything at all | 3 | 5 | 1 | 2 | 0 | 3 |
| OWN-S081 | Giving a good driver a reference when he leaves | Imagined: once per good driver | 2 | 5 | 2 | 2 | 1 | 2 |
| OWN-S082 | Parking the car at night, the keys, and the car at the next morning's start | Every day | 3 | 5 | 1 | 3 | 0 | 3 |
| **Total (82 scenarios)** | | | 273 | 459 | 145 | 225 | 68 | 273 |
| **Average per scenario** | | | 3.3 | 5.6 | 1.8 | 2.7 | 0.8 | 3.3 |

## 4. Distinct problems across the scenarios (84), deduplicated

Each problem is stated once, in general terms. "Tagged" lists who carries it in the scenarios (owner, driver, both; the owner's view). Ids are `OWN-Pnn`; a scenario line ends with `{Pnn}`, which is this id.

| Id | Problem | Tagged | Appears in |
|---|---|---|---|
| OWN-P01 | The owner cannot verify who the driver is: identity and licence documents are photocopies or phone photos and a forgery or a borrowed identity cannot be told apart | owner | OWN-S001 (1) |
| OWN-P02 | The driver's papers (NIC copy, licence copy, photos, address, references) are scattered across drawers, WhatsApp chats and phone galleries and are lost or out of date when needed | both, owner | OWN-S001, OWN-S002, OWN-S008, OWN-S026, OWN-S040, OWN-S051, OWN-S052, OWN-S055, OWN-S069 (9) |
| OWN-P03 | Licence expiry or validity is not tracked; it is found out at a police check or after an incident | owner | OWN-S001, OWN-S002 (2) |
| OWN-P04 | Terms (salary, hours, rest day, duties, rules about phone and tracking) are agreed by word of mouth, and later each side remembers them differently | both, owner | OWN-S002, OWN-S003, OWN-S014, OWN-S015, OWN-S016, OWN-S017, OWN-S020, OWN-S042, OWN-S062, OWN-S076 (10) |
| OWN-P05 | The owner can tell whether the driver came on time only by being there or by phoning | owner | OWN-S004, OWN-S005, OWN-S006, OWN-S009, OWN-S012 (5) |
| OWN-P06 | The owner learns of a late start or a no-show only when already waiting, with no time to make another plan | owner | OWN-S010, OWN-S029 (2) |
| OWN-P07 | The driver cannot be reached (phone off, no balance, not answering) and the owner cannot tell whether it is carelessness or trouble | driver, owner | OWN-S010, OWN-S011, OWN-S016, OWN-S021, OWN-S045, OWN-S051 (6) |
| OWN-P08 | Lateness or absence is disputed ("I was there", "traffic") and no neutral record settles it | both | OWN-S010, OWN-S011, OWN-S012, OWN-S020, OWN-S075 (5) |
| OWN-P09 | Hours worked rest on memory or a paper notebook; duty start, end and open days are not recorded reliably | both, driver, owner | OWN-S009, OWN-S010, OWN-S011, OWN-S013, OWN-S018, OWN-S019, OWN-S040, OWN-S079 (8) |
| OWN-P10 | Work on a rest day or holiday, and overtime, is not recorded and the extra pay is argued about | both, owner | OWN-S013, OWN-S014, OWN-S017, OWN-S025 (4) |
| OWN-P11 | Planned leave is arranged verbally, is forgotten or misunderstood, and the owner is left without a driver | owner | OWN-S015 (1) |
| OWN-P12 | There is no substitute arrangement; a stand-in driver is unknown, unvetted and unfamiliar with the household's routes and rules | driver, owner | OWN-S002, OWN-S011, OWN-S015, OWN-S016, OWN-S049, OWN-S069 (6) |
| OWN-P13 | The household has no stated rule for long days and waiting; the driver feels underpaid and the owner feels over-charged | driver, owner | OWN-S003, OWN-S014, OWN-S017, OWN-S023, OWN-S028 (5) |
| OWN-P14 | Month-end hours are reconstructed from memory by both sides, taking time and giving two different totals | both | OWN-S018, OWN-S053 (2) |
| OWN-P15 | A mistake in a record cannot be corrected in a way both sides accept; corrections are argued, not documented | both, owner | OWN-S019, OWN-S063, OWN-S077 (3) |
| OWN-P16 | The owner cannot see where the car is and depends on the driver's word | owner | OWN-S021, OWN-S025, OWN-S027, OWN-S028 (4) |
| OWN-P17 | The owner cannot reconstruct where the car went or for how long; suspicion has no evidence behind it | owner | OWN-S022, OWN-S023, OWN-S031, OWN-S050 (4) |
| OWN-P18 | Waiting time (hours at a hospital, wedding, office) is neither recorded nor valued; it breeds resentment or a hidden extra wage claim | both | OWN-S023 (1) |
| OWN-P19 | After a drop-off the owner cannot find the driver or the car in a crowded place and phones repeatedly while the driver describes landmarks | owner | OWN-S024 (1) |
| OWN-P20 | Reaching the driver out of hours depends on a phone number, a charged phone and goodwill | both, owner | OWN-S021, OWN-S024, OWN-S025, OWN-S026, OWN-S072 (5) |
| OWN-P21 | Directions and destinations are given by voice or message and are misunderstood; the car goes to the wrong place | both | OWN-S004, OWN-S027 (2) |
| OWN-P22 | Tolls, meals, a night's stay and allowances on an out-of-town trip are settled informally with no record | both | OWN-S028 (1) |
| OWN-P23 | Whether a child was picked up and dropped on time, at the right place, is known only from the driver's word or the school's phone call | owner | OWN-S029 (1) |
| OWN-P24 | The car is used for the driver's own purposes outside duty hours and the owner finds out by chance (fuel, mileage, a neighbour's remark) | owner | OWN-S030 (1) |
| OWN-P25 | The driver may carry paid passengers during duty hours or outside them; the owner cannot tell and the insurance and safety risk is the owner's | owner | OWN-S031 (1) |
| OWN-P26 | An unknown person may drive the car; the owner cannot tell who was at the wheel | owner | OWN-S030, OWN-S032, OWN-S049, OWN-S082 (4) |
| OWN-P27 | After a complaint, a fine or a police question, the owner cannot say who drove the car or where it was at that time | owner | OWN-S033, OWN-S042, OWN-S043 (3) |
| OWN-P28 | Fuel quantity and price claims cannot be verified; receipts, when there are any, stay with the driver | owner | OWN-S034 (1) |
| OWN-P29 | Fuel theft or inflated fuel claims are suspected with no evidence; the accusation damages trust either way | both, owner | OWN-S034, OWN-S035, OWN-S036 (3) |
| OWN-P30 | Fuel receipts are missing, altered or disputed, and the price paid cannot be checked against the official price | owner | OWN-S034, OWN-S036 (2) |
| OWN-P31 | The odometer is not read regularly, or the readings are invented or tampered with; mileage claims cannot be verified | owner | OWN-S005, OWN-S035, OWN-S037 (3) |
| OWN-P32 | Checking the car physically (odometer, tank) needs the owner to be at the car, so it happens rarely and unevenly | owner | OWN-S037 (1) |
| OWN-P33 | A change in the car's consumption (litres per 100 km) is noticed late, and the cause (driver, car, route) is unknown | owner | OWN-S035 (1) |
| OWN-P34 | The morning check of tyres, oil, water, lights and cleanliness is not done or its result is not confirmed; faults show up on the road | owner | OWN-S038, OWN-S044 (2) |
| OWN-P35 | Service and repair history lives in the driver's head or a notebook; service is missed or done twice | owner | OWN-S039 (1) |
| OWN-P36 | Due dates of vehicle papers (registration, token tax, insurance, fitness) are tracked by memory and missed | owner | OWN-S040 (1) |
| OWN-P37 | There is no record of the car's condition before and after a driver's period of use, so who caused a scratch or dent is argued | both, owner | OWN-S008, OWN-S041, OWN-S068, OWN-S069, OWN-S082 (5) |
| OWN-P38 | Traffic fines, challans and parking tickets reach the owner late, with no way to tell who was driving and whether the driver did it | owner | OWN-S042 (1) |
| OWN-P39 | After an accident the owner learns late or second-hand, with no position, no facts and no record of the sequence of events | owner | OWN-S043 (1) |
| OWN-P40 | On a breakdown the owner learns late, does not know where the car is and relies on the driver's description | owner | OWN-S043, OWN-S044, OWN-S048 (3) |
| OWN-P41 | The driver's phone is dead or has no signal while on the road and the owner cannot tell whether that is normal or trouble | owner | OWN-S045, OWN-S079 (2) |
| OWN-P42 | News of road closures, jams, protests or floods reaches the owner late or randomly (a call, a news group) and a pickup is missed | both, owner | OWN-S046 (1) |
| OWN-P43 | Rash driving (speeding, hard braking, sharp turns) is noticed only by passengers who happen to be in the car; complaints cannot be verified | owner | OWN-S047 (1) |
| OWN-P44 | The owner cannot confirm that the person who started the duty is the registered driver | owner | OWN-S032, OWN-S049 (2) |
| OWN-P45 | Fake-location apps or tampering with the phone cannot be seen by the owner at all | owner | OWN-S050 (1) |
| OWN-P46 | When the driver's phone is replaced or lost, the owner cannot tell whether the new phone and the person using it are genuine | owner | OWN-S051 (1) |
| OWN-P47 | The owner's own phone or access is lost and with it the chats, numbers and notes that hold the household's driver records | owner | OWN-S052, OWN-S070 (2) |
| OWN-P48 | Pay is worked out by hand from hours, absences, advances and deductions; errors and arguments follow | owner | OWN-S053 (1) |
| OWN-P49 | Cash payments have no proof that they were made or received | both, owner | OWN-S054, OWN-S071, OWN-S079 (3) |
| OWN-P50 | Bank, Raast or wallet transfer proof is a screenshot lost in a chat and is not tied to what it paid for | owner | OWN-S055, OWN-S056 (2) |
| OWN-P51 | A claim of "I did not receive it" cannot be settled; each side believes the other is wrong | both, driver | OWN-S055, OWN-S056 (2) |
| OWN-P52 | The owner forgets what has been paid and what is still due, and pays twice or misses a payment | owner | OWN-S056, OWN-S057, OWN-S058, OWN-S065 (4) |
| OWN-P53 | A part-payment, an overpayment or an advance has no clear allocation and later causes confusion about what it settled | both, driver, owner | OWN-S054, OWN-S058, OWN-S061 (3) |
| OWN-P54 | Advances are unwritten or in a notebook the owner loses; recovery is forgotten or uneven | both, owner | OWN-S053, OWN-S057, OWN-S059, OWN-S060, OWN-S068, OWN-S069, OWN-S072 (7) |
| OWN-P55 | A loan plan is agreed verbally; instalments drift and the remaining balance is argued | both | OWN-S059, OWN-S060, OWN-S061 (3) |
| OWN-P56 | A deduction from pay is decided in the moment, often in anger, without a recorded reason; it feels unfair and can become a legal problem | driver, owner | OWN-S041, OWN-S062 (2) |
| OWN-P57 | There is no evidence behind a deduction beyond the owner's word, so the driver feels accused | both, owner | OWN-S062, OWN-S063, OWN-S080 (3) |
| OWN-P58 | Cash given for errands, repairs or fuel is not reconciled with receipts; money is unaccounted for | owner | OWN-S007, OWN-S028, OWN-S034, OWN-S039, OWN-S044, OWN-S064, OWN-S074 (7) |
| OWN-P59 | The driver's out-of-pocket spending is forgotten when reimbursing, and he feels cheated | driver | OWN-S064 (1) |
| OWN-P60 | Bonuses and incentives are discretionary and arbitrary, with no clear target; they motivate nobody and invite comparison | both | OWN-S065 (1) |
| OWN-P61 | A raise or rate change is not recorded, so which rate applied to which period is argued | both | OWN-S066 (1) |
| OWN-P62 | The driver does not know what he is owed so far and keeps asking; the owner cannot answer without hunting for notes | driver, owner | OWN-S053, OWN-S058, OWN-S060, OWN-S067 (4) |
| OWN-P63 | The final settlement is negotiated from memory at the end; items such as advances, leave and expenses are forgotten or argued | both, owner | OWN-S008, OWN-S060, OWN-S068 (3) |
| OWN-P64 | The driver quits abruptly with money owed, the keys or documents still with him; the owner has no position and no leverage | owner | OWN-S069 (1) |
| OWN-P65 | There are no long-term records, so a dispute months or years later (pay, hours, an incident) is one person's word against the other's | both, owner | OWN-S033, OWN-S036, OWN-S052, OWN-S057, OWN-S061, OWN-S064, OWN-S067, OWN-S070 (8) |
| OWN-P66 | The household's accounts for driver-related costs are rebuilt at year end from scattered notes, receipts and chats | owner | OWN-S071 (1) |
| OWN-P67 | While the owner is away, supervision falls to relatives informally and the owner cannot see what happened | owner | OWN-S072 (1) |
| OWN-P68 | Calls and messages arrive about everything at once; the owner cannot tell which matters now and which can wait | owner | OWN-S046, OWN-S073 (2) |
| OWN-P69 | Instructions are given by voice and message; changes are forgotten, misunderstood or denied later | both, owner | OWN-S006, OWN-S026, OWN-S074, OWN-S075, OWN-S078 (5) |
| OWN-P70 | An errand's completion and spending are unconfirmed: what was bought or collected, at what cost, and when | owner | OWN-S074 (1) |
| OWN-P71 | The driver objects to being watched or to what is collected; the rules were never made clear and resentment builds | both, driver, owner | OWN-S003, OWN-S005, OWN-S022, OWN-S076 (4) |
| OWN-P72 | Information about a past day arrives after pay has been settled and is awkward to adjust | both | OWN-S077 (1) |
| OWN-P73 | Notes, messages and statements are in a language one side reads poorly, so rules and amounts are misunderstood | both, driver | OWN-S078 (1) |
| OWN-P74 | Hiring rests on one personal reference; there is no track record of the driver's reliability | both, owner | OWN-S001, OWN-S005, OWN-S081 (3) |
| OWN-P75 | A handover to a new driver (car condition, keys, routes, household rules) is verbal and incomplete | owner | OWN-S008, OWN-S016 (2) |
| OWN-P76 | Two family members give conflicting instructions and the driver is caught in the middle | both, driver, owner | OWN-S006, OWN-S072, OWN-S075 (3) |
| OWN-P77 | With several cars or drivers, whose fuel, whose odometer and whose hours are confused | both, owner | OWN-S007, OWN-S071 (2) |
| OWN-P78 | The family cannot tell whether an elderly or child passenger is late or in trouble | owner | OWN-S024, OWN-S029 (2) |
| OWN-P79 | The driver falls ill or has an emergency on duty and the owner learns late | driver, owner | OWN-S043, OWN-S048 (2) |
| OWN-P80 | The driver cannot prove the hours he worked, the duties he did or what he has earned | driver | OWN-S009, OWN-S013, OWN-S016, OWN-S017, OWN-S018, OWN-S054, OWN-S068, OWN-S070, OWN-S081 (9) |
| OWN-P81 | The driver is blamed for something he did not do and has no neutral record to defend himself | both, driver | OWN-S006, OWN-S007, OWN-S012, OWN-S015, OWN-S019, OWN-S020, OWN-S022, OWN-S030, OWN-S031, OWN-S033, OWN-S035, OWN-S036, OWN-S037, OWN-S042, OWN-S045, OWN-S047, OWN-S050, OWN-S063, OWN-S074, OWN-S080, OWN-S082 (21) |
| OWN-P82 | The driver is not clear what is expected of him each day, and his duties change without notice | driver | OWN-S003, OWN-S004, OWN-S038, OWN-S065, OWN-S066, OWN-S073 (6) |
| OWN-P83 | The owner must accept or turn away a driver's request (advance, leave, raise) without knowing the facts of the driver's record | driver, owner | OWN-S059, OWN-S066 (2) |
| OWN-P84 | The owner's decision on an unusual day (an alert, a flag, a request) needs context that is not in front of them | owner | OWN-S073, OWN-S080 (2) |

DONE 2026-12-08 00:18 +0500
