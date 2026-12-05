Session fa0c8a49, kind analyse

# P28 step 2: decision record (privacy and data-protection law)

Inputs read: P28-step2.md §1-§2; product-timeline.md §3.0 L67-93; my learning record `docs\learning\P28-learning-record.md`. "H<n>" means line n of that record's "What I now hold"; "[n]" means its resource row n. User answers are cited by id (A1-A12, X1-X3). Every legal point below is inferred from what I studied, not legal advice; certainty is given where it matters.

## Decisions

**D1. Roles and household isolation.**
- Choice: each household is a separate data domain. The employer is the controller of its household's data. The product's builders run no central dataset and act at most as a relay or processor (A7). There are three roles:
  - Employer (owner): sees the household's records.
  - Household delegate (optional, granted by the employer): reads named record types only.
  - Driver: always sees all of their own data.
- Each household has its own encryption keys. No read crosses households, except the anonymous league aggregate (A6), which carries no identifier.
- Rejected: a shared multi-tenant server store, which conflicts with A7, puts liability on the builders, and is a single breach point. Also rejected: all-or-nothing access for every household member.
- Reason: H8 (processor duties), H10 (accessibility by default, no indefinite audience), H11 (role- and content-based access with segregation), H24 (first-party data, no broker), A6, A7.

**D2. Lawful basis: the design does not rest on the driver's consent.**
- Choice: monitoring rests on the employment relationship, recorded as a contract plus a documented legitimate-interest balancing test per data stream. The streams are shift location, fuel and expense evidence, attendance, selfies and the pay ledger.
- The design bar in Pakistan is the draft PDP Bill 2023 read through the GDPR, because no data-protection law is in force (H25-H27).
- The platform-required notice and affirmative consent screens (H22, H23) are still shown and logged (D3). They serve as transparency and a platform condition, not as the legal ground.
- Rejected: consent as the sole basis. It is not freely given by an employee (H5, Recital 43 [1], [8]). A later silent switch to another basis is forbidden (H3).
- Reason: H2, H5, H18, H26.

**D3. Notice and consent log.**
- Choice: each household keeps an append-only, hash-chained log on the driver's phone, mirrored to the employer's phone. Each entry holds:
  - the notice version and its hash;
  - the language shown (English primary, Urdu available, A1);
  - the device time and a monotonic counter;
  - the purpose (one entry per purpose);
  - the action (an affirmative tap, never dismissal);
  - each withdrawal.
- Purposes are granular, never bundled: shift location; background location; fuel and expense photos; selfie check; on-device face match; the pay ledger; the anonymous league (opt-in, A6).
- Withdrawal sits in the same place and takes the same effort as granting. Withdrawing stops that stream at once. The employer sees "stream stopped by driver at T" and no other penalty is automated.
- Records are kept while the processing lasts, then 2 years for legal claims.
- Rejected: a configuration flag as proof, which is not proof (H4). Also rejected: one bundled "I agree".
- Reason: H3, H4, H22, H23.

**D4. Red lines, each a testable rule** (a test asserts each one; R1).
- RL1: location is captured only between shift start and shift end. No off-duty capture, no break-glass mode in R1. Reason: H14; it is the driver's own phone, A3.
- RL2: a persistent notification is shown whenever any capture runs. The app has a unique icon, no hidden mode and no icon hiding (H20, H23 Apple 2.5.14).
- RL3: no microphone, screen, messages, contacts, call log, other-app, browsing or keystroke access ever (H16, H23).
- RL4: no data is sold or shared with third parties, and there is no third-party analytics or advertising SDK (H23, H24, A7).
- RL5: pay is never deducted without the employer's explicit confirmation of that one flag. The driver is notified with the full evidence and a plain explanation in their language (A8, H7 Art. 22).
- RL6: flags are evidence only. No score or decision with legal or pay effect is made without a human step (H7, H15).
- RL7: no cross-household read. The league data has no identifier and a minimum group size (A6, H11).
- RL8: the face template and the match run only on the driver's phone and never leave it. A non-biometric fallback (the employer reviews the selfie) is always available (A9, H6, H26).
- RL9: retention limits are enforced by automatic deletion, including mirrors and exports held by the app (D5).
- RL10: no location history older than 90 days can be read by anyone (A10).
- RL11: no CNIC image or number is stored unless a user-named workflow needs it. If one does, it is treated as sensitive (H26 lists CNIC as sensitive).
- Rejected: red lines as policy text only, which cannot be checked.
- Reason: H9 (effective and demonstrable), X2.

