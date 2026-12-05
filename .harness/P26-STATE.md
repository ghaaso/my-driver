# P26 decision record (pay-ledger, step 2, decision-record form)

Session 206d247e, kind analyse. The id is taken from this session's tool-results folder name; no tool here prints it.

- Inputs read: `docs\plan\briefs\P26-step2.md` §1-§2; `docs\plan\product-timeline.md` §3.0 (L67-93); my learning record `docs\learning\P26-learning-record.md` (numbers in [n]).
- Not read, on the orchestrator's instruction: the EMS sources and maps, the market landscape, and the port ledger.
- User answers used: A5, A7, A8, A10, A11, X1-X3.
- Rule for decisions that rest on EMS: each is written as "X unless the EMS rules show Y".

## Decisions

**D1. Double-entry ledger, typed accounts, atomic transactions.**
- Choice:
  - Every money event is a transaction of 2+ entries summing to zero.
  - Each account has a type: asset, liability, equity, income or expense.
  - Clients create transactions, never bare entries.
  - Balances come from cumulative debit/credit totals per account, never from a writable balance column.
- Rejected:
  - Single-entry balance columns, because they drift and cannot be reconciled [1, 22].
  - Signed amounts without a type, because they cannot make two balances rise together [15].
- Reason: [1, 3, 4, 8, 22].

**D2. Append-only; corrections by reversal.**
- Choice:
  - Posted entries are never edited or deleted.
  - A correction is a reversal transaction that references the original and keeps its date, followed by a new correct transaction.
- Rejected:
  - Replacement, because it destroys the history a driver was notified of (A8).
  - Difference adjustment, because it hides which deduction was undone and needs a parallel model.
- Reason: [5, 8]. The driver-facing explanation (A8) needs explicit cancel lines [8].

**D3. Money as integers in minor units.**
- Choice:
  - Amounts are unsigned 64-bit integers in paisa (asset scale 2) with an explicit currency code.
  - One currency per ledger: PKR only at R1 (A1).
  - No floating point anywhere.
  - Splits (instalments, pro-rating) assign the remainder to the last part, so the parts always sum to the whole.
- Rejected:
  - Scale 0 (whole rupees), because the scale cannot be raised later without a new ledger [4].
  - Decimal or float types.
- Reason: [4, 8, 11]. The remainder rule is inferred, because PoEAA ch. 18 is unread (see Gaps).

**D4. Idempotent postings with client-made ids.**
- Choice:
  - Every transaction carries a 128-bit time-based id, made on the phone that originates it and stored locally before it is sent.
  - A replay returns "exists" and is treated as success.
  - The same id with different fields is rejected as a fault.
  - An id whose first attempt failed for a transient reason is never reused; a new attempt gets a new id.
  - Deductions, advances and releases each carry the id of the event that caused them, such as a flag or a pay run.
- Rejected:
  - Server-issued ids, because there is no always-on server (A7).
  - Random UUIDs, because they lose ordering [4].
- Reason: [4, 6]. Phones that sync late (A7, A10) make replays the normal case, not the exception.

**D5. Two books, linked.**
- (a) The **household pay book**, from the employer's side, holds:
  - Wages expense, Rewards expense and Reimbursed-expense expense;
  - Wages payable to the driver;
  - Advances receivable from the driver;
  - Expense float with the driver;
  - Deductions recovered;
  - Employer funds in wallet.
- (b) The **wallet book**, from the money holder's side, holds:
  - employer wallet and driver wallet (liabilities);
  - in-flight clearing, suspense and fees;
  - the pooled custodian account (asset).
- Every pay-book line that moves money is posted in one linked, atomic chain with its wallet-book transfer.
- Rejected:
  - One mixed book, because it confuses the two perspectives: the employer's asset is the holder's liability [2, 3].
  - A wallet book with no pay book, because then there is no payslip or advance trail.
- Reason: [2, 3, 4, 10, 14]. Pay-book accounts follow the EMS staff ledger's account set unless the EMS rules show a different set; then the EMS set is used with this typing.

**D6. Where the money and the wallet book live.**
- Choice:
  - The app holds money (A5) only through a licensed custodian partner's pooled, segregated account.
  - The custodian's account is the truth for the total; the wallet book is the truth for who owns what.
  - Where the partner offers per-customer sub-accounts or virtual accounts, those are the wallet book and the product runs no money server.
  - Otherwise the wallet book is one small server-held dataset (fixed-size transfer records), the one server exception to A7.
- Rejected:
  - The product holding money in its own account, because that is commingling, unlicensed, and risks a Synapse-type loss [15, 22].
  - The wallet book kept only on phones, because a pool shared across households cannot be reconciled daily from scattered phones [12, 13, 15].
- Reason: [12, 13, 14, 15, 16].
- Rail: the custodian and its rail are chosen by P07/P09 (A7), through a rail-neutral interface modelled on EMS PaymentRail, unless the EMS rules show a different payout interface.

