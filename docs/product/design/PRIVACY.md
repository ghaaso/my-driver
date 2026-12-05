Deliverable: C:\Users\User\OneDrive\Documents\My Driver\docs\product\design\PRIVACY.md

# My Driver: privacy, consent, retention and data-protection law (design paper, P28)

This paper covers machinery only (X1): no screen is designed. The learner P28 (session fa0c8a49) made the decisions. A successor wrote them up and changed none of them. The decisions are in `.harness\P28-STATE.md` (D1-D9, RL1-RL11, PRV-001 to PRV-028, the risks and the proposals). Where this paper connects two decisions or a decision to a source line, the link is marked *inferred* and adds no new choice. Every legal point comes from the learner's study. It is not legal advice, and it is carried as an open legal risk with its certainty (Appendix D).

**Keys used in citations**

| Key | File |
|---|---|
| ST | `.harness\P28-STATE.md` (the decision record; `ST:L<n>`) |
| LR | `docs\learning\P28-learning-record.md`. `H<n>` is item n of "What I now hold" (H1 = LR:L28, so Hn = LR:L(27+n)). `[n]` is resource row n (LR:L(11+n)) |
| TL | `docs\plan\product-timeline.md` (the user's words: §1.1 L17, §3.0 L67-93) |
| EI | `docs\scout\ems-feature-inventory.md` |
| ML | `docs\research\market-landscape.md` |
| PL | `docs\product\EMS-PORT-LEDGER.md` (DONE 2026-12-05 16:33:49) |
| GS | `docs\product\EMS-GAP-SCAN.md` (DONE 2026-12-05 15:04) |

**Evidence marks.**
- *verified*: the successor read the cited line in this run.
- *web*: the learner fetched the source on 2026-12-05. It reached this paper through the learner's record. The fetch tool often returned close paraphrase (LR:L5).
- *inferred*: reasoning, not text.

User answers are cited by id: A1-A12 and X1-X3 (TL:L77-93).

## 1. The problem

The driver uses their own phone (A3). The employer monitors them through location, geofence presence, the SOP and daily workflow, fuel evidence, selfies and face matching (TL:L17; A9). The app holds and pays money (A5). It deducts pay only when the employer confirms a flag (A8). Data lives on the phones, with no big servers and no third-party cloud APIs (A7). Retention is fixed in A10. The app launches in Pakistan with English as the primary language and Urdu available (A1), and it is distributed through Google Play as a declared monitoring app (A12).

The privacy problem is to make that monitoring:
- lawful;
- provable;
- acceptable to Google Play and Apple;
- bounded, so that it cannot creep into covert surveillance of an adult on their own phone.

The design must also stay efficient and cheap (X2).

## 2. The design

### 2.1 Roles and household isolation (D1; ST:L9-16)

- Each household is a separate data domain. The employer is the controller of its household's data. The product's builders hold no central dataset and act at most as a relay or processor (A7; H8; ML:L287 *verified*: "A device-local or end-to-end-encrypted design with no maker access minimises the maker's exposure").
- Three roles:
  - Employer (owner): sees the household's records.
  - Household delegate: optional, granted by the employer, reads named record types only.
  - Driver: always sees all of their own data.
- Each household has its own encryption keys. No read crosses households, except the anonymous league aggregate (A6), which carries no identifier (RL7).
- Rejected:
  - a shared multi-tenant server store. It conflicts with A7, puts liability on the builders and is a single breach point;
  - all-or-nothing access for every household member.
- Reasons: H8, H10, H11, H24, A6, A7.
- EMS lineage: role-scoped reads plus a minimised view (EI:L729 *verified*; PL:L465, owner P28). EMS's "a family viewer sees trips without the driver's off-duty data" is the nearest EMS form of the delegate role (*inferred*). Which fields a delegate's minimised view strips is not decided in ST (Appendix D, O-3).

### 2.2 Lawful basis: the design does not rest on the driver's consent (D2; ST:L18-23)

- Monitoring rests on the employment relationship. Each data stream is recorded as a contract plus a documented legitimate-interest balancing test. The streams are shift location, fuel and expense evidence, attendance, selfies and the pay ledger (H2).
- The design bar in Pakistan is the draft PDP Bill 2023 read through the GDPR, because no data-protection law is in force there (H25-H27; ML:L290 *verified*: "no comprehensive data protection law; the Personal Data Protection Bill reportedly cabinet-approved but not enacted").
- The notice and affirmative consent screens that Play and Apple require (H22, H23) are still shown and logged (§2.3). They serve as transparency and as a platform condition, not as the legal ground.
- Rejected: consent as the sole basis. Consent is not freely given by an employee (H5; Recital 43 [1]; [8]). A later silent switch to another basis is forbidden (H3).
- How this fits the biometric stream (*inferred*, from D8 and RL8): face matching needs explicit separate consent (H6, H26). That consent can be valid only because a non-biometric fallback is always available, so refusing has "no consequences at all" (H5).

### 2.3 Notice and consent log (D3; ST:L25-37)

- Storage: each household keeps an append-only, hash-chained log on the driver's phone, mirrored to the employer's phone.
- Each entry holds:
  - the notice version and its hash;
  - the language shown (English primary, Urdu available, A1);
  - the device time and a monotonic counter;
  - the purpose (one entry per purpose);
  - the action (an affirmative tap, never dismissal);
  - each withdrawal.
- Purposes are granular and never bundled: shift location; background location; fuel and expense photos; selfie check; on-device face match; the pay ledger; the anonymous league (opt-in, A6).
- Withdrawal:
  - sits in the same place and takes the same effort as granting;
  - stops that stream at once;
  - shows the employer "stream stopped by driver at T", with no other automated penalty.
- Records are kept while the processing lasts, then 2 years for legal claims (H4).
- Rejected:
  - a configuration flag as proof, which is not proof (H4);
  - one bundled "I agree".
- Reasons: H3, H4, H22, H23.
- EMS lineage: the consent event log (EI:L709 *verified*: "append-only ... given/withdrawn × scope × channel × recorded_by"; "Known bug: an out-of-order replay of an old `given` re-grants consent"; PL:L445, DNP-15 PL:L575).
  - The hash chain and monotonic counter of D3 give every entry an order (*inferred*).
  - The ordering guard is carried as the ledger's R1 verdict (PL:L445, DNP-15 PL:L575): PRV-029. ST makes no decision against it.
  - The onboarding permission order (EI:L754; PL:L490, owner P21) is where the notice is shown before each runtime prompt (D9; PRV-004).

### 2.4 Red lines, each a testable rule (D4; ST:L39-52)

Each red line is a rule that a test asserts, in R1. Policy text that cannot be checked is rejected (H9; X2). EMS did the same with "guardrails as tests" (EI:L682 *verified*: "Encode My Driver's own red lines (e.g. no tracking off duty) as route and schema sweep tests"; PL:L418).

| Rule | Statement | Reason |
|---|---|---|
| RL1 | Location is captured only between shift start and shift end. No off-duty capture and no break-glass mode in R1. | H14; A3. EI:L236-242 *verified*: pings "only while clocked in", four stop layers, 14-hour failsafe, no "locate now" |
| RL2 | A persistent notification is shown whenever any capture runs. The app has a unique icon, no hidden mode and no icon hiding. | H20; H23 (Apple 2.5.14); EI:L241 *verified* |
| RL3 | No microphone, screen, messages, contacts, call log, other-app, browsing or keystroke access, ever. | H16, H23; ML:L282 *verified* ("no camera or microphone") |
| RL4 | No data is sold or shared with third parties. No third-party analytics or advertising SDK. | H23, H24, A7 |
| RL5 | Pay is never deducted without the employer's explicit confirmation of that one flag. The driver is notified with the full evidence and a plain explanation in their language. | A8; H7 (Art. 22) |
| RL6 | Flags are evidence only. No score or decision with legal or pay effect is made without a human step. | H7, H15; ML:L420 *verified* (M8 "no automatic penalties") |
| RL7 | No cross-household read. The league data has no identifier and a minimum group size. | A6; H11; EI:L715 *verified* (k ≥ 20 aggregates) |
| RL8 | The face template and the match run only on the driver's phone and never leave it. A non-biometric fallback (the employer reviews the selfie) is always available. | A9; H6, H26; ML:L376 *verified* ("the employer, not an algorithm, must be the fallback") |
| RL9 | Retention limits are enforced by automatic deletion, including the mirrors and exports the app holds. | D5; H11 |
| RL10 | No location history older than 90 days can be read by anyone. | A10 |
| RL11 | No CNIC image or number is stored unless a workflow the user names needs it. If one does, it is treated as sensitive. | H26 (CNIC is sensitive) |

### 2.5 Retention and compact on-phone storage (D5; ST:L54-65)

- Retention periods (A10):

  | Record | Kept for |
  |---|---|
  | Location trails | 90 days |
  | Attendance, fuel, expense, pay and reward records | 2 years |
  | The consent log | 2 years after processing ends |

- Raw location fixes live only during the active shift.
- At shift close the trail is compacted into:
  - a simplified path (line simplification with a set metre tolerance);
  - stop and dwell events;
  - delta-encoded, varint-packed coordinates;
  - full-resolution windows kept only around flagged events, until the flag is closed or 90 days pass.
- Where the data lives:
  - Pay and attendance records are stored on both phones, so both parties hold the evidence.
  - Trails live on the driver's phone.
  - The employer's phone holds summaries and flag evidence, and fetches more on request.
- Deletion is scheduled and verified by a test.
- Rejected:
  - server-side storage of 2-3 years in R1. It conflicts with A10's local-first instruction; it stays the user's long-term goal as a later item (PRV-027);
  - keeping raw GPS.
- Reasons: H9, H10, H11, H12 (the EDPB courier and transport minimisation examples); X2.
- EMS gives no retention period for location (the EI map notes none; EI:L240 only caps duty at 14 hours). So A10 is the only source for these periods (*inferred*).

### 2.6 Driver export (D6; ST:L67-72)

- The driver can export all their own data at any time from their own phone, with no employer approval. The export covers:
  - trails within 90 days;
  - the ledger;
  - flags with their evidence;
  - deductions;
  - the consent log.
- Formats: machine-readable JSON and CSV, plus a readable summary document. The screen design is out of scope (X1).
- The employer can export its household's data.
- On separation, both parties keep their 2-year records.
- Rejected: export through the builders, or on request only.
- Reasons: H7 (Arts. 15 and 20, a one-month answer); H26 (access and portability in the draft bill); A3.
- Market context: ML:L398 *verified* names "a driver-owned portable record" as a gap no product fills.

### 2.7 Pakistan first, other markets briefly (D7; ST:L74-88)

**Pakistan, R1:**
- Comply with the shape of the draft PDP Bill:
  - notice items, purposes and minimisation;
  - rights;
  - a 72-hour breach notice;
  - children excluded.
- The driver is an adult. A check is still needed for drivers under 18, because the domestic-workers Acts allow light work from age 15.
- Data stays on phones in Pakistan. Any relay is hosted in Pakistan, because the bill localises critical data (H26).
- Monitoring is never covert and always authorised. This keeps clear of PECA's offences of unauthorised access, interception and cyber-stalking (H27; ML:L290 *verified*: "use transparent consented tracking").
- The monitoring and deduction terms are carried in the written contract that the domestic-workers Acts require (H28; ML:L280 *verified*).

**EU and UK (later):**
- A DPIA is required before launch.
- Art. 88 national rules apply.
- WP249's limits bind (H13-H18):
  - a private-use pause;
  - break-the-glass only for theft;
  - no driver scoring for evaluation;
  - face recognition strongly disfavoured.

**US (later):** state notice laws exist; they were not studied (gap G-8).

Reasons: H25-H28; A1.

### 2.8 Legal risks of A5, A8 and A9 (D8; ST:L90-99), recorded as risks, not blocks

- **A5 (the app holds and pays money):**
  - The pay ledger is financial data, which the draft bill treats as sensitive (H26).
  - Payments regulation is outside this domain and goes to P07/P09 (L-6).
- **A8 (deduction with no in-app explanation):**
  - The decision is made by a human, so it is not solely automated (H7).
  - Fairness is met by sending the driver the full evidence (H11).
  - Whether deductions are lawful under the domestic-workers Acts and wage law is unknown (L-2).
  - EI:L679 *verified* records EMS's own stance: "wage deductions are legally constrained in Sindh ... Check Pakistani labour law before adding any deduction". GS:L46 flags the conflict with A8, and the user's answer A8 wins.
- **A9 (selfie and face match):**
  - Biometric data is a special category under the GDPR and sensitive under the draft bill. It needs explicit separate consent and an alternative (H6, H26; §2.3; RL8).
  - WP249 says to avoid face recognition at work, so it is high risk in EU markets (H6).
  - Apple 5.1.2(vi) bars using face data for marketing (H23).
  - EMS dropped face recognition for consent and storage law (EI:L746 *verified*). A9 puts it back in scope, so the risk is carried (L-4, F-2).

### 2.9 Google Play monitoring-app policy (D9; ST:L101-112; A12)

- The driver app declares `isMonitoringTool=enterprise_management`. It has:
  - a persistent notification and a unique icon;
  - monitoring disclosed in the store listing;
  - an in-app prominent disclosure, shown immediately before the runtime prompt, that names "location", says "even when the app is closed" and lists every feature;
  - one background-location declaration feature: "shift and trip location record for the household's driver attendance and fuel checks", with its video.
- Request coarse location where it is enough. Prepare the fine-location justification required from 27 Jan 2027 for apps targeting Android 17 (H21).
- The Data safety form declares precise location, photos, financial info and IDs as:
  - collected, not shared;
  - encrypted in transit;
  - with deletion available.
- The employer app (Android and iOS) collects no location and declares its labels honestly. Apple's MDM route is not used (H24).
- Direct download is the fallback only if Play rejects the app (A12).
- Rejected: `other`, or no declaration at all, which would be removed as stalkerware (H20).
- Reasons: H19-H22, H24.
- Source agreement: ML:L273 *verified* gives the same flag, notification, icon and listing rules. It adds that whether a household employer fits `enterprise_management` "is unclear" (carried as L-3; ML:L471 lists it as UNVERIFIED).

### 2.10 EMS rows owned by P28 (PL, P28 owner) and how this paper covers them

| PL row | Item | Covered by | Gap left open |
|---|---|---|---|
| RK-08 (PL:L52) | Consent log, PII zones, k-anonymity | §2.3, RL7 | the k value (O-2) |
| S3-20 (PL:L148) | Pings only on duty; visible notification; failsafe | RL1, RL2 | the shift cap belongs to the shift owner (PL:L148 "the failsafe becomes the shift cap") |
| S3-21 (PL:L149), S12-05 (PL:L384) | No "locate now" | RL1 excludes off-duty capture | on-duty on-demand location is not decided (O-4) |
| B1.14 (PL:L418) | Guardrails as tests | D4 | none |
| B3.5 (PL:L445), DNP-15 (PL:L575) | Consent log with ordering guard | §2.3; PRV-029 (R1, the ledger's verdict) | the "family-member consent" clause (O-1) |
| B3.11 (PL:L451) | PII vs pseudonymous zones; k ≥ 20; anonymise on delete | RL7, D1; PRV-030 (later) | k value (O-2); anonymise on delete moved to later: needs a decision, P08 or the user (O-5) |
| B4.2 (PL:L465) | Role-scoped reads, minimised view | D1 (delegate), PRV-002; PRV-031 (later) | the minimised view moved to later: needs a decision, P08 or the user (O-3) |
| S10-14 (PL:L327), later | Product telemetry | RL4 (no third-party analytics) | first-party telemetry design is not decided (O-6) |
| G-28 (GS:L68), later | Safe pay export (pseudonymised by default, manifest) | D6 (exports) | the pseudonymisation of pay exports is not decided (O-6) |
| G-47 (GS:L87), later | Crash reports with no PII | RL4 | crash-report design is not decided (O-6) |

### 2.11 Where sources disagree, and which is followed

- **EI:L746 ("no biometrics") against A9.** A9 is the user's answer and wins. The risk is carried (L-4).
- **EI:L679 / B1.11 ("no penalty kind") against A8.** A8 wins. Lawfulness is open (L-2).
- **ML:L290 ("use transparent consented tracking") against D2 (consent is not the legal ground).** D2 follows the learning (H5, Recital 43): an employee's consent is not freely given. Consent screens are kept as transparency and as a platform condition. ML marks its point as analysis, UNVERIFIED.
- **EI:L715 (k ≥ 20) against ML:L428 (small groups of up to 10).** ST fixes only "a minimum group size" (RL7). The number is left open (O-2).

## 3. From the learning (record numbers per main choice)

| Choice | Learning record items | Resources |
|---|---|---|
| D1 roles and isolation | H8, H10, H11, H24 | [1], [3], [4], [7] |
| D2 lawful basis | H2, H3, H5, H18, H25, H26 | [1], [2], [5], [8] |
| D3 notice and consent log | H3, H4, H22, H23 | [3], [4], [8] |
| D4 red lines | H6, H7, H9, H11, H14, H15, H16, H20, H23, H24, H26 | [1]-[5], [7] |
| D5 retention and compaction | H9, H10, H11, H12 | [7] |
| D6 driver export | H7, H26 | [1], [5] |
| D7 markets | H13-H18, H25-H28 | [1], [2], [5], [6], [9] |
| D8 legal risks of A5, A8, A9 | H6, H7, H11, H23, H26 | [1], [2], [4], [5] |
| D9 Play policy | H19-H22, H24 | [3], [4] |
| Failure modes avoided | H29 | [2], [3], [7], [8] |

## 4. Proposals (X3; not applied)

- X3-1: a driver "pause" during a shift for a private stop, with a visible marker for the employer and no location stored (WP249, H13). This would add a feature.
- X3-2: a driver "seen" receipt on deduction notices, with no explanation field, as proof that the driver was told (A8 is unchanged in substance).
- X3-3: drop CNIC from every workflow unless a named need exists (RL11).

## Appendix A. Requirements

Source column: the decision line in ST, then the user answer or learning item, then the EMS or market line where one applies. Mark: v = verified, w = web, i = inferred.

| Id | Requirement (one testable sentence) | Release | Source (path:line) | Depends on |
|---|---|---|---|---|
| PRV-001 | Each household is an isolated data domain with its own encryption keys, and no read crosses households. | R1 | ST:L118, L9-16; A7; H11 (w) | A7 |
| PRV-002 | Access has three roles: employer (all household records), delegate (only the record types the employer names), and driver (all of their own data). | R1 | ST:L119, L11-13; EI:L729 (v) | PRV-001 |
| PRV-003 | Each data stream has a legitimate-interest balancing record held with the household. | R1 | ST:L120, L19; H2 (w) | — |
| PRV-004 | Notice text is versioned and hashed, English primary with Urdu, and shown before each runtime permission. | R1 | ST:L121; A1; H22 (w); EI:L754 (v) | A1, A12 |
| PRV-005 | The consent log is granular, append-only and hash-chained, and kept on both phones. | R1 | ST:L122, L26-33; H4 (w); EI:L709 (v) | PRV-001 |
| PRV-006 | Withdrawal is per purpose, in the same place and with the same effort as granting, and stops that stream at once. | R1 | ST:L123, L34; H3 (w) | PRV-005 |
| PRV-007 | Location is captured only between shift start and shift end. | R1 | ST:L124, L40; H14 (w); EI:L236-242 (v) | shift owner (P21/P25) |
| PRV-008 | A persistent notification is shown while any capture runs, and there is no hidden mode. | R1 | ST:L125, L41; H20, H23 (w); EI:L241 (v) | A12 |
| PRV-009 | The app has no access to the microphone, screen, messages, contacts or other apps. | R1 | ST:L126, L42; H16 (w) | — |
| PRV-010 | The app has no third-party analytics or advertising SDK and never shares or sells data. | R1 | ST:L127, L43; A7; H24 (w) | A7 |
| PRV-011 | Pay is deducted only on the employer's explicit confirmation of one flag, and the driver is then notified with the full evidence. | R1 | ST:L128, L44; A8; H7 (w) | A5, A8; pay ledger (P26) |
| PRV-012 | Flags carry evidence and never act by themselves. | R1 | ST:L129, L45; H7, H15 (w); ML:L420 (v) | — |
| PRV-013 | The anonymous league is opt-in, carries no identifier and enforces a minimum group size. | R1 | ST:L130, L46; A6; EI:L715 (v) | A6; P27; O-2 |
| PRV-014 | Face matching runs on the device only, under separate explicit consent, with a non-biometric fallback. | R1 | ST:L131, L47; A9; H6, H26 (w); ML:L376 (v) | A9; P24 |
| PRV-015 | Deletion is automatic and tested: trails at 90 days, records at 2 years, the consent log 2 years after processing ends. | R1 | ST:L132, L55, L63; A10 | A10 |
| PRV-016 | At shift close the trail is compacted, and full resolution is kept only around open flags. | R1 | ST:L133, L57-61; A10; H12 (w) | A10; F-1 |
| PRV-017 | The driver can self-export as JSON and CSV plus a summary, with no approval needed. | R1 | ST:L134, L68-69; H7 (w); ML:L398 (v) | A3 |
| PRV-018 | The employer can export its household's data. | R1 | ST:L135, L70 | — |
| PRV-019 | A breach procedure notifies within 72 hours and keeps a breach record. | R1 | ST:L136, L76; H8, H26 (w) | O-7 |
| PRV-020 | No CNIC is stored unless a named workflow needs it, and if one does it is treated as sensitive. | R1 | ST:L137, L50; H26 (w) | X3-3 |
| PRV-021 | The Play monitoring-app package is complete: flag, listing, disclosure, declaration with video, and Data safety. | R1 | ST:L138, L101-108; A12; H20-H22 (w); ML:L273 (v) | A12; L-3 |
| PRV-022 | Location is requested coarse first, and a fine-location justification is ready for Android 17. | R1 | ST:L139, L107; H21 (w) | A2 |
| PRV-023 | Any relay or server is hosted in Pakistan. | R1 | ST:L140, L77; H26 (w) | A7; P09 |
| PRV-024 | The written driver contract record carries the monitoring clause. | R1 | ST:L141, L79; H28 (w); ML:L280 (v) | P25/P26 contract record |
| PRV-025 | A driver under 18 is refused or limited. | R1 | ST:L142, L76; H28 (w) | — |
| PRV-026 | An EU/UK launch has a DPIA document, a private-use pause and no driver scoring. | later | ST:L143, L80-86; H13-H18 (w) | market choice |
| PRV-027 | A server-side archive of 2-3 years exists, if the user confirms the long-term goal. | later | ST:L144, L64; A10 | A10 |
| PRV-028 | US state notice laws are complied with. | later | ST:L145, L87 | G-8 |
| PRV-029 | Consent events carry an ordering guard: an out-of-order or replayed old "given" never re-grants consent. | R1 | PL:L445 (B3.5, R1, P28), PL:L575 (DNP-15); EI:L709 (v). The ledger's verdict; D3's monotonic counter and hash chain give the order (ST:L29, L26) | PRV-005 |
| PRV-030 | Deletion anonymises PII rows while operational rows survive. | later | PL:L451 (B3.11); EI:L715 (v). Needs a decision: P08 or the user (O-5) | O-5 |
| PRV-031 | A delegate's reads return a minimised view that strips name, phone, address, coordinates, timeline, payments and route. | later | PL:L465 (B4.2); EI:L729 (v). Needs a decision: P08 or the user (O-3) | O-3; PRV-002 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by (driver / employer / product server / nobody) | Retention suggested |
|---|---|---|---|---|
| Household | id, role grants, key reference | employer | driver, employer | while the household exists (i) |
| Role grant (delegate) | grantee, permitted record types, granted at, revoked at | employer | employer, delegate (own grant), driver (i) | while active (i) |
| Notice version | version, hash, language, text | product (app build) | driver, employer | while any consent entry cites it (i) |
| Consent log entry | notice version and hash, language, device time, monotonic counter, purpose, action (grant/withdraw), chain hash | driver's action | driver, employer (mirror) | 2 years after processing ends (ST:L35) |
| Balancing record | stream, purpose, necessity, balance, safeguards | employer (template from product) | driver, employer | while the stream runs (i) |
| Raw location fix | time, coordinates, accuracy | driver's phone during the shift | driver's phone only | the active shift only (ST:L56) |
| Compacted trail | simplified path, stop and dwell events, packed coordinates | driver's phone at shift close | driver; employer by fetch on request (ST:L62) | 90 days (A10) |
| Flag evidence window | full-resolution fixes around a flag, flag reference | driver's phone | driver, employer | until the flag closes or 90 days (ST:L61) |
| Flag | kind, evidence references, status, employer decision | the app's detectors (other papers) | driver, employer | 2 years with the record it touches (i; ST:L55) |
| Deduction notice | flag reference, amount, evidence, explanation, language | employer's confirmation | driver, employer | 2 years (A10) |
| Pay and attendance records | (owned by P26/P25) | the app | driver and employer, both phones (ST:L62) | 2 years (A10) |
| Selfie | image, time, shift reference | driver | driver, employer (fallback review) | not fixed in ST (O-8) |
| Face template | template | driver's phone | nobody off the driver's phone (RL8) | while face-match consent stands (i) |
| League aggregate | group statistics, no identifier | the league process (P27) | participating drivers | not fixed in ST (O-2) |
| Export bundle | JSON, CSV, summary | driver or employer | the exporter | automatic deletion of copies the app holds (RL9) |
| Breach record | time, scope, notified parties, actions | employer (controller) | employer | not fixed in ST (O-7) |
| Contract monitoring clause | clause text version, accepted at | employer and driver | driver, employer | 2 years after separation (i; ST:L70) |
| CNIC | none by default | — | nobody | not stored (RL11) |

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Per-household encryption keys (D1) | keys generated and held on the phones | a cloud key-management service | without (A7); the key storage mechanism is for architecture (P09) |
| Face matching (D8, RL8) | an on-device model | a cloud face API (ML:L104 *verified*: Uber used Microsoft Face API) | on-device only (RL8; A7) |
| Scheduled deletion and compaction (D5) | phone timers | cloud cron | phone-side (A7; PL:L91 leaves the scheduler to architecture) |
| Relay between the two phones (D1, D7) | a relay the product runs, hosted in Pakistan | a third-party cloud relay or push | product relay in Pakistan (PRV-023); Push is skipped if possible (A7) |
| Consent and notice proof (D3) | a hash-chained log on both phones | a third-party consent-management platform | without (D3; RL4) |
| Distribution (D9) | direct download | Google Play | Play as a declared monitoring app; direct download is the fallback only (A12) |
| Analytics and crash reports | none, or first-party (O-6) | a third-party SDK | no third-party SDK (RL4) |

## Appendix D. Assumptions and open risks

**Assumptions (points the answers leave open).**
- Assumes the household-use exemption does not cover a household employing a driver, so the employer is a controller (D1; ML:L285, L287 *verified*, analysis). If not: obligations fall away, but the red lines stay as product rules (X2; RL tests).
- Assumes the draft PDP Bill 2023 is enacted close to its reported shape (D2, D7). If not: notices, lawful-basis records and breach timing are re-checked against the enacted text (L-1).
- Assumes Play accepts a household employer as `enterprise_management` (D9). If not: direct download (A12), and the Play package (PRV-021) is not used (L-3).
- Assumes drivers are adults, with an age check (PRV-025). If not: the stream is refused or limited (D7).
- Assumes a relay is needed for phone-to-phone mirroring (D1, D5). If not: PRV-023 applies only to the payment rails (A5, L-6).
- Assumes the anonymous league is computed without any identifier reaching a server (RL7). If not: the league needs its own lawful-basis record and DPIA-style review (i).

**Open items the decision record does not settle** (raised by the successor; not decisions):
- O-1: the ordering guard is now PRV-029 (R1, the ledger's verdict). B3.5's other clause, "plus family-member consent" (PL:L445), is not carried. Needs a decision, P08 or the user: ST's D3 logs only the driver's consent, and D1's roles name no family-member consent.
- O-2: the league's minimum group size. EI:L715 says k ≥ 20; ML:L428 says groups of up to 10; ST:L46 gives no number.
- O-3: B4.2's minimised view (PL:L465; EI:L729) is moved to later as PRV-031. Needs a decision, P08 or the user, because ST does not make the choice:
  - D1 scopes the delegate by record type, not by field;
  - the ledger's change names a "relief driver", which is not one of D1's three roles;
  - stripping coordinates and route would empty the "trips" the ledger says a family viewer sees.

  Role-scoped reads are carried in PRV-002.
- O-4: whether the employer may request location on demand during a shift. EMS had no "locate now" (EI:L242). RL1 covers only off-duty time.
- O-5: B3.11's "deletion anonymises PII rows while operational rows survive" (PL:L451; EI:L715) is moved to later as PRV-030. Needs a decision, P08 or the user, because it conflicts with RL9 and D5 (ST:L48, L63): their retention limits are enforced by automatic deletion, while anonymised operational rows would outlive the limit.
- O-6: first-party telemetry, crash reports and pseudonymised pay export, all later (PL:L327; GS:L68, L87).
- O-7: who receives a breach notice in Pakistan before a Commission exists, and how long breach records are kept (PRV-019).
- O-8: retention of selfies; ST gives none (A10 lists none).
- O-9: RL10 (no location older than 90 days readable) against the 2-year deduction record (A10). The location part of a deduction's evidence becomes unreadable after 90 days while the pay record stands (*inferred*; see the closing message).

**Legal and policy risks** (certainty as the learner gave it; ST:L147-155):
- L-1: the PDP Bill may be enacted with different text (consent-only grounds, a different fine, stricter localisation). Low certainty, from secondary sources [5].
- L-2: whether pay deductions are lawful under the Punjab and ICT domestic-workers Acts and wage law (A8; EI:L679). Unknown.
- L-3: whether Play accepts a household employer as "enterprise management". Medium (H20; ML:L273, L471).
- L-4: whether biometric face matching is accepted in Pakistan as drafted, and in Apple and Play review (A9). Medium.
- L-5: the elements of PECA s. 24 (monitoring limb) and s. 3 ("dishonest intention") were not read. Residual risk unknown.
- L-6: money-holding regulation (A5) is outside this domain and goes to P07/P09.

**Learning gaps, each an open risk** (ST:L157-167): G-1 ICO monitoring guidance; G-2 PECA operative text; G-3 PDP Bill text; G-4 domestic-workers Acts text; G-5 Hoepman, NIST PF 1.0, NISTIR 8062; G-6 EDPB 01/2022 on access; G-7 no privacy-law course; G-8 US monitoring statutes; G-9 Apple Core Location docs; G-10 Google's Jan 2027 preview and the Device and Network Abuse policy.

**Claims that need device evidence** (DOC §6 L157; ST:L169-171):
- F-1: whether foreground-service location inside the shift window, and the compaction ratio, meet battery and storage targets on drivers' own Android phones. Open for the build and field test.
- F-2: false rejects of on-device face matching (ML:L104 *verified*: lockouts reported by nearly half of 150 surveyed drivers). Open for the field test.

## Journal (decisions / ruled out / corrections)

- Decisions: none taken by the successor. All are from ST D1-D9, copied without change.
- Ruled out: adding decisions for the P28-owned ledger rows that ST does not cover. These are listed as O-1 to O-9 instead.
- Corrections: none. One tension was found (O-9) and reported in the closing message; it is not changed.
- Repair (review P12, finding B-PRV-1, one round):
  - B3.5/DNP-15 is carried as PRV-029, R1, as the ledger's verdict.
  - B3.11 (anonymise on delete) becomes PRV-030 and B4.2 (minimised view) becomes PRV-031, both later: needs a decision, P08 or the user (O-5, O-3).
  - No decision was added.
- Process: one drafting pass, no helper (the orchestrator's message overrides brief §7). Source lines EI and ML were read directly in this run.

DONE 2026-12-05 16:57:03 +05:00 (repair B-PRV-1)