**D5. Retention and compact on-phone storage (A10).**
- Retention: location trails 90 days. Attendance, fuel, expense, pay and reward records 2 years. The consent log 2 years after processing ends.
- Raw location fixes live only during the active shift.
- At shift close the trail is compacted:
  - a simplified path (line simplification with a set metre tolerance);
  - stop and dwell events;
  - delta-encoded, varint-packed coordinates;
  - full-resolution windows kept only around flagged events, until the flag is closed or 90 days pass.
- Pay and attendance records are stored on both phones, so both parties hold the evidence. Trails live on the driver's phone; the employer's phone holds summaries and flag evidence and fetches more on request.
- Deletion is scheduled and verified by a test.
- Rejected: server-side 2-3-year storage in R1. It conflicts with A10's local-first instruction; it stays the user's long-term goal, recorded as a later item. Also rejected: keeping raw GPS.
- Reason: H9, H10, H11, H12 (the EDPB courier and transport minimisation examples), X2.

**D6. Driver export.**
- Choice: the driver can export all their own data at any time from their own phone, with no employer approval. That covers the trails within 90 days, the ledger, flags with their evidence, deductions, and the consent log.
- Formats: machine-readable JSON and CSV, plus a readable summary document; screen design is out of scope (X1).
- The employer can export its household's data. On separation, both keep their 2-year records.
- Rejected: export through the builders or on request only.
- Reason: H7 (Arts. 15 and 20, one-month answer), H26 (draft-bill access and portability), A3.

**D7. Pakistan first, other markets briefly.**
- Pakistan, R1:
  - Comply with the draft PDP Bill's shape: notice items, purposes, minimisation, rights, a 72-hour breach notice, and children excluded. The driver is an adult; a check is still needed for drivers under 18, since the domestic-workers Acts allow light work from age 15.
  - Data stays on phones in Pakistan. Any relay is hosted in Pakistan, given the bill's localisation of critical data.
  - Monitoring is never covert and always authorised. This keeps clear of PECA's unauthorised-access, interception and cyber-stalking offences (H27).
  - Monitoring and deduction terms are carried in the written contract that the domestic-workers Acts require (H28).
- EU and UK (later): a DPIA is required before launch, Art. 88 national rules apply, and WP249's limits bind:
  - a private-use pause;
  - break-the-glass only for theft;
  - no driver scoring for evaluation;
  - face recognition strongly disfavoured.
  
  (H13-H18.)
- US (later): state notice laws exist; not studied (gap).
- Reason: H25-H28, A1.

**D8. Legal risks of A5, A8 and A9** (recorded as risks, not blocks).
- A5 (the app holds and pays money): the pay ledger is financial data, which is sensitive under the draft bill (H26). Payments regulation is outside this domain and goes to P07/P09.
- A8 (deduction with no in-app explanation):
  - The decision is human, so it is not solely automated (H7).
  - Fairness is met by sending the driver the full evidence (H11 fairness).
  - Whether deductions are lawful under the domestic-workers Acts and wage law is unknown (open risk L-2).
- A9 (selfie and face match):
  - Biometric data is a special category under the GDPR and sensitive under the draft bill, so it needs explicit separate consent and an alternative (H6, H26, D3, RL8).
  - In EU markets WP249 says to avoid face recognition at work (H6). That is high risk there.
  - Apple 5.1.2(vi) bars using face data for marketing (H23).

**D9. Google Play monitoring-app policy (A12).**
- Choice: the driver app declares `isMonitoringTool=enterprise_management`. It has:
  - a persistent notification and a unique icon;
  - monitoring disclosed in the store listing;
  - an in-app prominent disclosure that names "location", says "even when the app is closed" and lists every feature, shown immediately before the runtime prompt;
  - one background-location declaration feature: "shift and trip location record for the household's driver attendance and fuel checks", with its video.
- Request coarse location where it is enough. Prepare the fine-location justification required from 27 Jan 2027 for apps targeting Android 17.
- The Data safety form declares precise location, photos, financial info and IDs as collected, not shared, encrypted in transit, with deletion available.
- The employer app (Android and iOS) collects no location. It declares its labels honestly; Apple's MDM route is not used (H24).
- Direct download is the fallback only if Play rejects the app (A12).
- Rejected: `other` or no declaration, which would be removed as stalkerware (H20).
- Reason: H19-H22, H24.

## Requirements in outline