**D7. Household pay book lives on the phones.**
- Choice:
  - The pay book is replicated on the employer's devices and the driver's phone.
  - Entries form a grow-only set keyed by id, so replicas merge by union.
  - Rules that need one view are enforced by the household's designated posting device (the employer's primary device). These are: no overdraft, resolve-once of a pending item, and the period close.
  - Other devices propose; the poster posts.
  - Accounts carry a version for optimistic checks at the poster.
- Rejected:
  - Multi-writer with locks, which cannot work offline.
  - Server-authoritative, which breaks A7.
- Reason: [4, 6, 15]. If the employer's device is lost, recovery is from the replicas plus the wallet book. Architecture: P09.

**D8. Payroll run and pay release are two-phase.**
- Choice:
  - A pay run for a period computes each component, writes the payslip and posts gross to Wages payable.
  - Release creates a pending transfer from the employer wallet to the driver wallet, reserving the net.
  - On the employer's release the pending is posted. If cancelled it is voided. A **hold** is a pending item left open with a reason code and a maximum age, after which the employer is prompted.
  - A partial release posts part of it; the rest goes back to payable.
- Defaults: monthly period, with weekly allowed, unless the EMS rules show another period or release workflow.
- Rejected:
  - Direct one-step payouts, because they leave no hold, no void and no reserve.
  - Holds by editing a status column.
- Reason: [3, 4, 9, 10, 14, 19].

**D9. Gross-to-net order and the floor.**
- Order: gross (base pro-rated by attendance, overtime, allowances, rewards), then statutory deductions (none at R1 unless Pakistani law requires; open risk), then advance recovery, then employer-confirmed deductions (A8), then net.
- A per-period **deduction floor** (net must not fall below a configured share of gross or a legal minimum) applies to the A8 deductions and to advance recovery. The excess carries forward as a receivable.
- Each deduction line keeps its legal basis: statute, contract term, written consent, or employer confirmation with evidence.
- This applies unless the EMS rules show a different order or floor.
- Rejected:
  - Unlimited deductions, because UK law and minimum-wage logic cap them [11]; the Pakistani rule is unstudied.
  - Driver-side netting outside the ledger.
- Reason: [9, 10, 11, 19].

**D10. Advances.**
- An advance is a linked chain: employer wallet to driver wallet, plus Advances receivable in the pay book.
- It is recovered by a fixed instalment schedule recorded at grant time and posted in each pay run within the D9 floor.
- On leaving, the balance is recovered from final pay first; any remainder stays a receivable the employer settles outside the app.
- Applies unless the EMS rules show other advance limits or recovery terms.
- Rejected: free-form "loan" notes with no schedule.
- Reason: [9, 11, 19].

**D11. Deductions on the employer's confirmation (A8).**
- A flag (for example a fuel gap) creates a **proposed deduction** that carries the evidence reference. It is not a ledger entry.
- The employer confirms, and a deduction transaction posts against Wages payable or the next run. Its id is derived from the flag id, so a repeat confirmation is idempotent.
- The driver is notified with the entry id, amount, evidence and the explanation text.
- A withdrawal after posting is a reversal (D2), also notified.
- There is no driver explanation path (A8).
- Rejected: auto-deduction without confirmation, because A8 requires the confirm step.
- Reason: [4, 6, 8, 11, 19]. The labour-law check is an open legal risk, not a block (A8).

**D12. Expenses and the float.**
- The employer funds an expense float, an imprest balance on the driver.
- The driver records each expense with evidence. An approved expense clears the float; an out-of-pocket expense is reimbursed in the next run.
- An unexplained float balance after the period ages as a clearing item and feeds the A8 flag path.
- Applies unless the EMS rules show a different expense flow.
- Rejected: reimbursements outside the ledger.
- Reason: [5, 13, 15].

**D13. Rewards.**
- Rewards are employer-funded (A5): a Rewards expense in the pay book, paid in the pay run or released at once through D8.
- The product never funds a reward.
- Reason: A5, [9].

**D14. Integrity checks and reconciliation.**
- Pay book, per household:
  - debits equal credits;
  - payable, float and clearing accounts age;
  - every flag and pay run has its transaction (completeness).
- Wallet book, daily:
  - wallet balances + suspense + in-flight = custodian balance;
  - unknown inflows go to suspense;
  - returns are linked to their originals;
  - fees are posted when charged;
  - expected payments are recorded before top-ups.
- Reason: [5, 13, 14, 15].

**D15. Audit trail and evidence links.**
- Every transaction records: actor, device, source event id, reason code, evidence references, the legal basis for a deduction, and a signature by the originating device's key.
- Payslips are generated from the ledger; they are never stored as separate truth.
- Reason: [7, 8, 17, 20]. Device keys are inferred and tie to P22.

**D16. Retention and compaction on phones (A10).**
- Pay records are kept 2 years (A10) on the phones as fixed-size entries.
- At each period close a closing-balance transaction is carried forward, so closed periods can move off the phone and be fetched on demand.
- Nothing is deleted inside retention.
- Rejected: deleting old entries without a carried-forward balance.
- Reason: [4, 7, 20]; A10. The legal retention period in Pakistan is unknown and is an open risk; UK figures are 3 and 6 years [18, 19].

