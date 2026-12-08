# ADR-006: Money movement in R1 — payments recorded with receipts and acknowledged by the driver; advances and loans; final pay calculated automatically

- **Status:** proposed by P34 (the session that writes this is P34's successor, `analyse`, Opus high, started 2026-12-05). Not reviewed (UR-12). Nothing committed (C2).
- **Brief and form.** Brief `archive\docs\plan\briefs\P34-step2.md` (its §4 gives the ADR parts), in the tight form of `docs\plan\product-timeline.md` §6.5.4 L330 and §6.5.8. The orchestrator's brief to this successor drops the review steps (UR-12) and adds the binding rulings UR-1 to UR-27; **those rulings outrank the step-2 brief and §6.5.4 wherever they differ.** Central here: UR-14, UR-18, UR-19, with UR-10, UR-21, UR-23.
- **Learned state.** P34's learning record, `docs\learning\P34-learning-record.md` (read in full; it ends `LEARNING DONE 2026-12-05 15:09:30 +05:00`, L77). Its "What I now hold" items are cited as `[n]` (L34-59). Every `[n]` is `web`: P34 read those pages through fetch helpers (record L5-L13).
- **Other inputs read in full or by range by this session:** `docs\orchestration\ORCHESTRATION.md` (in full); `archive\docs\plan\briefs\P34-step2.md` (in full); `docs\plan\product-timeline.md` L1-117 and L259-415; `docs\product\design\PAY-LEDGER.md` (in full, the P26 paper this ADR builds on); `docs\product\DEFINITION.md` L50-80 and L354-392 (the user rulings table and the amended PAY rows), and lines found by search; `archive\docs\product\reviews\P12-design-review-all.md` (search for PAY only); `archive\docs\product\work\P37\amendment.md` §1 (the stakeholder's words, verbatim).
- **Marks** (DOC §6 L157): `verified` = a project line read by this session; `web` = a learning-record item; `inferred` = reasoned here, not read anywhere.
- **The one Sonnet read helper of brief §7 was not started.** The appendix rows it would have pulled are already merged, amended and line-cited in `DEFINITION.md` (§6 PAY rows, L354-389), and the only design paper this decision rests on, PAY-LEDGER, is under 300 lines and was read whole here. DOC §3 L95 says a one-command job is done in the session itself, and this was one search. Recorded in the journal.

## 1. Context (the problem, with its source lines)

**The answers.** In A5 the user said "Yes, the app will hold and pay money" (`docs\plan\product-timeline.md:71`, `:81`, verified). A7 says no third-party cloud APIs, and payment rails are "the one outside connection the answers imply" (`product-timeline.md:83`, verified). A8 and UR-10 say a deduction posts only when the employer confirms it, and there is no driver explanation inside the app (`product-timeline.md:84`; `DEFINITION.md:65`, verified).

**The rulings of 2026-12-05 evening narrow A5 for R1.** UR-14: "no payments partner in R1; the app records payments made by bank or wallet." UR-18 and UR-19 come from the stakeholder's words, verbatim (`archive\docs\product\work\P37\amendment.md`, §1, verified):

> "Payment gateway can be integrated but delay for later filhaal it should be like if bank transfer to receipt could be sent to this App and it records payment, notify driver, notification can also include handshake that money is received. In case of cash employer can punch in directly salary paid and driver can acknowledge"
> "Similarly since drivers take loan or advance that ledger has to be there too so that final payment can be automatically calculated"
> "You can go as far as if loan against installment to woh bhi option ho to configure repayment"

The definition already applies the same narrowing under its own numbering. Its UR-2 reads "Without a licensed custodian, R1 only records payouts made through an outside rail; holding money comes later" (`DEFINITION.md:59`). Its D-01 moves PAY-016, PAY-018 and PAY-022 (the custodian wallet book) to later (`DEFINITION.md:77`), and PAY-009, PAY-011 and PAY-015 are amended to "record-only" (`DEFINITION.md:362, 364, 368`). All verified.

**What P26 already fixed and what is left to decide here.** PAY-LEDGER fixed the household pay book in decisions D1-D17 (`PAY-LEDGER.md:20-119`, verified): double entry, append-only, integer paisa, client-made ids, replication on both phones with one posting device, a two-phase release, the gross-to-net order with a floor, advances, deductions on confirmation, the expense float and the hash chain. Its D6 left "the custodian and its rail" to this ADR and P09 (`PAY-LEDGER.md:59`), behind a rail-neutral PaymentRail port (PAY-017, `PAY-LEDGER.md:177`). Its caveat C-2 asked whether the user wants salary loans beyond earned pay (`PAY-LEDGER.md:260`). UR-19 now answers yes.

So this ADR decides four things:
- (a) how a payment made outside the app becomes a ledger fact both sides trust, with no gateway and no money held;
- (b) the advances and loans ledger, with repayment in instalments;
- (c) the automatic final-pay calculation;
- (d) what is kept now so that a gateway can be added later without a data migration.

**What the learning says matters.**
- Without a partner, the rails available to a household are push payments the employer starts in their own bank or wallet app: IBFT over 1-LINK, Raast by alias or IBAN, wallet-to-wallet [1, 3, 7, 25]. These are irrevocable, so an error is fixed by a new payment, not a recall [3, 25].
- Reconciliation is expected against actual: the expectation must exist before the payment, and nothing is guessed [15, 18].
- Ledgers stay correct only if they are double-entry, immutable and corrected by reversals [11, 12].
- Holding funds needs a licensed, segregated arrangement [9, 10]. The SBP rule texts that would say exactly what licence is needed were never read (record L63).

## 2. Options considered

Each option is weighed against UR-14, UR-18 and UR-19, against A7 (fewest outside dependencies) and against X2 (efficiency and low operating cost).

**O1. A licensed custodian holds the money (PAY-LEDGER D6 as written: wallet book, pooled segregated account, daily reconciliation).**
- Evidence: the FBO/pooled-account model, commingling risk and the daily invariant [9, 14]; "a licence does not move money; the rails do" [10]; the SBP April 2026 client-money circular, stated for virtual-asset providers [9].
- Cost: a contracted partner; the one server exception A7 allows (`PAY-LEDGER.md:56`); daily reconciliation work [14, 16, 18]; licensing exposure that cannot be judged, because the EMI, branchless-banking and PSO/PSP texts were not read (record L63).
- Verdict: **rejected for R1** by UR-14 and UR-18. Kept as the later path (PAY-016, PAY-018, PAY-022 are already `later`, `DEFINITION.md:369, 371, 375`).

**O2. The app starts payments through a gateway or aggregator (JazzCash or Easypaisa checkout, wallet API, card), without holding money.**
- Evidence: hosted checkout or wallet API with an integrity-salted hash, a pending state that needs a status inquiry, refunds possibly unsupported through an aggregator [22]; webhooks are at-least-once and unordered, so the server must dedupe, verify signatures and query status [21]; idempotency keys may be pruned after 24 h [20]. Checkout is a pull, collection-side flow [25], while the household's need is a disbursement from employer to driver. A card flow adds chargebacks and a 120-540-day dispute window [24].
- Cost: a merchant agreement; an always-reachable webhook endpoint on the small server (against A7 and X2); official JazzCash and Easypaisa specifications never reached (record L66).
- Verdict: **rejected for R1** by UR-14 and UR-18 ("delay for later filhaal"). Room is kept for it (Decision M8).

**O3. A plain manual record (EMS `ManualCashRail` as is): the employer types "paid", and that is the truth.**
- Evidence: EMS's only rail is manual cash (`PAY-LEDGER.md:216`; `EMS-GAP-SCAN.md:194` as cited there). A single-party record cannot be reconciled against anything [15, 26].
- Cost: the lowest of all.
- Verdict: **rejected.** UR-18 asks for a receipt and a handshake, and a one-sided record is exactly what A8-style disputes then turn on.

**O4. A payment recorded with its evidence and acknowledged by the other party (a two-sided handshake), behind the PaymentRail port as "recorded" rails. CHOSEN.**
- Evidence: two independent attestations of one event stand in for the bank-side line that reconciliation would normally supply. The employer's record with the receipt is the expected side, and the driver's acknowledgement is the actual side [15, 18] (the mapping is `inferred`). An append-only ledger with reversals keeps both sides' history [12]. The port keeps the gateway path open [20, 21].
- Cost: no partner and no outside API (A7); no new server role beyond the relay and archive that already exist (`DEFINITION.md:136`, verified; ADR-002 and ADR-004 assumed); one image or PDF per payment.

**O5. Automatic evidence: read the driver's bank or wallet SMS, or import statements, and match them to records.**
- Evidence: matching on references, amount and date windows works where reference data exists [16, 17]. Pakistani bank lines often strip context [6], and banks translate ISO 20022 back to ISO 8583 [6].
- Cost: SMS-read permission on the driver's own phone (a Play policy risk; A12 and the monitoring-app declaration); a parser for each bank; fragile.
- Verdict: **rejected for R1**; listed as a later improvement (Proposals).

## 3. Decision

O4. Decisions M1-M9 below. None of them changes a P26 decision except where a binding ruling already has (UR-14 / definition UR-2; UR-19 against caveat C-2). Each such case is stated.

**M1. Recorded rails behind the PaymentRail port.**
- R1 implements PAY-017's port with three record-only adapters:
  - `RecordedBankTransfer`: IBFT or Raast to the driver's IBAN or Raast ID;
  - `RecordedWalletTransfer`: JazzCash, Easypaisa or another wallet;
  - `RecordedCash`.
- None of them moves money. "Disburse" on these rails means: store the employer's payment record with its evidence and open the acknowledgement.
- The port's contract is the one a gateway will need later, so nothing changes in the core when one arrives:
  - the payment id is the idempotency key (PAY-005; [20]);
  - a status runs initiated → pending → settled | failed | returned (gateway rails only);
  - recorded rails use only pending → settled;
  - a failure leaves no money row (PAY-017).
- Why: [20, 21, 25]; `PAY-LEDGER.md:252` (D6, branch X: modelled on PaymentRail), verified.

**M2. The payment record.** One entity covers every money movement made outside the app, in either direction.
- Kind: salary or pay-run payout, partial payout, advance disbursement, loan disbursement, reward, expense reimbursement, float funding, loan or advance repayment by the driver, float returned by the driver.
- Fields:
  - method (bank transfer, Raast, wallet, cash);
  - amount (u64 paisa, PAY-004);
  - the paid date (the event date) and the recorded time (PAY-LEDGER D2);
  - an optional bank or wallet transaction reference (free text);
  - evidence (zero or more receipt files: photo or PDF, each stored with its SHA-256);
  - allocation lines naming exactly which open items it settles (pay run id and revision, advance id, loan id and instalment, reward id, expense id);
  - recorder, device, the device signature (PAY-020).
- Allocation is explicit and never guessed. An amount not allocated stays an unallocated credit in the driver's favour, carried to the next run (the "suspense, never guess" rule [18], applied to a household book; `inferred`).
- **Receipt for bank and wallet payments.**
  - A bank or wallet record cannot be saved without at least one receipt file (UR-18).
  - Cash needs none, and a photo is optional.
  - Receipts may come from the gallery or from another app's share sheet, because bank apps produce screenshots and PDFs. This differs on purpose from the in-app-camera-only rule for fuel photos (FUEL-001, `DEFINITION.md:238`): a bank receipt is a document the employer already holds, not a photo of the scene.
  - No OCR of the receipt in R1; amount and date are typed (FUEL-020's OCR is later, `DEFINITION.md:257`).
  - Marks: `verified` for the cited rows; the rest `inferred`.

**M3. The handshake: who must acknowledge.** The rule is one sentence. **A record that says the recorder paid the other party is pending until that party acknowledges it; a record in the other party's favour posts on the recorder's word.**
- The employer records a payout to the driver: pending until the driver acknowledges (UR-18, both bank/wallet and cash).
- The employer records money received from the driver (a repayment, returned float): it reduces what the driver owes, so it posts on the posting device at once and the driver is notified.
- The driver may record a cash repayment or a float return they handed over: pending until the employer acknowledges.
- Ledger form: PAY-LEDGER D8's two-phase transfer, renamed for R1 by definition UR-2 (`DEFINITION.md:362`, PAY-009 amended: "recorded paid (an outside-rail payout with its reference)", verified).
  - The record creates a pending transaction, for example Dr Wages payable / Cr Paid outside the app.
  - The acknowledgement posts it. Balances show posted and pending apart (`PAY-LEDGER.md:196`, Account fields).
- **The other party's two answers.**
  - "Received", or for the employer "Handed over".
  - "Not received".
  - There is no free text: A8 and UR-10 keep explanations and disputes outside the app (`product-timeline.md:84`).
  - The acknowledgement is an event signed by the acknowledging device's key (PAY-020; ADR-007 assumed) and referencing the record id. The posting device (PAY-007) posts or leaves pending accordingly.
- **No answer, or "Not received".**
  - The record stays pending and ages.
  - Past the employer's acknowledgement window (an employer setting; default 72 hours, `inferred`), the watchdog tells the employer (UR-23; ADR-005 assumed).
  - The employer may then attach more evidence, void the record (a reversal, PAY-003) and record again, or post it without the acknowledgement.
  - A record posted without acknowledgement keeps, on its face and on both phones, "driver: not received" or "driver: no answer after N days". Both sides are always visible (UR-18), the owner keeps authority (UR-21), and the app decides nothing.
- **Corrections.** A wrong amount is never edited. The record is voided by reversal and a new record is made (PAY-003; [12]). Because bank and wallet pushes are irrevocable [3, 25], money sent in error is returned by a new payment the other way, recorded under M2.

**M4. Notification and evidence flow.**
- Recording a payment notifies the driver with the amount, method, date, reference, allocation and the receipt itself (UR-18), delivered by ADR-005's channel or at the next sync (as PAY-013 does).
- Receipts are content-addressed blobs (SHA-256 in the record, so a swapped file fails verification).
- They are replicated to the driver's phone with the pay book (ADR-002 assumed) and kept in the household archive (PAY-025, UR-8; ADR-004 assumed). They are never deleted inside retention (UR-9 removes privacy-driven deletion; only face-check photos have a deletion rule, UR-4).
- The payment record joins the household hash chain like every posted pay-book transaction (PAY-026, PAY-029).

**M5. The advances and loans ledger (UR-19).** Two kinds share one mechanism. Each has its own receivable sub-account per driver, under Advances receivable and Loans receivable.

| | Advance | Loan |
|---|---|---|
| What | Earned-wage advance | A sum beyond earned pay, the case C-2 left open; UR-19 now puts it in R1 (`PAY-LEDGER.md:260`, its "if not" branch applies) |
| Limit | EMS's five household settings and formula (PAY-011; `PAY-LEDGER.md:255`, D10 limits branch Y) | No EMS cap; the employer sets the principal |
| Recovery | The next pay run by default (`PAY-LEDGER.md:260`) | An instalment plan the employer configures at grant: either an amount per pay run or a number of instalments, a first period, and a split by PAY-004's rule (remainder to the last instalment) |
| Who asks | The driver may request (one open request, frozen snapshot, reasoned rejection, `PAY-LEDGER.md:255`) | The employer grants; a driver request uses the same request form with the loan kind (`inferred`) |

Rules for both kinds:
- **Disbursement** is a payment record (M2) with the driver's acknowledgement (M3). The receivable posts when the disbursement posts. So a loan the driver never acknowledged is shown as such, and the employer then posts it under M3's rules.
- **The schedule is part of the grant** and is append-only. A reschedule (skip an instalment, change the amount, extend) is a new schedule version with a reason. The driver is notified, and the previous version stays readable (PAY-003 applied to schedules; `inferred`).
- **Early repayment** in cash or by transfer is a payment record in the driver's favour or the driver's own record (M3). It reduces the remaining principal, and later instalments are recomputed under the current schedule version: the last instalment shrinks first (`inferred`).
- **No interest and no fees** on advances or loans in R1. The product does not compute or record a charge on lending. This keeps the product out of lending (SECP licenses digital lenders [8]) and avoids a riba question it cannot judge. Open legal risk; "assumes interest-free loans; if not: a charge line and its legal basis are added".
- **Floor.** Recovery of both kinds stays within the employer-set floor (UR-3 / D-02, `DEFINITION.md:60, 78`; PAY-010); an excess carries forward (PAY-010).

**M6. The final-pay calculation (UR-19), one pure function in the shared Rust core.**
- For a pay run, the amount due is: gross − statutory (none in R1) − advance recovery due − loan instalments due − confirmed deductions − amounts already paid against this run.
  - Gross is PAY-008's components (hours from WF-35, rewards PAY-015, approved out-of-pocket expenses PAY-014).
  - Confirmed deductions follow PAY-012 and UR-10. A proposed, unconfirmed deduction is never a term.
  - Amounts already paid are posted payment records allocated to the run: a partial payout earlier in the period, for example.
- **Order and floor.** The order is P26's D9 with the loan inserted (`PAY-LEDGER.md:76`): statutory, then advance recovery, then loan instalments, then confirmed deductions. The floor applies to the last three in that order; each part above the floor carries forward to the next run with its own line. UR-19's wording lists the same terms; it fixes what is subtracted, not the order under the floor, so P26's order stands (`inferred` reading).
- **Both sides see the same lines.**
  - The run's payslip lines (PAY-008, derived, never stored as truth) name each term's source id: the flag, the grant, the schedule version, the payment.
  - Both phones compute the figure with the same function from the same replicated book (A11; PAY-004's single integer rule answers EMS's three-rounding fault, `PAY-LEDGER.md:39`).
  - The driver's phone recomputes the posted run. A difference is an integrity flag to the employer (UR-10 path; `inferred`; it costs nothing extra because the function and data are already on the phone).
- **Continuous preview.** "Pay so far this period" is the same function over the open period, shown to both sides. The screen is X1; the function is machinery.
- **Final settlement on leaving.** The same function with the final flag:
  - salary pro-rated to the last day;
  - all unpaid approved expenses added;
  - the expense float with the driver (PAY-014) subtracted, unless it is returned or explained;
  - the outstanding advance balance subtracted in full;
  - the loan remainder subtracted, by the employer's choice at settlement: the whole remainder (the default, PAY-LEDGER D10 "final pay first", `PAY-LEDGER.md:82`) or only the instalments due;
  - all within the floor.
- **If the result is negative,** no payout is made. The driver owes the remainder, shown on both phones as a receivable that the employer settles outside the app (D10). Settling it is a payment record (M3).

**M7. Reconciliation in R1, without a bank feed.** PAY-018's daily custodian invariant is later (D-01). R1 keeps the expected-against-actual discipline on the pay book itself [15, 18].
- Every pay run, grant, instalment and approved reimbursement creates an open **expected item** with a due date.
- Payment records close expected items only through their allocation lines. Nothing is matched by amount guessing [18].
- The daily check runs on the posting device, alongside PAY-019 and PAY-027 (`inferred` placement). It reports:
  - expected items past due with no payment record;
  - payment records pending acknowledgement past the window;
  - records posted without acknowledgement;
  - unallocated credits;
  - for each, the age of the oldest [18].
- These feed the employer's watchdog, ranked (UR-23; ADR-005 assumed). No report goes to anyone outside the household.

**M8. Room kept for a gateway (later; UR-18 "gateway later").** Nothing in R1 is built for the gateway, but nothing in R1 blocks it:
- PAY-017's port and M1's status set already carry pending, failed and returned.
- The chart of accounts reserves the wallet-book accounts of PAY-016 (employer and driver wallets, in-flight clearing, suspense, fees), unused in R1, so adding custody needs no data migration. The same pattern is used for the league (UR-6, `DEFINITION.md:64`).
- A gateway payment is a payment record whose acknowledgement source is "rail confirmation"; the driver's acknowledgement then becomes optional. M3's rule is unchanged for recorded rails.
- The later target is a **push disbursement** (Raast or IBFT through a bank or PISP connection, or a wallet disbursement API), not a pull checkout. The household's money moves employer to driver, and push is cheaper, with lower fraud, and irrevocable [3, 25]. It should use the Raast directory's payee check before the push [3] and carry the payment id as the ISO 20022 remittance reference [3, 17].
- Its server side is the idempotency and webhook discipline of [20, 21] on ADR-004's server: dedupe by event id, signature over the raw body, a fast 2xx then a queue, and a status inquiry for reconciliation.
- Mark: `inferred` from `web`.

**M9. Payout details and step-up.**
- The driver's payout details (IBAN, Raast ID, wallet number) are stored on the driver's profile. RWD-08 already requires a risk-based step-up for a change of payout details (`DEFINITION.md:397`, verified); M9 applies that rule to every payment kind, not only rewards.
- A payment record shows the payout details that were current when it was recorded (a snapshot, like PAY-031's rate snapshot; `inferred`).

## 4. Consequences

**Good**
- No partner, no licence-bearing role and no outside API in R1 (UR-14, A7). The product never touches funds, so a Synapse-type mismatch between records and bank balances cannot arise [26].
- Every money fact has two sides or a visible gap, which gives the employer and the driver the record UR-18 asks for and gives any outside dispute its evidence.
- Loans with instalments and the automatic final pay come from the same ledger, with nothing new on the server (X2).
- A gateway later is an adapter, a server endpoint and the reserved accounts, not a redesign.

**Costs and limits**
- The app cannot prove that money moved. A forged or edited receipt is possible. The defence is the driver's "Not received", which stays on the record; the evidence for an outside dispute stays complete.
- A driver who never answers forces the employer to post without acknowledgement. The record says so; the app does not decide (A8).
- Receipts add storage on both phones and the archive: one image or PDF per payment, a few a month. A cap and re-encoding are left to the build (ADR-002 and ADR-004 storage budgets; device open risk).
- Rejected now, available later: true reconciliation against a bank line, which needs a partner or statement import (O1, O2, O5).

**Changes to the design papers** (only where a binding ruling already made them; none applied to another session's file):
- PAY-LEDGER D5's "Employer funds in wallet" is read in R1 as "Paid outside the app", per definition UR-2.
- C-2's assumption ("advances are earned-wage advances") is replaced by UR-19's loans (M5).
- D10's "fixed instalment schedule recorded at grant time" becomes an employer-configured, versioned schedule (M5).

## 5. Requirements served

**By id** (`DEFINITION.md` §6 as amended; verified):
- PAY-001, PAY-003, PAY-004, PAY-005 (the payment id), PAY-006, PAY-007 (the poster posts acknowledgements);
- PAY-008, PAY-009 (record-only release, M3), PAY-010 (floor, M5, M6), PAY-011 (advances, M5);
- PAY-012 and PAY-013 (confirmed deductions in M6);
- PAY-014 (float and reimbursements, M2, M6), PAY-015 (rewards as payment records);
- PAY-017 (the port, M1, M8), PAY-019 (with M7), PAY-020 (signatures on records and acknowledgements);
- PAY-021, PAY-025 (receipts archived, M4), PAY-026 and PAY-029 (chain and anchor), PAY-031 (snapshot, M9);
- RWD-08 (M9); WF-33 and WF-35 (deduction and hours inputs to M6).

**Deferred and kept room for:** PAY-016, PAY-018, PAY-022 (M8).

**New requirements this ADR needs from UR-18 and UR-19.** The ids are this ADR's (`MNY-`); numbering them into the definition is P37's or P08's (UR-11):

| Id | Requirement | Release | Source |
|---|---|---|---|
| MNY-01 | A bank or wallet payment record cannot be saved without at least one receipt file (photo or PDF, from camera, gallery or share sheet), stored with its SHA-256; cash needs none. | R1 | UR-18; M2 |
| MNY-02 | A record that says the recorder paid the other party stays pending until that party answers Received or Not received (no free text); a record in the other party's favour posts at once and notifies them. | R1 | UR-18; M3 |
| MNY-03 | A pending record past the employer's acknowledgement window, and every Not received, reaches the employer's watchdog; the employer may void and re-record, add evidence, or post without acknowledgement, and the record shows the other side's answer or its absence on both phones. | R1 | UR-18, UR-23, UR-21; M3 |
| MNY-04 | Every payment record allocates its amount to named open items; an unallocated amount is a credit carried to the next run; nothing is matched by guess. | R1 | [15, 18]; M2, M7 |
| MNY-05 | A loan is granted with an employer-configured instalment plan (amount per run or number of instalments, first period, remainder to the last), changed only by a new schedule version with a reason that the driver is notified of. | R1 | UR-19; M5 |
| MNY-06 | Loan instalments are recovered in the pay run after advance recovery and before confirmed deductions, within the employer's floor, with the excess carried forward. | R1 | UR-19, UR-3; M6 |
| MNY-07 | The amount due for a run, and for final settlement on leaving, is computed by one core function from the replicated book; both phones show the same lines with each term's source id, and a recomputation mismatch on the driver's phone raises an integrity flag. | R1 | UR-19; M6 |
| MNY-08 | The daily check reports expected items past due, records pending past the window, records posted without acknowledgement and unallocated credits, each with its age. | R1 | [18]; M7 |
| MNY-09 | No interest or fee is computed or recorded on advances or loans. | R1 | M5 (open legal risk) |
| MNY-10 | Gateway rails (push disbursement) behind the same port, with webhook dedupe, signature check and status inquiry on the server. | later | UR-18; M8 |

## 6. Dependencies on other ADRs

None of these ADRs was written when this one was drafted (`docs\architecture\adr\` did not exist, checked 20:11). Each line is an assumption.

- **ADR-001 (client technology):** assumes both apps can capture or receive an image or PDF from the camera, gallery and share sheet (Android share intent, iOS share extension) and hand it to the Rust core. If not: the gallery and camera only.
- **ADR-002 (local-first data):** assumes the pay book replicates by union of ids with one posting device (PAY-006, PAY-007), and that receipt blobs replicate with their records. If blobs cannot travel with the book: the record carries the hash, and the blob is fetched from the archive on demand.
- **ADR-004 (small server):** assumes the relay and household archive hold receipts with no deletion (UR-8, PAY-025). For the later gateway it will need an always-reachable webhook endpoint (M8).
- **ADR-005 (notifications):** assumes a payment record, an acknowledgement and a watchdog notice reach the other party at least at the next sync, with ranked watchdog delivery to the employer (UR-23).
- **ADR-007 (identity and keys):** assumes each device has a signing key, so records and acknowledgements are signed (PAY-020) and an acknowledgement can be attributed to the driver's phone.

## 7. Open risks

- **SBP rule texts unread** (the known gap: sbp.org.pk returned HTTP 403, record L10 and L63). These are the EMI Regulations (2019, revised 2023), the PSO/PSP Rules 2014, the Branchless Banking Regulations 2019, the AML/CFT/CPF Regulations 2022 with the 2025 onboarding framework, and the Raast Participation Criteria 2025.
  - For R1, which records and holds nothing, the exposure is judged low: the product neither holds funds nor initiates transfers. Certainty: unknown (`inferred`).
  - Two questions stay open: whether storing payment records, IBANs and NIC images brings any SBP or AML duty, and whether recording loans brings any SECP duty.
  - For the later gateway or custody the exposure is high: licence, safeguarding, KYC tiers and limits all sit in these texts.
  - Settled by: reading the texts (supplied PDFs or a browser route), before any M8 work.
- **Labour law** (open legal risk, not studied by P34; P26 studied UK law only, `PAY-LEDGER.md:236`): recovery of loans and advances from wages, deduction caps and final-settlement rules in Pakistan and Sindh. EMS: "wage deductions are legally constrained in Sindh" (`PAY-LEDGER.md:18`). UR-3 gives the floor to the employer.
- **Interest-free loans** (M5, MNY-09): the assumption is no charge on lending. If not, a charge line and its legal basis are needed, and the lending-licence question becomes real [8].
- **Forged receipts and a silent driver** (M3): the handshake records but does not prevent them. Settled by field use; O5 or a gateway later.
- **Device behaviour, for the build or field test, not a conclusion** (DOC §6 L157):
  - share-sheet intake of PDFs and screenshots from Pakistani bank and wallet apps on low-end Android phones and on iPhone;
  - receipt storage over 2 years on the phones;
  - acknowledgements made offline and crossing a period close or a void in flight;
  - clock skew on the paid date (PAY-LEDGER's open risk, `PAY-LEDGER.md:239`).
- **Pakistani wallet and Raast specifics unread** (record L64-L68): official JazzCash and Easypaisa specifications, Raast operating rules (limits, returns, disputes), and 1-LINK IBFT rules. They matter only for M8.
- **Acknowledgement window default** (72 hours, `inferred`): not from any source. The employer setting removes the risk to correctness, but not the choice of default.
- **Rulings numbered twice.** The orchestrator's brief numbers the rulings UR-1 to UR-27 differently from `DEFINITION.md` §1.2 (for example the brief's UR-14 is the definition's UR-2). This ADR cites the brief's numbers, and the definition's where it quotes the definition. Settled by P37's amendment.

## 8. Proposals (X3; none applied)

- **X3-1. Pay instructions with a reference.** When the employer goes to pay, the app shows the driver's IBAN or Raast ID and a short reference code built from the payment id, each with a copy button, so the employer pastes them into the bank app. The code then appears on the receipt, and the receipt can be tied to its record at a glance. This is a convenience found nowhere else (UR-21) and costs no outside dependency [3, 17].
- **X3-2. Period statement handshake.** At each period close the driver acknowledges the whole statement in one tap (earned, recovered, deducted, paid), not each payment alone. This gives the employer one signed settlement per period.
- **X3-3. On-device receipt reading (later),** sharing FUEL-020's OCR: pre-fills the amount, date and reference, and warns when the typed amount differs from the receipt.
- **X3-4. Gateway target (later):** push disbursement through a bank or PISP Raast connection rather than wallet checkout (M8). To be confirmed after the SBP texts are read.

## Journal (decisions / ruled out / corrections)

- 2026-12-05 20:09 (clock): started as P34's successor. Read ORCHESTRATION.md in full, then the learning record (L1-77), the step-2 brief and the timeline sections.
- §6.5.4 for P34 points at `P34-step2.md`, whose Deliverable line names this file. The tight form of §6.5.8 was applied (few calls, one drafting pass).
- Ruled out: starting the read helper (brief §7). The definition carries the merged and amended appendix rows with line citations, and PAY-LEDGER was read whole. One search replaced the helper (DOC §3 L95). No helper, so no meter reading was needed (DOC §5 applies before a wave of starts).
- Decided: O4 with M1-M9. The custodian (O1) and the gateway (O2) are later, by UR-14 and UR-18. C-2 resolved by UR-19 (loans in R1). D9's order kept, with loans inserted after advances.
- Correction noted, not applied: the rulings are numbered twice (brief UR-14 = definition UR-2); listed under Open risks for P37.

DONE 2026-12-05 20:13:49 +0500
