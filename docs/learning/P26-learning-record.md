# P26 learning record: accounting ledgers and payroll systems

- Domain: Accounting ledgers and payroll systems (brief P26, step 1).
- Start: 2026-12-05 13:52:33 +05:00 (copied from the clock).
- Session: analyse, Opus, effort high.
- Web tools: WebSearch, loaded through ToolSearch. It worked; 4 searches were run to locate resources. WebFetch is not loaded in this session, so every page was read through the `web-fetch` helper type (description `collect: <page>`, model Sonnet, which starts no helpers). Each helper's study-grade account of the page is what entered this window, so the reading here is second-hand by one step, as the brief allows (§3). 18 helpers were run:
  - 15 returned the material.
  - 1 was refused by a fetch-proxy rate limit on martinfowler.com and then succeeded on one retry.
  - 2 returned partial material, with failures recorded under Gaps.
- Not studied: no sibling notes and no repository file other than the orchestration document and this brief.

## Resources

| # | Resource (title, author or publisher) | Where (URL, or ISBN with chapters) | Kind | What it covered | Scope against this brief's scope |
|---|---|---|---|---|---|
| 1 | Accounting for Developers, Part I: The Fundamentals (Lucas Rocha, Modern Treasury, upd. 2025-08-13) | https://www.moderntreasury.com/journal/accounting-for-developers-part-i | guide | Accounts as segregated pools of value. A transaction is an atomic event of 2+ entries. Debit-normal (uses) vs credit-normal (sources), with the effect table. Balance check: sum of debit-normal = sum of credit-normal. Compute balances from immutable entries; do not mutate a balance column. | equal on double-entry basics; narrower on software mechanics |
| 2 | Accounting for Developers, Part II: Ledgering for a Wallet App (Lucas Rocha, Modern Treasury, upd. 2025-08-14) | https://www.moderntreasury.com/journal/accounting-for-developers-part-ii | guide | Wallet chart of accounts: cash asset, one wallet liability per user, fee revenue, card-fee expense. Transfer, deposit (fee absorbed) and withdrawal (fee charged) entries. Tables accounts / transactions / entries(amount, direction). Rule: "sum of all user balances equals the cash in our bank account". | equal on wallet modelling; silent on pending balances, locking, idempotency |
| 3 | TigerBeetle docs: Financial Accounting; Two-Phase Transfers | https://docs.tigerbeetle.com/coding/financial-accounting/ ; https://docs.tigerbeetle.com/coding/two-phase-transfers/ | official docs | Five account types (IFRS definitions); "accounting is a type system". Debit/credit effect by type, expanded equation. Pending reserve, then post in full or part, void, or expire. A pending transfer resolves once only, by a new transfer and never by an edit. Worked balance tables. | equal; wider on holds and reservations |
| 4 | TigerBeetle reference: Transfer, Account, create_transfers, Linked Events, Data Modeling, Reliable Transaction Submission | https://docs.tigerbeetle.com/reference/transfer/ ; /reference/account/ ; /reference/requests/create_transfers/ ; /coding/linked-events/ ; /coding/data-modeling/ ; /coding/reliable-transaction-submission/ | official docs | The id is the idempotency key. Results: `exists` (treat as created), `exists_with_different_*` (client bug), `id_already_failed` (never retry a transient failure under the same id). Linked atomic chains. Balance-limit flags. Balancing transfers. Closing an account by a pending transfer. Imported history. Ledger = currency partition. u128 integer amounts with asset scale. Client-generated ids persisted before submit. Time-based ids. Accounts and transfers immutable and undeletable. | wider on idempotent postings and integer minor units |
| 5 | Ledger: Stripe's system for tracking and validating money movement (Ilya Ganelin, Stripe, 2024-02-16) | https://stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement | guide (practitioner engineering post) | The ledger is an immutable event log that models producer systems as a state machine of fund flows. Clearing accounts must zero at steady state ("find the clearing accounts with nonzero balance"). Completeness checks (every producer id has a ledger event) and timeliness checks. Aging balances. Corrections by revert-and-reprocess through reviewed migrations. | wider on reconciliation and detection |
| 6 | Implementing Stripe-like Idempotency Keys in Postgres (Brandur Leach, 2017-10-27); Stripe API: Idempotent requests | https://brandur.org/idempotency-keys ; https://docs.stripe.com/api/idempotent_requests | guide; official docs | Foreign state mutations. Atomic phases between them, with recovery points stored on the key row. Locking with a timeout. The same key with different params is an error (409). Staged job drain. Completer and reaper. Stripe: the first response is saved and replayed, keys are prunable after 24 h, and a params mismatch errors. | wider on idempotency |
| 7 | Principles of Accounting, Vol. 1: Financial Accounting (OpenStax, CC BY-NC-SA 4.0), ch. 3 §3.3-3.6 | https://openstax.org/books/principles-financial-accounting/pages/3-3-define-and-describe-the-initial-steps-in-the-accounting-cycle (and 3.4, 3.5 partly truncated, 3.6) | textbook | The 10-step accounting cycle. Source documents. The journal as the book of original entry. Simple vs compound entries. Posting to the general ledger with a running balance. Trial balance, the errors it cannot catch, and locating errors by difference /2 and /9. Printing Plus worked month (12 entries; trial balance $34,000 = $34,000). | equal on the bookkeeping cycle |
| 8 | Martin Fowler, Accounting Narrative; Accounting Transaction; Reversal / Difference / Replacement Adjustment (2005-06 drafts); Money (PoEAA catalog) | https://martinfowler.com/eaaDev/AccountingNarrative.html ; /AccountingTransaction.html ; /ReversalAdjustment.html ; /DifferenceAdjustment.html ; /ReplacementAdjustment.html ; https://martinfowler.com/eaaCatalog/money.html | guide (practitioner pattern catalogue) | Balance = sum of entries. Transactions sum to zero, checked at post time, and are immutable after posting. Two-legged vs multi-legged transactions. Three correction strategies and their trade-offs. Entries linked to the domain events that caused them. Parallel model to compute "what should have been". Money as a type carrying its currency. | equal on corrections; narrower on Money (stub only) |
| 9 | Principles of Accounting, Vol. 1 (OpenStax), §12.5 Record Transactions Incurred in Preparing Payroll | https://openstax.org/books/principles-financial-accounting/pages/12-5-record-transactions-incurred-in-preparing-payroll | textbook | Gross vs net. Involuntary vs voluntary deductions. Employer taxes. Worked gross-to-net: $2,000 gross, $630 deductions, $1,370 net. Journal entries for employee payroll, employer taxes and benefits, and payment. One liability account per remittee. | equal on payroll accounting (US example) |
| 10 | GOV.UK / HMRC: PAYE for employers; Running payroll (overview, deductions, reporting FPS, EPS, paying HMRC); Tax codes; NI rates; Rates and thresholds 2025-26; Keeping records; Workplace pensions enrolment | https://www.gov.uk/paye-for-employers ; https://www.gov.uk/running-payroll (+ /deductions, /reporting-to-hmrc, /reporting-to-hmrc-eps, /paying-hmrc) ; https://www.gov.uk/tax-codes ; https://www.gov.uk/national-insurance-rates-letters ; https://www.gov.uk/guidance/rates-and-thresholds-for-employers-2025-to-2026 ; https://www.gov.uk/paye-for-employers/keeping-records ; https://www.gov.uk/workplace-pensions-employers/how-to-enrol-staff | official docs | One jurisdiction worked through. Payday duties; FPS on or before payday; EPS by the 19th; pay HMRC by the 22nd. Tax code and personal allowance; bands. Class 1 NI thresholds per week/month/year, employee 8%/2%, employer 15% above £96/week. Order: NI on gross, pension (net pay arrangement), tax, student loan. Auto-enrolment 3% employer. Keep records 3 years. | wider (one jurisdiction in depth) |
| 11 | GOV.UK: Payslips; Understanding your pay: deductions; National Minimum Wage for employers; Acas: Deductions from pay and wages; Handling overpayments (upd. 2026-10-01) | https://www.gov.uk/payslips ; https://www.gov.uk/understanding-your-pay/deductions-from-your-pay ; https://www.gov.uk/national-minimum-wage/employers-and-the-minimum-wage ; https://www.acas.org.uk/deductions-from-pay-and-wages ; https://www.acas.org.uk/deductions-from-pay-and-wages/handling-overpayments | official docs | Payslip content and timing; fixed-deduction statement. Lawful deductions: law, contract, prior written consent, overpayment, court order. Advance and loan repayment. Overpayment recovery by agreement and repayment plan. Retail 10% cap and 12-month window. Deductions vs minimum wage. Unlawful-deduction claims (3 months less a day; 2-year look-back). Minimum-wage records 6 years, one document per pay reference period. | wider on deductions, advances, holds |
| 12 | FCA: Safeguarding requirements for payment and e-money institutions (upd. 2026-05-07); PS25/12 Changes to the safeguarding regime (2025-08-07) | https://www.fca.org.uk/firms/emi-payment-institutions-safeguarding-requirements ; https://www.fca.org.uk/publications/policy-statements/ps25-12-changes-safeguarding-regime-payments-and-e-money-firms | official docs | Who must safeguard. Segregation vs insurance/guarantee. Internal and external reconciliations every reconciliation day. Resolution packs (CASS 10A). Safeguarding audits (SUP 3A). Monthly returns (REP027, within 15 business days). Interim regime from 2026-05-07, CASS-style end state later. | equal on segregated balances (UK); Approach Document ch. 10 unreadable |
| 13 | Payment Services Regulations 2017 reg. 23; Electronic Money Regulations 2011 regs. 20, 21, 22, 24 (legislation.gov.uk, revised text) | https://www.legislation.gov.uk/uksi/2017/752/regulation/23 ; https://www.legislation.gov.uk/uksi/2011/99/regulation/20 (and /21, /22, /24) | official docs (statute) | Definition of relevant funds. Never commingled. Funds held at the end of the business day after receipt go to a designated separate account or secure liquid assets. No third-party rights. Insurance/guarantee method. Estimate rule for mixed funds. Asset pool paid to users in priority on insolvency. Record of funds; organisational arrangements. | equal (the legal basis of segregation) |
| 14 | Stripe docs: Connect account balances; Payouts; Balance transaction types; Connect manual payouts | https://docs.stripe.com/connect/account-balances ; https://docs.stripe.com/payouts ; https://docs.stripe.com/reports/balance-transaction-types ; https://docs.stripe.com/connect/manual-payouts | official docs | Pending vs available balance and settlement timing (T+N, separate from the payout schedule). Negative balances and who bears losses. Reserves and holds with release. Holding funds until the service is confirmed, with a maximum hold period. Manual payouts. Balance transactions as the signed ledger of a balance (refund, reversal, failure as new entries). | wider on wallet holds and settlement |
| 15 | Modern Treasury: What is an FBO account; How to Scale a Ledger Parts II-III; Why sub-account reconciliation breaks at 100 accounts; What matters when you hold customer money (2026); Pessimistic vs optimistic locking | https://www.moderntreasury.com/learn/what-is-an-fbo-account ; /journal/how-to-scale-a-ledger-part-ii ; /journal/how-to-scale-a-ledger-part-iii ; /journal/why-sub-account-reconciliation-breaks-at-100-accounts-and-how-to-design-it-so-it-doesn-t ; /journal/what-matters-when-you-hold-customer-money ; /learn/pessimistic-locking-vs-optimistic-locking | guide | The pooled FBO account: the bank is the truth for the total, the ledger for the allocation. Commingling. Suspense accounts. Expected payments matched forward. Many-to-one settlement. Returns linked to originals. Pending/posted/available balance formulas. Discarding pending entries. Transactions as the only write API. Optimistic locking with account versions. | wider on client money and reconciliation |
| 16 | IRS: Outsourcing payroll duties; Outsourcing payroll and third-party payers; Third-party arrangement chart (2026) | https://www.irs.gov/businesses/small-businesses-self-employed/outsourcing-payroll-duties ; .../outsourcing-payroll-and-third-party-payers ; .../third-party-arrangement-chart | official docs | The employer remains liable for taxes when a payroll provider holds and remits its money. Providers' fraud risk. Verify deposits yourself through EFTPS. Payroll service provider vs reporting agent vs section 3504 agent vs CPEO: liability, EIN and deposits. | equal on payroll providers holding employer money (US) |
| 17 | Principles of Accounting, Vol. 1 (OpenStax), §7.1 Components of an AIS; §7.2 Special journals | https://openstax.org/books/principles-financial-accounting/pages/7-1-define-and-describe-the-components-of-an-accounting-information-system ; .../7-2-describe-and-explain-the-purpose-of-special-journals-and-their-importance-to-stakeholders | textbook | AIS stages (input, processing, output, storage). Source documents and the audit trail. Special journals. Subsidiary ledgers whose total must equal the general-ledger control account. Access controls. | wider (accounting information systems) |

