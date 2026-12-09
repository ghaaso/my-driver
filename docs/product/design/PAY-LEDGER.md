# PAY-LEDGER: payroll, pay release, advances, expenses, confirmed deductions and money held

Design paper of brief P26 (`archive\docs\plan\briefs\P26-step2.md`), id prefix `PAY-`. Machinery only (X1): no screen is designed; screens are named only as consumers.

- **Who wrote it.** The successor of the learner P26 (kind analyse, Opus). The decisions are the learner's, fixed in `archive\.harness\P26-STATE.md` (D1-D17, its "Requirements in outline", "Proposals" and "Open risks"); this paper changes none of them. The successor has no learned state, so nothing here is a decision that is not in that file. Where a decision reads "X unless the EMS rules show Y", the R-4 reading pass (section 5) applies the condition as written and says which branch held.
- **What was read.** The brief §1-§9; the state file in full; the learning record `docs\learning\P26-learning-record.md` in full (numbers in [n]); `docs\plan\product-timeline.md` L15-94 (the user's words and answers A1-A12, X1-X3) and the §6.5.7 lines on R-4 (by search); `archive\docs\product\reviews\P11-ledger-gap-review.md` L70-80 (R-4); `docs\product\EMS-GAP-SCAN.md` L40-84 and L187-202 (the P26-owned rows, §3.8); `docs\product\EMS-PORT-LEDGER.md` (every row whose owner is P26, by search). The R-4 helper's extract (`archive\.harness\units\P26-R4-ems-money.md`) is section 5's input.
- **Not read** (inputs of brief §3 left to their rows): `archive\docs\plan\work\replan\domains-ei.md`, `domains-ml.md`, `timeline-partD.md`, and the two long sources behind them. The port ledger and gap scan are both DONE and carry the EMS rows that the maps point to, so this paper cites their rows (brief §3, fourth bullet). The market-landscape side (ML) is therefore cited only through those rows. This is a caveat for P08.
- **Marks** (DOC §6 L155): `web` = a learning-record number (the learner's study of fetched public pages, read second-hand through helpers [record L6, L155]); `verified` = a project or EMS line read by this session or quoted verbatim by its R-4 helper; `inferred` = reasoned, not read.
- **The user's words outrank this paper.** The answers this paper rests on: A1 (Pakistan, PKR), A5 (the app holds and pays money; rewards employer-funded), A7 (data on phones, no third-party cloud APIs, payment rails the one outside connection), A8 (flag with evidence, employer confirms the deduction, driver notified with full explanation, no explanation path inside the app), A10 (pay records 2 years on the phones), A11 (Rust core), X1-X3 (`docs\plan\product-timeline.md:81-93`).

## 1. The problem

The user's answer A5 is "Yes, the app will hold and pay money ... The EMS workshop 1, the pay releasing and the payrolls, etc. They're part of the SOPs and workflows" (`docs\plan\product-timeline.md:71`, verified). The app must therefore run a household's payroll for its driver, release pay, grant and recover advances, reimburse expenses, post deductions only on the employer's confirmation (A8, `product-timeline.md:84`), pay employer-funded rewards (A5, L81), and hold money in between, while the data lives on the phones (A7, L83) and records are kept 2 years (A10, L86).

EMS gives a strong base and leaves the hardest parts open:
- **Ported from EMS** (owner P26 in the port ledger, verified): the append-only staff ledger with five kinds, sign from the kind, integer minor units, void plus re-log (`EMS-PORT-LEDGER.md:337` S10-24; `EMS-GAP-SCAN.md:46` G-06, L49 G-09); earned-wage advances (`EMS-PORT-LEDGER.md:338` S10-25; `EMS-GAP-SCAN.md:51-53` G-11 to G-13); the PaymentRail seam with exactly-once disbursement (`EMS-PORT-LEDGER.md:434` B2.8; `EMS-GAP-SCAN.md:54` G-14); idempotent money writes, freeze, revisions and reason-required corrections (`EMS-PORT-LEDGER.md:49` RK-05, L427-432 B2.1-B2.6); the worker reads their own ledger (L411 B1.7); disbursement only of what a manager approved (L419 B1.15); fact date vs audit time (L444 B3.4; `EMS-GAP-SCAN.md:47` G-07).
- **Not in EMS** (`EMS-GAP-SCAN.md:191-198`, verified as the scan's statement, itself `inferred` from absence): no per-driver pay rate, no computation of earned wages or deductions, no settlement run, no real rail (`ManualCashRail` only), no payslip, no tax handling, no approver beyond one manager role, and no rule for the app holding anyone's money. Item 8 calls custody "the biggest new-for-My-Driver area under A5 and A8" (L198).
- **A conflict to carry.** EMS has no penalty kind because "wage deductions are legally constrained in Sindh" (`EMS-PORT-LEDGER.md:415` B1.11); A8 requires an employer-confirmed deduction. The port ledger keeps the rule as "no automatic deduction, ever" and carries the legal check as an open risk (L415; `EMS-GAP-SCAN.md:46` G-06). This paper does the same (D11, appendix D).

## 2. The design (decisions D1-D17, as fixed in the state file)

Each decision gives the choice, the reason, the EMS rows it ports, and its marks. The line numbers after "State" are in `archive\.harness\P26-STATE.md`.

### 2.1 The ledger core

**D1. Double-entry ledger, typed accounts, atomic transactions** (State L12-21).
- Every money event is a transaction of two or more entries summing to zero. Each account has one of five types: asset, liability, equity, income, expense. Clients create transactions, never bare entries. Balances come from cumulative debit and credit totals per account, never from a writable balance column.
- Rejected: single-entry balance columns (they drift and cannot be reconciled [1, 22]); signed amounts without a type (they cannot make two balances rise together [15]).
- Why: [1, 3, 4, 8, 22] `web`. EMS's staff ledger is single-entry with a kind deciding the sign (`EMS-GAP-SCAN.md:46` G-06, verified); its balance is a signed sum computed in one place (L50 G-10). D1 keeps the one-place rule and the derived balance and adds the second leg. EMS's own exporter already maps each kind onto a balanced double-entry template (Dr wages_expense Cr wages_payable; advance Dr staff_advances Cr cash; debit adjustment Dr wages_payable Cr staff_deductions; "every move must balance", `EMS-GAP-SCAN.md:66` G-26, verified as the scan's quote), which D1 makes the ledger itself rather than an export.

**D2. Append-only; corrections by reversal** (State L23-30).
- Posted entries are never edited or deleted. A correction is a reversal transaction that references the original and keeps its date, followed by a new correct transaction.
- Rejected: replacement (it destroys the history a driver was notified of, A8); difference adjustment (it hides which deduction was undone and needs a parallel model).
- Why: [5, 8] `web`; A8 needs explicit cancel lines [8]. EMS's void plus re-log (`EMS-GAP-SCAN.md:49` G-09: reason ≤ 512, voided_by, voided_at, a second void is a no-op keeping the first reason) is the same idea with a flag; D2 writes the void as a reversal transaction, so nothing is mutated. EMS's event date vs creation time (L47 G-07; `EMS-PORT-LEDGER.md:444` B3.4) is kept: the reversal keeps the original's date, and periods read the event date. `verified` for the EMS rows; the mapping is `inferred`.

**D3. Money as integers in minor units** (State L32-41).
- Amounts are unsigned 64-bit integers in paisa (asset scale 2) with an explicit currency code; one currency per ledger, PKR only at R1 (A1); no floating point anywhere; a split (instalments, pro-rating) gives the remainder to the last part, so the parts always sum to the whole.
- Rejected: scale 0 (the scale cannot be raised later without a new ledger [4]); decimal or float types.
- Why: [4, 8, 11] `web`; the remainder rule is `inferred` (PoEAA ch. 18 unread, record L151). EMS uses integer minor units with the unit from the tenant currency (`EMS-PORT-LEDGER.md:443` B3.3) but hard-codes "PKR" in places (`EMS-GAP-SCAN.md:55` G-15, do not port) and rounds three different ways, so a phone preview can differ from the stored bill by 1 paisa (L65 G-25). D3's one integer rule in the shared Rust core answers G-25's recommendation (L65: "One integer rounding rule in the shared Rust core, used by app and server").

**D4. Idempotent postings with client-made ids** (State L43-53).
- Every transaction carries a 128-bit time-based id made on the phone that originates it and stored locally before it is sent. A replay returns "exists" and counts as success; the same id with different fields is a fault; an id whose first attempt failed for a transient reason is never reused (a new attempt gets a new id). Deductions, advances and releases each carry the id of the event that caused them (a flag, a pay run).
- Rejected: server-issued ids (no always-on server, A7); random UUIDs (they lose ordering [4]).
- Why: [4, 6] `web`. Phones that sync late (A7, A10) make replays the normal case. EMS ports: idempotent payments with a client id, `replayed:true`, 409 on a reused key with another amount (`EMS-PORT-LEDGER.md:430` B2.4); the key bound to its fields and reused on retry, never minted per attempt (L431 B2.5); deterministic ids for derived rows, `uuid5(shop, worker, day)` for daily-wage accrual (L408 B1.4). `verified`. Deriving a deduction's id from its flag id (D11) is the same deterministic-id idea.

### 2.2 Two books and where they live

**D5. Two books, linked** (State L55-71).
- **The household pay book** (the employer's view): Wages expense, Rewards expense and Reimbursed-expense expense; Wages payable to the driver; Advances receivable from the driver; Expense float with the driver; Deductions recovered; Employer funds in wallet.
- **The wallet book** (the money holder's view): employer wallet and driver wallet (liabilities); in-flight clearing, suspense and fees; the pooled custodian account (asset).
- Every pay-book line that moves money posts in one linked, atomic chain with its wallet-book transfer.
- Rejected: one mixed book (the employer's asset is the holder's liability [2, 3]); a wallet book with no pay book (no payslip or advance trail).
- Why: [2, 3, 4, 10, 14] `web`. Condition as written: "Pay-book accounts follow the EMS staff ledger's account set unless the EMS rules show a different set; then the EMS set is used with this typing." Branch: section 5.

**D6. Where the money and the wallet book live** (State L73-83).
- The app holds money (A5) only through a licensed custodian partner's pooled, segregated account. The custodian's account is the truth for the total; the wallet book is the truth for who owns what. Where the partner offers per-customer sub-accounts or virtual accounts, those are the wallet book and the product runs no money server; otherwise the wallet book is one small server-held dataset (fixed-size transfer records), the one server exception to A7.
- Rejected: the product holding money in its own account (commingling, unlicensed, a Synapse-type loss [15, 22]); the wallet book kept only on phones (a pool shared across households cannot be reconciled daily from scattered phones [12, 13, 15]).
- Why: [12, 13, 14, 15, 16] `web`. EMS has no custody rule (`EMS-GAP-SCAN.md:198`, verified as the scan's statement).
- Rail: the custodian and its rail are chosen by P07/P09 (A7) through a rail-neutral interface modelled on EMS PaymentRail, "unless the EMS rules show a different payout interface". Branch: section 5.

**D7. The household pay book lives on the phones** (State L85-95).
- The pay book is replicated on the employer's devices and the driver's phone. Entries form a grow-only set keyed by id, so replicas merge by union. Rules that need one view (no overdraft, resolve-once of a pending item, the period close) are enforced by the household's designated posting device, the employer's primary device. Other devices propose; the poster posts. Accounts carry a version for optimistic checks at the poster.
- Rejected: multi-writer with locks (cannot work offline); server-authoritative (breaks A7).
- Why: [4, 6, 15] `web`. If the employer's device is lost, recovery is from the replicas plus the wallet book; the architecture is P09's. EMS serialises every money decision with a per-shop advisory lock (`EMS-GAP-SCAN.md:56` G-16, owner architecture: "One writer per household ledger is needed on phones too; Postgres locks are not portable"); D7's single posting device is that one writer. EMS's "lock write paths before a metric drives pay" (`EMS-PORT-LEDGER.md:417` B1.13) is met because only the poster posts. `verified` for the rows; the mapping is `inferred`.

### 2.3 Pay run, release, deductions

**D8. Payroll run and pay release are two-phase** (State L97-107).
- A pay run for a period computes each component, writes the payslip and posts gross to Wages payable. Release creates a pending transfer from the employer wallet to the driver wallet, reserving the net. On the employer's release the pending is posted; if cancelled it is voided. A **hold** is a pending item left open with a reason code and a maximum age, after which the employer is prompted. A partial release posts part; the rest goes back to payable.
- Rejected: direct one-step payouts (no hold, no void, no reserve); holds by editing a status column.
- Why: [3, 4, 9, 10, 14, 19] `web`; D8 rests on wallet-product holds and two-phase transfers, not on payroll vendors (learning gap, State L220).
- Condition as written: "Defaults: monthly period, with weekly allowed, unless the EMS rules show another period or release workflow." Branch: section 5.
- EMS rows carried whatever the branch (verified, owner P26): a pay run is idempotent per household and period (`EMS-PORT-LEDGER.md:141` S3-13); a late correction produces a numbered revision, never an overwrite (`EMS-GAP-SCAN.md:44` G-04; `EMS-PORT-LEDGER.md:153` S3-25); disbursement executes only what was approved (L419 B1.15); a money write against a settled period is refused and corrections are new events (L216 S5-19); the pay document carries the evidence flags (`EMS-GAP-SCAN.md:42` G-02); a period touched by late-synced data is flagged stale (L45 G-05); rates are snapshotted onto the document (L64 G-24); minutes are carried and rounded once in the pay calculation (L43 G-03, L65 G-25). Each of these fits inside D8 as an implementation of "computes each component" and "writes the payslip"; none changes it (`inferred`).

**D9. Gross-to-net order and the floor** (State L109-117).
- Order: gross (base pro-rated by attendance, overtime, allowances, rewards), then statutory deductions (none at R1 unless Pakistani law requires; open risk), then advance recovery, then employer-confirmed deductions (A8), then net.
- A per-period **deduction floor** (net never below a configured share of gross or a legal minimum) applies to the A8 deductions and to advance recovery; the excess carries forward as a receivable. Each deduction line keeps its legal basis: statute, contract term, written consent, or employer confirmation with evidence.
- Rejected: unlimited deductions (UK law and minimum-wage logic cap them [11]; the Pakistani rule is unstudied); driver-side netting outside the ledger.
- Why: [9, 10, 11, 19] `web`. Condition as written: "This applies unless the EMS rules show a different order or floor." Branch: section 5.

**D10. Advances** (State L119-125).
- An advance is a linked chain: employer wallet to driver wallet, plus Advances receivable in the pay book. It is recovered by a fixed instalment schedule recorded at grant time and posted in each pay run within the D9 floor. On leaving, the balance is recovered from final pay first; any remainder stays a receivable the employer settles outside the app.
- Rejected: free-form "loan" notes with no schedule.
- Why: [9, 11, 19] `web`. Condition as written: "Applies unless the EMS rules show other advance limits or recovery terms." Branch: section 5.

**D11. Deductions on the employer's confirmation (A8)** (State L127-134).
- A flag (for example a fuel gap) creates a **proposed deduction** carrying the evidence reference; it is not a ledger entry. The employer confirms, and a deduction transaction posts against Wages payable or the next run; its id is derived from the flag id, so a repeat confirmation is idempotent. The driver is notified with the entry id, amount, evidence and the explanation text. A withdrawal after posting is a reversal (D2), also notified. There is no driver explanation path (A8).
- Rejected: auto-deduction without confirmation (A8 requires the confirm step).
- Why: [4, 6, 8, 11, 19] `web`; A8 (`product-timeline.md:71, 84`, verified). The labour-law check is an open legal risk, not a block (A8).
- EMS rows (verified): in EMS the A8 deduction is the `adjustment_debit` kind with employer confirmation (`EMS-GAP-SCAN.md:46` G-06); every row carries a mandatory human note shown to the worker (L48 G-08), which D11's explanation text and D15's reason code serve; approval re-checks only "never more than the balance owed", the "same shape as A8's employer confirmation" (L53 G-13); B1.11's "no automatic deduction, ever" (`EMS-PORT-LEDGER.md:415`) is exactly D11's rejected option. EMS's message rule "gain-framed only, never loss-framed" meets A8's full explanation in the port ledger's conflict C-02 (`EMS-PORT-LEDGER.md:264`), which P27 owns; D11 follows A8.

**D12. Expenses and the float** (State L136-142).
- The employer funds an expense float, an imprest balance on the driver. The driver records each expense with evidence; an approved expense clears the float; an out-of-pocket expense is reimbursed in the next run. An unexplained float balance after the period ages as a clearing item and feeds the A8 flag path.
- Rejected: reimbursements outside the ledger.
- Why: [5, 13, 15] `web`. Condition as written: "Applies unless the EMS rules show a different expense flow." Branch: section 5. Port-ledger rows that this flow serves (verified): expense claims beyond fuel (tolls, parking, car wash) on the same ledger and receipt pipeline (`EMS-PORT-LEDGER.md:373` S11-19, new for My Driver); fuel rate per km and advance policy as employer settings (L306 S9-05); one writer plus revisions for every fuel claim or expense figure (L427 B2.1); an approved claim frozen, an employer correction needing a reason (L428 B2.2).

**D13. Rewards** (State L144-147).
- Rewards are employer-funded (A5): a Rewards expense in the pay book, paid in the pay run or released at once through D8. The product never funds a reward.
- Why: A5 (`product-timeline.md:81`, verified), [9] `web`. Reward rules themselves are P27's (`EMS-PORT-LEDGER.md:412-413` B1.8, B1.9 owner P27); this paper only books and pays them.

### 2.4 Integrity, audit, retention, limits

**D14. Integrity checks and reconciliation** (State L149-160).
- Pay book, per household: debits equal credits; payable, float and clearing accounts age; every flag and pay run has its transaction (completeness).
- Wallet book, daily: wallet balances + suspense + in-flight = custodian balance; unknown inflows go to suspense; returns link to their originals; fees post when charged; expected payments are recorded before top-ups.
- Why: [5, 13, 14, 15] `web`. The textbook bank-reconciliation procedure and FCA ch. 10 detail are learning gaps (State L221-222). EMS's daily ledger-chain verify and its 12 issue kinds (`EMS-PORT-LEDGER.md:332` S10-19; `EMS-GAP-SCAN.md:58` G-18) are tamper checks on the chain; see fault F-1 in section 7.

**D15. Audit trail and evidence links** (State L162-165).
- Every transaction records actor, device, source event id, reason code, evidence references, the legal basis for a deduction, and a signature by the originating device's key. Payslips are generated from the ledger and never stored as separate truth.
- Why: [7, 8, 17, 20] `web`; device keys are `inferred` and tie to P22. EMS rows served (verified): the mandatory human note (`EMS-GAP-SCAN.md:48` G-08); voided_by and reason (L49 G-09); the worker reads their own ledger with voided rows struck through and the reason shown (`EMS-PORT-LEDGER.md:411` B1.7); the driver-facing earnings data (L372 S11-18; the screen is X1). EMS's "a human decides pay" (`EMS-PORT-LEDGER.md:413` B1.9) and the defect list of G-15 (`EMS-GAP-SCAN.md:55`: `actor="auto"` into a foreign-key column, no system actor) mean the actor field needs a defined system actor for scheduled runs (`inferred`; a detail of D15, not a new decision).

**D16. Retention and compaction on phones (A10)** (State L167-172).
- Pay records are kept 2 years (A10) on the phones as fixed-size entries. At each period close a closing-balance transaction is carried forward, so closed periods can move off the phone and be fetched on demand. Nothing is deleted inside retention.
- Rejected: deleting old entries without a carried-forward balance.
- Why: [4, 7, 20] `web`; A10 (`product-timeline.md:86`, verified). The Pakistani legal retention period is unknown (open risk); UK figures are 3 and 6 years [18, 19].

**D17. Negative balances** (State L174-178).
- Driver and employer wallets never go below zero; the check counts pending items. A payout is limited to the available balance. A shortfall is never covered from another customer's funds; it goes to a loss or reserve account.
- Why: [4, 6, 14, 15] `web`. EMS's "never render a negative" on the advance screen (`EMS-PORT-LEDGER.md:265` S7-11) is the display side of the same rule (the screen is X1).

## 3. From the learning

Each main choice and the learning-record numbers it rests on (`docs\learning\P26-learning-record.md`, "What I now hold" L36-144; resources L14-32).

| Choice | Record numbers | What they give |
|---|---|---|
| D1 double entry, typed accounts | 1, 3, 4, 8, 22 | five types and the effect table [1, 3]; transactions not entries [4]; balances derived [4, 15]; drift of balance columns [22] |
| D2 reversal corrections | 5, 8 | reversal keeps the original date and attaches to the event [5]; the three correction strategies [8] |
| D3 integer minor units | 4, 8, 11 | asset scale, never float, pick the scale generously [11]; Money type [8] |
| D4 idempotent client ids | 4, 6 | `exists`, mismatch, `id_already_failed` [8]; key rows and foreign side effects [8, 9] |
| D5 two books | 2, 3, 4, 10, 14 | the perspective decides the type [2]; the pooled account [14]; linked chains [10] |
| D6 custodian pool | 12, 13, 14, 15, 16 | FBO truth split [14]; UK segregation law [15]; wallet holds [16]; provider liability [21] |
| D7 phones, one poster | 4, 6, 15 | optimistic versions [12]; idempotency on replay [8] |
| D8 two-phase release | 3, 4, 9, 10, 14, 19 | pending, post, void, expire [6]; holds with release and a maximum [16]; payday duties [18] |
| D9 order and floor | 9, 10, 11, 19 | gross-to-net [17]; deduction order [18]; lawful deductions and caps [19] |
| D10 advances | 9, 11, 19 | advances as fixed deductions in a written statement [19] |
| D11 confirmed deductions | 4, 6, 8, 11, 19 | events linked to entries [5]; lawful bases [19] |
| D12 expense float | 5, 13, 15 | clearing accounts zero at steady state [13] |
| D13 rewards | 9 | employer expense entries [17] |
| D14 reconciliation | 5, 13, 14, 15 | completeness, timeliness, suspense, expected payments [13]; daily invariant [14]; segregation reconciliations [15] |
| D15 audit trail | 7, 8, 17, 20 | source documents and audit trail [3, 20]; control accounts [3] |
| D16 retention, compaction | 4, 7, 20 | closing entries [3]; records kept 3 and 6 years in the UK [18, 20] |
| D17 no negative | 4, 6, 14, 15 | balance limits counting pending [7]; shortfalls never from other customers [14] |

The first column of numbers is the state file's own "Reason" list for each decision (resource numbers, table L14-32); the third column names the "What I now hold" items (L38-144) that state the point. Every learning item is `web`, read second-hand through fetch helpers (record L155), with one jurisdiction (the UK) studied in depth (record L113-126, L152).

## 4. Proposals (X3, not applied)

From the state file (L210-213), written as proposals because each would change an answer or a requirement:
- **P-1. Record-only wallet book at R1 if no custodian is contracted.** The employer pays through an outside rail, and the app records the payout as an external settlement with a reference; holding money comes later. This would change A5 for R1, so it needs the user's word.
- **P-2. A legal default for the deduction floor before any A8 deduction ships**, for example net never below the provincial minimum wage, set by the legal review.

Related, not this paper's: the gap scan's Proposal 1, anchoring the money chain by sending the period-close head hash to the other party's phone instead of email (`EMS-GAP-SCAN.md:249`, "Needs P26/P09 to decide the channel"). The state file has no decision on the chain (fault F-1, section 7), so this paper neither adopts nor rejects it.

## Appendix A. Requirements

Release R1 or later. Source: the state file's line, learning numbers, and the EMS row that the requirement ports (verified rows only). Depends on: user answers (A-ids) or other ids.

| Id | Requirement (one testable sentence) | Release | Source (path:line) | Depends on |
|---|---|---|---|---|
| PAY-001 | Each household has a double-entry pay book whose accounts are typed (asset, liability, equity, income, expense) and whose transactions are atomic and sum to zero. | R1 | `archive\.harness\P26-STATE.md:12-21`, [1, 3, 4]; `EMS-GAP-SCAN.md:66` (G-26) | A5 |
| PAY-002 | Every balance is derived from entries; no writable balance exists. | R1 | `archive\.harness\P26-STATE.md:17`, [1, 22]; `EMS-GAP-SCAN.md:50` (G-10) | PAY-001 |
| PAY-003 | Posted entries are never edited or deleted; a correction is a reversal referencing the original and keeping its date. | R1 | `archive\.harness\P26-STATE.md:23-30`, [5, 8]; `EMS-GAP-SCAN.md:49` (G-09), L47 (G-07) | A8, PAY-001 |
| PAY-004 | Amounts are unsigned 64-bit integers in paisa with a currency code, and every split gives its remainder to the last part. | R1 | `archive\.harness\P26-STATE.md:32-41`, [4, 11]; `EMS-PORT-LEDGER.md:443` (B3.3); `EMS-GAP-SCAN.md:65` (G-25) | A1, A11 |
| PAY-005 | Transactions carry client-made 128-bit time-based ids; a replay returns exists and counts as success; the same id with other fields is a fault; an id is never reused after a transient failure. | R1 | `archive\.harness\P26-STATE.md:43-53`, [4, 6]; `EMS-PORT-LEDGER.md:430-431` (B2.4, B2.5), L408 (B1.4) | A7 |
| PAY-006 | The pay book is replicated on the employer's devices and the driver's phone and replicas merge by union of ids. | R1 | `archive\.harness\P26-STATE.md:85-95`, [4, 6, 15] | A7, PAY-005 |
| PAY-007 | One designated posting device per household enforces no-overdraft, resolve-once and the period close; other devices only propose. | R1 | `archive\.harness\P26-STATE.md:89-90`, [15]; `EMS-GAP-SCAN.md:56` (G-16) | A7, PAY-006 |
| PAY-008 | A pay run per period produces payslip lines from the ledger, is idempotent per household and period, and re-runs as a numbered revision; the default period is the one section 5 records for D8. | R1 | `archive\.harness\P26-STATE.md:97-103`, [9, 10]; `EMS-PORT-LEDGER.md:141` (S3-13), L153 (S3-25); `EMS-GAP-SCAN.md:41` (G-01), L44 (G-04) | A5 |
| PAY-009 | Release is two-phase: the net is reserved as a pending transfer that is posted, partly posted (rest back to payable), voided, or held with a reason and a maximum age. | R1 | `archive\.harness\P26-STATE.md:100-102`, [3, 4, 14]; `EMS-PORT-LEDGER.md:419` (B1.15) | A5, PAY-008, PAY-016 |
| PAY-010 | Gross-to-net follows the D9 order, applies a configurable deduction floor to advance recovery and A8 deductions, carries the excess forward, and stores each deduction's legal basis. | R1 | `archive\.harness\P26-STATE.md:109-117`, [9, 11, 19] | A8, PAY-008 |
| PAY-011 | Advances follow D10 as section 5 records its branch (limits and recovery terms), and are booked as a linked wallet transfer plus Advances receivable. | R1 | `archive\.harness\P26-STATE.md:119-125`, [11, 19]; `EMS-GAP-SCAN.md:51-53` (G-11 to G-13); `EMS-PORT-LEDGER.md:338` (S10-25) | A5, PAY-010 |
| PAY-012 | A flag creates a proposed deduction with evidence; only the employer's confirmation posts it, with an id derived from the flag id; the driver is notified with entry id, amount, evidence and explanation. | R1 | `archive\.harness\P26-STATE.md:127-134`; `product-timeline.md:71, 84` (A8); `EMS-GAP-SCAN.md:46` (G-06), L48 (G-08), L53 (G-13) | A8, PAY-005 |
| PAY-013 | Withdrawing a confirmed deduction posts a reversal and notifies the driver. | R1 | `archive\.harness\P26-STATE.md:131`, [8] | A8, PAY-003 |
| PAY-014 | The employer funds an expense float; expenses are recorded with evidence and approved; an approved expense clears the float; out-of-pocket expenses are reimbursed in the next run; unexplained float ages as a clearing item. | R1 | `archive\.harness\P26-STATE.md:136-142`, [5, 13]; `EMS-PORT-LEDGER.md:373` (S11-19), L427-428 (B2.1, B2.2) | A5, A8 |
| PAY-015 | Rewards are booked as employer Rewards expense and paid in the run or released at once; the product never funds a reward. | R1 | `archive\.harness\P26-STATE.md:144-147`; `product-timeline.md:81` (A5) | A5, PAY-009 |
| PAY-016 | A wallet book of employer and driver wallets is backed by a licensed custodian's segregated pool. | R1 (or proposal P-1) | `archive\.harness\P26-STATE.md:73-82`, [12, 13, 14, 15] | A5, A7 |
| PAY-017 | Payouts go through a rail-neutral payout interface (the PaymentRail port) that forwards the idempotency key and leaves no money row on failure. | R1 | `archive\.harness\P26-STATE.md:83`; `EMS-PORT-LEDGER.md:434` (B2.8); `EMS-GAP-SCAN.md:54` (G-14) | A7, PAY-005 |
| PAY-018 | The wallet book is reconciled daily: wallets + suspense + in-flight = custodian balance; unknown inflows to suspense; returns linked; fees posted when charged; expected payments recorded first. | R1 | `archive\.harness\P26-STATE.md:154-159`, [5, 14, 15] | PAY-016 |
| PAY-019 | Each household's pay book is checked for balance, for the age of clearing items and for completeness (every flag and pay run has its transaction). | R1 | `archive\.harness\P26-STATE.md:150-153`, [5, 13] | PAY-001 |
| PAY-020 | Every transaction records actor, device, source event id, reason code, evidence references, the legal basis of a deduction and a signature by the originating device's key. | R1 | `archive\.harness\P26-STATE.md:162-165`, [7, 8, 17, 20]; `EMS-GAP-SCAN.md:48` (G-08) | A8, P22 |
| PAY-021 | Each period close posts a carried-forward balance; pay records are kept 2 years; closed periods can leave the phone and be fetched on demand. | R1 | `archive\.harness\P26-STATE.md:167-172`; `product-timeline.md:86` (A10) | A10, PAY-007 |
| PAY-022 | No wallet goes below zero counting pending items, and a payout never exceeds the available balance. | R1 | `archive\.harness\P26-STATE.md:174-178`, [4, 14] | PAY-016 |
| PAY-023 | Statutory deductions (tax, social security) are a pluggable rule set. | later | `archive\.harness\P26-STATE.md:206`; `EMS-GAP-SCAN.md:196` | Pakistani law (appendix D) |
| PAY-024 | Ledgers support more than one currency. | later | `archive\.harness\P26-STATE.md:207`, [11] | A1 |
| PAY-025 | A server copy of pay records is kept for 2-3 years (A10 long-term goal). | later | `archive\.harness\P26-STATE.md:208`; `product-timeline.md:86` | A10, A7 |
| PAY-026 | Posted pay-book transactions are hash-chained per household in EMS's pinned form: SHA-256(version‖payload‖prev), a genesis of 64 zeros, a positional JSON array without ASCII escaping (Urdu), UTC times to 6-digit microseconds, a gapless per-household sequence and a version tag. Because corrections are new reversal transactions (D2), the chain holds only creations; G-17's void event has no use here. | R1 (the ledger's verdict) | `EMS-GAP-SCAN.md:57` (G-17, port with changes: Rust `sha2`/`serde_json`, pinned form and version tag kept); `EMS-PORT-LEDGER.md:340` (S10-27, port as is), L45 (RK-01), L66 (MV-5); `archive\.harness\P26-STATE.md:23-30` (D2) | A5, PAY-003, PAY-007 |
| PAY-027 | A chain verify recomputes the chain and reconciles it with the pay book, reports EMS's issue kinds, reports orphans loudly when the subject is empty, runs under the household's single writer, and runs daily. | R1 (the ledger's verdict) | `EMS-GAP-SCAN.md:58` (G-18, port as is); `EMS-PORT-LEDGER.md:332` (S10-19, port as is); the single writer is the posting device (`archive\.harness\P26-STATE.md:89`; lock form per `EMS-GAP-SCAN.md:56`, G-16, architecture) | PAY-026, PAY-007 |
| PAY-028 | Verification compares the current chain with an earlier kept head hash, weekly and monthly, and the paper's records state the honest limit that a cut tail otherwise still verifies. | R1 (the ledger's verdict) | `EMS-GAP-SCAN.md:60` (G-20, port as is) | PAY-026; where the kept head lives is PAY-029 |
| PAY-029 | The chain head is anchored outside the posting device through a channel with no third-party API (EMS mailed it daily). | later: needs a decision: P08 or the user | `EMS-PORT-LEDGER.md:387` (S12-08, "an anchor channel that does not depend on a third-party API"), L45 (RK-01, "the emailed anchor ... re-decided"); `EMS-GAP-SCAN.md:59` (G-19, later, architecture), L249 (Proposal 1) | A7, PAY-026 |
| PAY-030 | Daily-wage (dehari) drivers earn through either EMS's per-day accrual (one idempotent earning row per attended day, effective-dated rate, nightly D-1..D-7 rescan, deterministic id) or the pay run's per-period computation (D8, D9). | later: needs a decision: P08 or the user | `EMS-PORT-LEDGER.md:408` (B1.4, port as is, R1); `archive\.harness\P26-STATE.md:97-103` (D8: the pay run posts gross), L110 (D9: base pro-rated by attendance) | A5, PAY-008 |

## Appendix B. Data

| Entity | Fields | Created by | Seen by | Retention suggested |
|---|---|---|---|---|
| Account (pay book) | id, household, type (asset/liability/equity/income/expense), name (D5 set), currency, debits posted, credits posted, debits pending, credits pending, version | the posting device at household set-up | employer, driver | life of the household + 2 years (A10) |
| Transaction | id (128-bit time-based, client-made), entries, event date, created at, state (pending/posted/voided), pending id it resolves, reverses id, cause id (flag, pay run, grant), actor, device, reason code, evidence refs, legal basis, device signature | the originating phone proposes; the posting device posts | employer, driver | 2 years on the phones; then the carried-forward balance (A10) |
| Entry | transaction id, account id, amount (u64 paisa), direction (debit/credit) | inside a transaction only | employer, driver | as its transaction |
| Pay run | id, household, period start/end, cut time and zone, revision number, rate snapshot, component lines, evidence flags, late-data stale flag | the posting device | employer, driver | 2 years (A10) |
| Payslip | generated from the pay run and the ledger; never stored as truth | derived on demand | employer, driver | not stored |
| Advance grant | id, amount, limits checked (section 5), recovery terms (section 5), cause | the posting device on the employer's approval | employer, driver | 2 years after the last recovery |
| Proposed deduction | id, flag id, evidence refs, amount, state (proposed/confirmed/withdrawn) | a flag from P21/P22/P23/P24 | employer; driver only once confirmed (A8) | 2 years (A10) |
| Expense record | id, amount, category, evidence refs, float or out-of-pocket, approval state | the driver's phone | employer, driver | 2 years (A10) |
| Wallet account (wallet book) | id, owner (employer or driver), posted and pending balances, version | the custodian sub-account or the wallet server | the owner; product server only where D6 needs it | the custodian's and the law's terms (open risk) |
| Clearing, suspense, fee accounts | as Account | the wallet book | product server (operations) | the law's terms (open risk) |
| Custodian statement line, expected payment | reference, amount, date, matched transaction id | the wallet book's daily reconciliation | product server (operations) | the law's terms (open risk) |
| Period close | household, period, closing balance per account, carried-forward transaction id | the posting device | employer, driver | 2 years (A10), the closing balance for life |

All fields are `inferred` from D1-D17; the fields named in the EMS rows (event date, void reason and actor, client id, rate snapshot, evidence flags) are `verified` as rows (`EMS-GAP-SCAN.md:42-64`).

## Appendix C. Cloud and device dependencies

| Need | Option without a third-party cloud API | Option with one | Recommendation |
|---|---|---|---|
| Holding money (A5) | none: holding money lawfully needs a licensed custodian (D6) | a licensed custodian's pooled, segregated account | the custodian; it is a payment partner, the one outside connection A7 allows (`product-timeline.md:83`); if none by R1, proposal P-1 |
| Paying out | manual cash recorded through the PaymentRail port (EMS `ManualCashRail`, `EMS-GAP-SCAN.md:194`) | a mobile-money or bank rail behind the same port (`EMS-PORT-LEDGER.md:434` B2.8 names JazzCash, Easypaisa, bank transfer) | the port at R1; the rail is chosen by P07/P09 (D6) |
| The wallet book's store | the custodian's sub-accounts or virtual accounts (no product money server) | — | sub-accounts if the custodian offers them; otherwise one small server dataset of fixed-size transfer records, the one A7 exception (D6), decided by P09 |
| Syncing the pay book between employer and driver | the product's own relay or direct phone-to-phone exchange (P09) | a cloud sync service | none with a third-party API (A7); merge by union of ids (D7) |
| Telling the driver about a confirmed deduction (A8) | delivered at the driver's next sync | Google push | ADR-005 shows the trade-off A7 asks for; until then, next-sync delivery |
| Device signatures (D15) | an on-device key per phone | Play Integrity attestation | on-device keys; Play Integrity skipped unless the architects show skipping costs more (A7); ties to P22 |
| Old periods off the phone (A10) | the other party's phone or the household's own devices hold the archive | cloud storage | P09 decides; no third-party cloud API (A7) |

## Appendix D. Assumptions and open risks

**Assumptions** (points the answers leave open):
- Assumes a licensed custodian partner can be contracted for R1; if not: proposal P-1 (record-only wallet book) needs the user's word, and PAY-016, PAY-018, PAY-022 move to later.
- Assumes the employer's primary device is always the posting device; if not (an employer with two co-equal devices, or a household with two employers): a hand-off rule for the posting role is needed (P09).
- Assumes one driver per household pay book and one employer approver; if a driver works for two households: two pay books, two wallets or one driver wallet credited by two employer wallets (D5 holds per household). EMS had one manager role only (`EMS-GAP-SCAN.md:197`).
- Assumes PKR only at R1 (A1); if not: PAY-024 moves to R1.
- Assumes the driver has a mobile-money or bank account the rail can pay; if not: manual cash through the PaymentRail port, recorded with a reference.
- Assumes the D9 floor's default is set by the legal review (P-2); if not set before R1: no A8 deduction ships with an unbounded amount.
- Assumes reversal-only corrections are acceptable to employers for honest typos (D2); if not: the product would need a pre-post edit window, which D2 leaves only to proposals not yet posted.

**Open risks** (carried from the state file L215-231; none is closed here):
- **R-4** (P11, high): the EMS money and payroll sources were unread. This step's reading pass and its result are in section 5.
- **Pakistani labour law** (open legal risk, certainty unknown): the validity of A8 deductions (EMS: "wage deductions are legally constrained in Sindh", `EMS-PORT-LEDGER.md:415`); domestic-worker wage and deduction rules; minimum wage; statutory deductions; payslip duties; record retention. Only UK law was studied [10, 11].
- **Payments regulation in Pakistan** (open legal risk, certainty unknown): the licence needed to hold and pay money; custodian and rail options; safeguarding duties. Only UK law was studied [12, 13].
- **Learning gaps** (State L220-225): payroll-software hold/release mechanics; the bank-reconciliation procedure; FCA ch. 10 and CASS 15; allocation with remainders (the D3 rule is inferred); a second jurisdiction and the cumulative tax basis; pages read in part and all second-hand.
- **Device behaviour, for the build or field test, not a conclusion** (DOC §6 L157): phones that sync late or never; a lost employer posting device; clock skew affecting time-based ids; storage for 2 years of entries; whether union merge stays correct when a proposal and a period close cross in flight.
- **The single server exception**: D6 may need a small wallet server if the custodian has no sub-accounts (an A7 trade-off, P09).
- **Late data and closed periods** (`EMS-GAP-SCAN.md:45` G-05): offline phones are the normal case; a pay run touched by late data must be flagged; settled by the build's late-sync tests.
- **PAY-029, the chain anchor (moved to later; needs a decision: P08 or the user).** The port ledger requires the emailed anchor to be replaced by a channel with no third-party API (`EMS-PORT-LEDGER.md:387`, S12-08; L45, RK-01), and the state file chooses no channel. Candidates named in the sources, not chosen here: the period-close head sent to the other party's phone (`EMS-GAP-SCAN.md:249`); the integrity paper's witnessed heads (named by the P12 review, B-PAY-1). Until decided, PAY-028's kept head lives only where the pay book lives, so a rewrite of every replica is not detected (G-20's honest limit, `EMS-GAP-SCAN.md:60`).
- **PAY-030, daily-wage accrual (moved to later; needs a decision: P08 or the user).** B1.4 is "port as is, R1" (`EMS-PORT-LEDGER.md:408`), but D8 has the pay run post gross for the period (`archive\.harness\P26-STATE.md:99`) while B1.4 posts one earning row per attended day; the state file does not choose between them. Assumes daily-wage drivers are paid through the period pay run with the base pro-rated by attendance (D9); if per-day accrual is chosen: earning rows post daily, the pay run posts no gross for them, and the late-sync rescan of B1.4 joins G-05.

## 5. R-4 reading pass and the six conditional decisions

**The pass.** One Sonnet `read:` helper (agent type `lean-read`) read the EMS money and payroll ranges that P11's R-4 lists as unread (`archive\docs\product\reviews\P11-ledger-gap-review.md:80`): the EMS jobs service (its start and its tail, skipping three non-money ranges the review lists), the EMS attendance service outside the earlier ranges, the attendance schemas, router and repository (outside the repository's earlier-read middle range), and EMS migrations 0007 and 0008 (EMS code; file locations dropped, P40). Its extract is `archive\.harness\units\P26-R4-ems-money.md` (118 rules, §2; six questions, §3). Below, `J` = the EMS jobs service, `A` = the EMS attendance service, `AS` = the attendance schemas, `AR` = the attendance router, all as read by the helper (`verified` by its read; this session did not open EMS itself). The extract's own limit: the bodies of the advance arithmetic, the payroll job and the EMS payment-rail module sit in ranges P06 had already read and were not re-read (extract L17); for those, the gap scan's rows are cited.

| Decision | Condition as written (State line) | What the EMS lines show | Branch that held | Applied |
|---|---|---|---|---|
| D5 | pay-book accounts follow the EMS staff ledger's account set unless EMS shows a different set (L71) | EMS has five row kinds, not accounts: `LedgerKind = Literal["earning","advance","settlement","adjustment_credit","adjustment_debit"]` (AS:27); the amount is unsigned and the kind gives the direction (AS:25-26); one balance per worker, "positive = the shop owes him" (AS:602-608, AS:655-656). The only account names EMS uses are the exporter's template, wages_expense, wages_payable, staff_advances, cash, staff_deductions (`EMS-GAP-SCAN.md:66`, G-26), each of which is an account of D5's set | **X: D5's set holds.** EMS shows no different account set | The five EMS kinds become transaction types posting into D5's accounts: earning → Dr Wages expense, Cr Wages payable; adjustment_credit → Dr Rewards expense, Cr Wages payable; advance → Dr Advances receivable, Cr Employer funds in wallet; adjustment_debit → Dr Wages payable, Cr Deductions recovered; settlement → Dr Wages payable, Cr Employer funds in wallet (`inferred` mapping, following G-26's template) |
| D6 | a rail-neutral interface modelled on EMS PaymentRail unless EMS shows a different payout interface (L83) | The service takes an injectable rail "Defaulted lazily to manual-cash ... `self._rail = rail or get_payment_rail()`" (A:560-563); an advance records `disbursement_ref` and `disbursement_rail` (AS:696-697) and `failed` is retryable (AS:680-682). The rail's methods are outside the R-4 ranges; the gap scan read them: rail failure leaves the request `failed` with no money row, success writes one row keyed by a pre-minted client id, the rail forwards the idempotency key (`EMS-GAP-SCAN.md:54`, G-14; `EMS-PORT-LEDGER.md:434`, B2.8) | **X: modelled on PaymentRail.** No other payout interface exists in EMS | PAY-017 as written; the exactly-once rules of G-14 are the port's contract |
| D8 | monthly default, weekly allowed, unless EMS shows another period or release workflow (L103) | Period: a weekly "Sunday cycle" export (AS:382), "Weekly attendance export for payroll / ERP (defaults to the last 7 days)" (AR:297), default window `end_date - timedelta(days=6)` in UTC (AR:306-307) and in shop time elsewhere (J:2841-2842); the gap scan adds the Mon..Sun week and the Sunday 23:00 shop-time cut (`EMS-GAP-SCAN.md:41`, G-01). Its rows are attendance only, no money (extract §3 Q3). Release: "none for pay"; ledger rows are added and voided only by a manager (AR:462, AR:479); the only approve-then-pay flow is the advance (AR:616-638) | **X: monthly default, weekly allowed.** Reading applied: EMS's weekly cycle is an attendance export, not a pay period with money, and weekly is already inside D8; EMS has no pay-release workflow (`EMS-GAP-SCAN.md:193`, no settlement run). See caveat C-1 | The weekly option takes EMS's window rule: a Mon..Sun week, an explicit cut time, the household's local zone (G-01), not UTC (AR:306-307 is the form not to port) |
| D9 | this order and floor apply unless EMS shows a different order or floor (L113) | "no deduction order or pay calculation in the ranges" (extract §3 Q4); the caps seen are the advance availability floored at zero (AS:649-650) and a technician discount cap on a customer bill (J:2167-2184), neither a wage-deduction floor; EMS computes no deductions (`EMS-GAP-SCAN.md:192`) | **X: D9 holds** | — |
| D10 | applies unless EMS shows other advance limits or recovery terms (L123) | **Limits, shown:** five per-household settings, enabled, absolute cap, cap fraction (bps), cooldown hours, auto-approve threshold (A:102-108); availability exposes `available_minor` (floored at zero), `accrued_minor` (earning + adjustment_credit), `balance_minor`, the caps and the cooldown (AS:647-661); the arithmetic, read by P06: available = max(0, min(balance, accrued × bps ÷ 10000, absolute cap)), cooldown from the last disbursement, all policy shipping OFF (`EMS-GAP-SCAN.md:51`, G-11); one open request, `available_snapshot` frozen on it (AS:690; G-12); the amount may be omitted for "the full currently-available amount" (AS:664-671); approval re-checks only the balance owed (G-13); a rejection needs a reason of 1-512 characters (AS:674-675); statuses pending / disbursed / failed (retryable) / rejected (AS:678-697). **Recovery terms:** "Instalments, recovery from pay, final-pay terms: none found" (extract §3 Q5); an advance only reduces the balance owed (AS:656) | **Limits: Y, EMS's limits are used. Recovery: X, D10's recovery terms hold** (EMS shows none) | Advances are limited by EMS's five settings and formula, with the accrual windowed to the current pay period as the port ledger's verdict on EMS's lifetime-gross flaw requires (`EMS-PORT-LEDGER.md:341`, S10-28); one open request with a frozen snapshot; reasoned rejection. Recovery stays D10's: an instalment schedule fixed at grant time, posted within the D9 floor, final pay first. See caveat C-2 |
| D12 | applies unless EMS shows a different expense flow (L140) | "I found no float, expense claim or reimbursement flow" (extract §3 Q6). Fuel in EMS is a customer-bill line: manual or a derived round trip (J:1928-1958), its rate pinned at the first submission (J:1911-1924), `fuel_paisa` on the completion (migration 0007:41) | **X: D12 holds** | EMS's fuel-pricing rules belong to fuel and mileage (P23), not to this flow |

**Caveats on applying the conditions** (each is an application, not a new decision):
- **C-1 (D8).** If "another period" is read to include EMS's weekly cycle, the Y branch would make weekly the default. This paper reads the weekly cycle as already "allowed" by D8 and as an attendance export, not a pay period; the learner wrote the condition, so the orchestrator may send it back for the learner's reading.
- **C-2 (D10).** With EMS's limits an advance never exceeds the balance owed (min with `balance`), so D10's instalment schedule always completes in the next pay run, and Advances receivable never outlives a run unless the employer turns the policy off and grants by hand. Whether the user wants salary loans beyond earned pay (several instalments) is not answered by A5; it is listed in appendix D's sense as an assumption here: **Assumes advances are earned-wage advances within EMS's limits; if not (salary loans): the absolute cap and the balance term are lifted for a loan kind, and the instalment schedule carries the remainder across runs.**

## 6. What else the extract shows

Nothing in the extract contradicts D1-D17. Rules it adds that fit inside the decisions as written (`verified` by the helper's read):
- Only a manager adds or voids a staff-ledger row (AR:458-473, AR:476-497); a void needs a reason of 1-512 characters (AS:578-579); every row needs a note of 1-512 characters and is idempotent on its `client_id` (AS:567-574). These fit D7 (only the poster posts), D2 and D15.
- The worker reads only their own ledger and balance (AR:500-514, default 90 days, max 365); the employer reads up to 3,650 days (AR:517-530). D16's 2-year retention (A10) sets the window here.
- A payment's device capture time is trusted only inside a back/forward window, otherwise server-dated (J:981-997; G-23). It fits D4/D15 as the rule for device clocks (open risk on clock skew, appendix D).
- The chain verify covers the staff ledger, payments and bill revisions together (AS:626-643; AR:533-550). See F-1.

## 7. Faults in files this session does not own

- **F-1 (`archive\.harness\P26-STATE.md`).** The state file has no decision on EMS's hash-chained money ledger, although the port ledger and gap scan give it to P26 at R1: RK-01, MV-5, S10-19, S10-27, S12-08 (`EMS-PORT-LEDGER.md:45, 66, 332, 340, 387`) and G-17, G-18, G-20 (`EMS-GAP-SCAN.md:57, 58, 60`). D15's device signature is not the same control (a chain shows a deleted or reordered row; a signature does not). Repaired after review P12 (B-PAY-1) by the port ledger's rule (`EMS-PORT-LEDGER.md:5`): the chain, its verify and its head comparison are carried at R1 as the ledger's verdict (PAY-026 to PAY-028); the anchor channel needs a choice the state file does not make and moves to later (PAY-029, appendix D).
- **F-2 (`archive\.harness\P26-STATE.md`).** No decision covers EMS's daily-wage (dehari) auto-accrual, one idempotent earning row per attended day with a nightly late-sync rescan (`EMS-PORT-LEDGER.md:408`, B1.4, owner P26, port as is, R1). D9's "base pro-rated by attendance" touches it but does not decide per-day accrual vs per-period computation. Repaired after review P12 (B-PAY-2): it conflicts with D8's period posting, so it moves to later (PAY-030, appendix D).
- **F-3 (`EMS-GAP-SCAN.md:43`, G-03).** A `do not port` row carries release `R1` (already P11 finding 2; repeated only because the row is P26's).

## Journal (decisions / ruled out / corrections)

- 2026-12-05: started as P26's successor on the orchestrator's message; P15 review withdrawn. No decision changed.
- Ruled out: reading the replan maps and the two long sources; the port ledger and gap scan (both DONE) carry their P26 rows (brief §3, fourth bullet). Caveat for P08.
- R-4 helper finished; conditions applied in section 5: D5 X, D6 X, D8 X (caveat C-1), D9 X, D10 limits Y and recovery X (caveat C-2), D12 X.
- Faults F-1 to F-3 sent in the closing message, not repaired.
- 2026-12-05, repair round (review P12, B-PAY-1 and B-PAY-2, breaking findings only), by the port ledger's rule (`EMS-PORT-LEDGER.md:5`): RK-01 and MV-5 (chain part), S10-27, G-17, S10-19, G-18 and G-20 are carried at R1 as PAY-026 to PAY-028; S12-08 and the anchor part of RK-01 and MV-5 move to later as PAY-029; B1.4 moves to later as PAY-030 (it conflicts with D8). No decision in the state file was changed or added.

DONE 2026-12-05 16:56:51 +0500