| Id | Requirement | Release |
|---|---|---|
| PRV-001 | Household is an isolated data domain with its own keys; no cross-household reads (D1) | R1 |
| PRV-002 | Roles: employer, delegate (scoped), driver (all own data) (D1) | R1 |
| PRV-003 | A legitimate-interest balancing record per data stream is held with the household (D2) | R1 |
| PRV-004 | Notice text versioned and hashed, English primary and Urdu, shown before each runtime permission (D3, D9) | R1 |
| PRV-005 | Granular consent log, append-only and hash-chained, on both phones (D3) | R1 |
| PRV-006 | Withdrawal per purpose, in the same place and with the same effort; it stops the stream at once (D3) | R1 |
| PRV-007 | Location capture only within shift (RL1) | R1 |
| PRV-008 | Persistent notification while capturing; no hidden mode (RL2) | R1 |
| PRV-009 | No access to microphone, screen, messages, contacts or other apps (RL3) | R1 |
| PRV-010 | No third-party SDKs for analytics or ads; no data sharing or sale (RL4) | R1 |
| PRV-011 | Deduction only on the employer's explicit confirmation of one flag; driver notified with full evidence (RL5) | R1 |
| PRV-012 | Flags carry evidence and never act by themselves (RL6) | R1 |
| PRV-013 | Anonymous league: no identifiers, minimum group size, opt-in (RL7) | R1 |
| PRV-014 | Face match on-device only; separate explicit consent; non-biometric fallback (RL8) | R1 |
| PRV-015 | Automatic, tested deletion: trails 90 days, records 2 years, consent log 2 years after end (D5) | R1 |
| PRV-016 | Trail compaction at shift close; full resolution only around open flags (D5) | R1 |
| PRV-017 | Driver self-export, JSON/CSV plus a summary, with no approval needed (D6) | R1 |
| PRV-018 | Employer household export (D6) | R1 |
| PRV-019 | Breach procedure: notify within 72 hours, keep a breach record (D7) | R1 |
| PRV-020 | No CNIC storage unless a named workflow needs it; then treated as sensitive (RL11) | R1 |
| PRV-021 | Play monitoring-app compliance package: flag, listing, disclosure, declaration and video, Data safety (D9) | R1 |
| PRV-022 | Coarse-first location; fine-location justification for Android 17 (D9) | R1 |
| PRV-023 | Any relay or server hosted in Pakistan (D7) | R1 |
| PRV-024 | Monitoring clause in the written driver contract record (D7) | R1 |
| PRV-025 | Age check: a driver under 18 is refused or limited (D7) | R1 |
| PRV-026 | DPIA document for EU/UK launch; private-use pause; no driver scoring (D7) | later |
| PRV-027 | Server-side 2-3-year archive, if the user confirms the long-term goal (D5) | later |
| PRV-028 | US state notice compliance (D7) | later |

## Open risks

Legal and policy:
- L-1: the PDP Bill may be enacted with different text, for example consent-only grounds, a different fine or stricter localisation. The design follows the reported draft. Certainty: low, from secondary sources [5].
- L-2: whether pay deductions are lawful under the Punjab and ICT domestic-workers Acts and wage law (A8). Unknown.
- L-3: whether Play accepts a household employer as "enterprise management". Not stated in the policy (H20). Medium risk; the fallback is direct download (A12).
- L-4: whether biometric face matching is accepted in Pakistan as drafted and under Apple and Play review (A9). Medium.
- L-5: the elements of PECA s. 24 (monitoring limb) and s. 3 ("dishonest intention") were not read. The design avoids covert monitoring, but residual risk is unknown.
- L-6: money-holding regulation (A5) is outside this domain and goes to P07/P09.

Learning gaps, each an open risk:
- G-1: ICO "Monitoring workers" guidance not read (403, then a classifier refusal).
- G-2: PECA 2016 and 2025 amendment operative text not read (TLS errors, bot checks, no text layer).
- G-3: draft PDP Bill 2023 text not read, secondary only (TLS error).
- G-4: domestic-workers Acts statute text not read; the two guides conflict on leave.
- G-5: Hoepman's privacy design strategies booklet, NIST Privacy Framework 1.0 and NISTIR 8062 not read (unreadable PDFs).
- G-6: EDPB Guidelines 01/2022 on the right of access not read.
- G-7: no information-privacy-law course taken (Helsinki MOOC, FRA/CoE Handbook).
- G-8: US employee-monitoring statutes not studied (usage limit).
- G-9: Apple Core Location authorization docs not read (JS page).
- G-10: Google's preview of the Jan 2027 location change and the Device and Network Abuse policy not read.

Field (DOC §6 L157):
- F-1: whether foreground-service location within the shift window and the compaction ratio meet battery and storage targets on drivers' own Android phones. Open for build and field test.
- F-2: on-device face-match false rejects. Open for field test.

## Proposals (X3; not applied)

- X3-1: a driver "pause" during a shift for a private stop, with a visible marker for the employer and no location stored (WP249, H13). This would add a feature.
- X3-2: a driver "seen" receipt on deduction notices, with no explanation field, as proof the driver was told (A8 unchanged in substance).
- X3-3: drop CNIC from every workflow unless a named need exists (RL11).

## Next step

A successor writes docs\product\design\PRIVACY.md from this file and changes no decision.