No resource is a research paper.

## What I now hold

1. **Double entry as a type system.** There are five account types: asset, liability, equity, income, expense. Assets and expenses rise on a debit; liabilities, equity and income rise on a credit. Every transaction has at least one debit and one credit of equal totals, so "funds always go from somewhere to somewhere". The check is: sum of debit-normal balances = sum of credit-normal balances. [1, 3, 7]
2. **The perspective decides the type.** A customer's stored balance is a liability of the holder ("we owe them"). Cash at the bank is the holder's asset. A fee the holder keeps is income; a fee it pays is an expense. [2, 3]
3. **The bookkeeping cycle.**
   - A source document leads to a journal entry (book of original entry), which is posted to the general ledger, which feeds the trial balance.
   - Then come adjustments, statements and closing.
   - A balanced trial balance does not prove correctness: it misses wrong-account and missing postings.
   - Subsidiary ledgers (one account per customer or vendor) must total to the general-ledger control account. A gap between them is a classic fraud signal. [7, 17]
4. **The software ledger model.**
   - Objects: Account, Entry (account, amount, direction), Transaction (entries summing to zero, atomic).
   - Clients create transactions, never bare entries.
   - Balances are derived from entries, or from cumulative debit/credit totals, never written directly.
   - Amounts are unsigned, with a direction; the account's type gives the balance sign. [1, 2, 3, 4, 8, 15]