**D17. Negative balances.**
- Driver and employer wallets can never go below zero; the check counts pending items.
- A payout is limited to the available balance.
- A shortfall is never covered from another customer's funds; it goes to a loss or reserve account.
- Reason: [4, 6, 14, 15].

## Requirements in outline

| Id | Requirement | Release |
|---|---|---|
| PAY-001 | Double-entry pay book per household, typed accounts, atomic zero-sum transactions | R1 |
| PAY-002 | Balances derived from entries; no writable balance | R1 |
| PAY-003 | Append-only; corrections only by reversal referencing the original | R1 |
| PAY-004 | Integer paisa amounts, currency code, remainder-to-last splits | R1 |
| PAY-005 | Client-made time-based ids; exists = success; mismatch = fault; no reuse after a transient failure | R1 |
| PAY-006 | Pay book replicated on employer and driver phones, merged by union of ids | R1 |
| PAY-007 | Designated posting device enforces no-overdraft, resolve-once and period close | R1 |
| PAY-008 | Pay run per period (monthly default, weekly allowed) producing payslip lines from the ledger | R1 |
| PAY-009 | Two-phase release: reserve, post, void, partial post, hold with reason and maximum age | R1 |
| PAY-010 | Fixed gross-to-net order with a configurable deduction floor and carry-forward | R1 |
| PAY-011 | Advances with an instalment schedule, recovered within the floor, final-pay recovery | R1 |
| PAY-012 | A8 proposed deduction, employer confirmation, posted deduction, driver notice with evidence | R1 |
| PAY-013 | Withdrawal of a confirmed deduction by reversal, with driver notice | R1 |
| PAY-014 | Expense float, expense with evidence, approval, reimbursement in the run | R1 |
| PAY-015 | Employer-funded rewards paid in the run or released at once | R1 |
| PAY-016 | Wallet book of employer and driver wallets backed by a licensed custodian's segregated pool | R1 (or the proposal P-1) |
| PAY-017 | Rail-neutral payout interface (PaymentRail port) | R1 |
| PAY-018 | Daily wallet reconciliation: invariant, suspense, linked returns, fees, expected payments | R1 |
| PAY-019 | Per-household integrity checks: balance, aging of clearing items, completeness | R1 |
| PAY-020 | Audit fields and a device signature on every transaction | R1 |
| PAY-021 | Period close with a carried-forward balance; 2-year retention; off-phone archive fetched on demand | R1 |
| PAY-022 | No negative wallet; payouts limited to available | R1 |
| PAY-023 | Statutory deduction rules (tax, social security) as a pluggable rule set | later |
| PAY-024 | Multi-currency ledgers | later |
| PAY-025 | Server copy of pay records for 2-3 years (A10 long-term goal) | later |

## Proposals (X3, not applied)

- **P-1.** If no custodian partner is contracted by R1, run the wallet book in **record-only mode**: the employer pays through an outside rail, and the app records the payout as an external settlement with a reference. The holding of money comes later. This would change A5 for R1, so it needs the user's word.
- **P-2.** Default the deduction floor to a share of gross that the legal review sets (for example, net never below the provincial minimum wage) before any A8 deduction ships.

## Open risks

- **R-4 (P11 ledger gap review):** the EMS money and payroll sources are unread. They are the staff ledger, advances, PaymentRail, money integrity, and staff money §10. D5, D6, D8, D9, D10 and D12 hold unless the EMS rules show otherwise. The successor must read those lines before PAY-LEDGER.md is final.
- **Pakistani law (open legal risks, certainty unknown):** labour-law validity of A8 deductions; domestic-worker wage and deduction rules; minimum wage; statutory deductions (income tax, social security); payslip duties; record retention. None was studied. My jurisdiction example was the UK [10, 11].
- **Payments regulation in Pakistan:** the licence needed to hold and pay money, custodian and rail options, and safeguarding duties. Only UK law was studied [12, 13].
- **Learning gap: payroll-software hold/release mechanics** (vendor pages refused). D8 rests on wallet-product holds [14] and two-phase transfers [3], not on payroll vendors.
- **Learning gap: textbook bank reconciliation procedure** (404). D14 rests on practitioner sources [5, 15].
- **Learning gap: FCA Approach Document ch. 10 and CASS 15 detail** (unreadable). This covers reconciliation and shortfall handling.
- **Learning gap: money allocation with remainders (PoEAA ch. 18, behind a login).** The D3 remainder rule is inferred.
- **Learning gap: a second jurisdiction, and the cumulative vs Week 1/Month 1 tax basis.** Not studied.
- **Learning gap: pages read in part, and all reading second-hand** through fetch helpers.
- **Device behaviour (for build or field test, not a conclusion):**
  - late or never syncing phones;
  - a lost employer posting device;
  - clock skew affecting time-based ids;
  - storage limits for 2 years of entries.
- **Single server exception:** D6 may need a small wallet server if the custodian has no sub-accounts (an A7 trade-off, decided by P09).

## Next step

A successor writes docs\product\design\PAY-LEDGER.md from this file and changes no decision.