5. **Immutability and corrections.**
   - Posted entries are never edited or deleted.
   - A correction is a new entry:
     - reversal (cancel, then repost: full history, noisy);
     - difference (one net adjusting entry: compact, harder to compute);
     - replacement (delete and recreate), valid only before a cutoff such as a bill being sent or a period being closed.
   - A reversal keeps the original's date and attaches to the original event, so reversals do not chain.
   - TigerBeetle forbids modification outright. Stripe fixes data by revert-and-reprocess through reviewed migrations. [3, 4, 5, 8]
6. **Pending, posted and available.**
   - A two-phase transfer reserves an amount in pending fields. It then resolves exactly once: post (full or partial; the remainder is released), void, or expire after a timeout counted in seconds.
   - Resolution is a new transfer referencing the pending one.
   - Available = posted credits − pending debits for a credit-normal account. This is the figure that limits spending. [3, 4, 15]
7. **Balance limits.** A credit-normal user account can be barred from going negative ("debits must not exceed credits"), and the check counts pending debits too. Balancing transfers move "at most N", which allows sweeping whatever is there. [4]
8. **Idempotent postings.**
   - The transfer id is the idempotency key. The client generates it and persists it locally before submission, then retries with the same id.
   - A repeated id returns `exists`, which the client treats as success. The same id with different fields is a client bug.
   - TigerBeetle also refuses to retry an id that failed transiently, so a retry can never change the outcome; a deliberate new attempt needs a new id.
   - In HTTP APIs the key row stores the request params (a mismatch returns 409), a lock, recovery points between atomic phases, and the final response. Keys are pruned after about 24-72 hours. [4, 6]
9. **Foreign side effects.**
   - Local changes commit in atomic phases before each external call.
   - An external call gets a derived idempotency key.
   - Deferred side effects (receipts) are staged in the same transaction and drained afterwards.
   - A completer pushes abandoned requests to completion. [6]
10. **Atomic multi-leg operations.** Linked chains succeed or fail together; the first failure is reported and the rest get `linked_event_failed`. The link itself is not stored, so a shared transaction id is kept in user data. [4]
11. **Money.**
    - Use integers in the smallest unit. Asset scale = log10 of the multiplier (USD 2, JPY 0, KWD 3).
    - Never use floating point.
    - Pick the scale generously, because changing it means a new ledger.
    - One ledger or account per currency; cross-currency moves are linked transfers.
    - Money is a type carrying its currency, and rounding loses pennies if done carelessly. [4, 8]
12. **Concurrency.** Pessimistic row locks queue and deadlock at scale. Optimistic control (an account version checked at write, retried on conflict) is the common choice for ledgers. [15]
13. **Reconciliation and clearing.**
    - Clearing (in-flight) accounts must return to zero. A non-zero, aging clearing balance pinpoints a missing, late or misattributed event.
    - Completeness: every upstream id has a ledger event.
    - Timeliness: the arrival lag is bounded.
    - Bank reconciliation matches statement lines to expected payments recorded beforehand.
    - Unidentified money is parked in a suspense account, not credited to a best guess.
    - Returns link to their original payment.
    - Fees are ledgered when they are charged, or the books drift.
    - Measures: auto-match rate and the age of the oldest open exception. [5, 15]
14. **Holding other people's money.**
    - The pooled (FBO / omnibus) bank account is the truth for the total; the ledger is the truth for who owns what.
    - Daily invariant: customer + platform + suspense balances = bank balance − items in flight.
    - Never commingle with operating money. Sweep earned fees out with traceable entries.
    - A customer shortfall is never covered with other customers' funds; use reserves or a loss account. [15]
15. **UK segregation law.**
    - Relevant funds are kept segregated from all other funds.
    - If still held at the end of the business day after receipt, they go to a designated separate account at a credit institution, used only for that, or into secure liquid assets. Insurance or a guarantee is the alternative.
    - On insolvency the asset pool pays users first, with no set-off.
    - Firms keep records of segregated funds and reconcile internally and externally every reconciliation day.
    - The regime since 2026-05-07 adds resolution packs, annual audits and monthly returns. [12, 13]
16. **Settlement and holds in wallet products.**
    - Funds enter as pending and become available after T+N settlement, which is independent of the payout schedule.
    - Reserves are a hold entry and a later release entry.
    - Holds tied to service confirmation are legitimate, but arbitrary holds are discouraged and capped (90 days in most countries).
    - The party liable for negative balances is set per account.
    - Refunds, reversals and failed payouts are new signed balance transactions tied to their source object. [14]
17. **Payroll gross to net.**
    - Gross is the salary expense.
    - Involuntary deductions (income tax, social insurance, court orders) and voluntary ones (pension, insurance, union) are each a liability to a named remittee until paid.
    - Net is salaries payable.
    - The employer's own taxes and benefits are separate expense entries with their own liabilities.
    - Example: $2,000 − $630 = $1,370; employer taxes $265; health $300. [9]
18. **A jurisdiction worked through (UK PAYE).**
    - Each payday: record pay, deduct tax and NI from the tax code and NI category, compute employer NI, issue payslips, and send the FPS on or before payday.
    - The order is: NI on gross, then pension under the net pay arrangement, then tax, then student loan.
    - 2025-26 thresholds: primary £242/week or £1,048/month; employer NI 15% above £96/week; employee 8% to £967/week, then 2%.
    - Pay HMRC by the 22nd. Keep records 3 years.
    - Pay periods prorate the annual thresholds. [10]
19. **Deductions, advances and overpayments.**
    - A deduction is lawful only if required by law, allowed by a specific contract term, consented to in writing beforehand, or recovering an overpayment, or under a court order.
    - Advances and loans are recovered as fixed deductions explained in a written statement.
    - Overpayments are recovered after telling the worker, by an agreed plan.
    - Retail shortfalls are capped at 10% of gross per period (not on final pay) and recovered within 12 months.
    - Advance repayments may take pay below minimum wage; most other deductions may not.
    - A payslip must be given on or before payday, showing gross, net, variable deductions and hours where pay varies.
    - Withholding earned pay is an unlawful-deduction claim (3 months less a day; 2-year look-back). [11]
20. **Audit trail.**
    - Every entry traces to a source document or domain event.
    - Minimum-wage records are kept 6 years and must be producible as one document per pay reference period.
    - Audit trails run from inception to settlement, under access controls. [7, 8, 11, 17]
21. **Payroll providers holding employer money.** The employer stays liable for every tax its provider fails to deposit (except under a CPEO). Deposits under the employer's own tax number can be verified independently. A first missed payment is a red flag. [16]
22. **Failure modes as studied.**
    - Mutable balance columns drift and cannot be reconciled.
    - Money created or destroyed by one-sided writes.
    - Double-posting on retry.
    - Retrying a transient failure under the same key changes the outcome.
    - Fees not ledgered, so the books drift daily.
    - Batched settlements without per-customer entries.
    - Returns after funds are spent, leaving a negative balance.
    - Commingling.
    - Misattributed events leaving non-zero clearing balances.
    - Floating-point rounding.
    - Unchangeable asset scale.
    - Records that cannot say who owns which dollar (the Synapse collapse). [1, 4, 5, 6, 15]

## Gaps

- **Payroll holds and releases inside payroll software.** No vendor help article was read. The Gusto host refused the fetch (403) and the Xero article rendered empty, so it was not retried. Holds are covered only from the wallet side [14] and from the legal side (withholding pay, deductions [11]). Cause: refused or empty fetches.
- **Bank reconciliation procedure (OpenStax ch. 8).** The two slugs tried returned 404; not pursued further, for window reasons. Reconciliation is covered from the practitioner side [5, 15] and through control accounts [17].
- **FCA Approach Document ch. 10 and CASS 15 text.** These hold the detailed reconciliation method, shortfall and excess handling, acknowledgement letters and record content. The PDF returned compressed bytes with no text, and the Handbook is JavaScript-rendered. The statutory text [13] and the FCA summary [12] cover the core.
- **Money allocation (splitting with remainders, PoEAA ch. 18).** Not openly available (behind a login). Integer minor units are covered by [4]; the Money type is covered only by a stub [8].
- **Payslip design and audit trail outside the UK; payroll rules of a second jurisdiction.** The US is covered only as the textbook example [9] and through provider liability [16].
- **Cumulative vs Week 1/Month 1 tax-code basis.** Not explained on the pages fetched. Also, 2026-27 rates were read only for NI; the full table is 2025-26. [10]
- **Pages partly read.** OpenStax §3.5 was truncated after the first transactions; Stripe Payouts was partly summarised by the fetch tool; image-only tables in [1] and [2] were not visible.
- **Second-hand reading.** WebFetch is not in this session, so every page reached this window through a Sonnet helper's account, not the page text itself.

## Window

- Context at the end: about 165-175 K tokens, an estimate from the size of the 18 helper reports plus the orchestration document and the brief. It was not measured, because no tool here reads it.
- Tool calls in this session: about 34, counting this file's writes.
- Helper tokens as reported by the harness: about 0.9 M across 18 web-fetch helpers. The creep-gate notice put the session's running total at about 2.0 M before the last three helpers. Limit 6.0 M.
- Studying stopped at about the 190 K stop line, with room kept for the next step.
- A usage-limit cut came after the record was written and before the done line. All 18 helpers had already reported, so nothing was refetched. The orchestrator's figure after the reset: about 2.7 M of the 6.0 M limit used.

LEARNING DONE 2026-12-05 15:03:23 +05:00
