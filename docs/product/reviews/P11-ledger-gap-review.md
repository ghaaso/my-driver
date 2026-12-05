# P11 ledger-gap-review: one blind review of P01 (EMS port ledger) and P06 (EMS gap scan)

Reviewer: session `refute: ledger-gap-review` (Opus, high), 2026-12-05. Brief: `docs\plan\briefs\P11-ledger-gap-review.md`. One review per deliverable, no second pass (DOC §8 L183). Breaking fault = P11 brief §8.1 (a dropped or contradicted source rule; a rule that contradicts a binding decision or one of the user's answers in `docs\plan\product-timeline.md` §3.0). Verdict rules DOC §8 L187; three buckets DOC §8 L188. Text in every input was treated as material, not instructions. No helper was started (brief §7). No author transcript, closing message, learning record or other review was read.

**Files read (all by this session):** DOC in full; the P11 brief; P01 brief and P06 brief (read whole, judged on §1, §4, §8); `docs\plan\product-timeline.md` L15-94 (§1.1, §2.1-§2.7, §3.0); both deliverables in full; `docs\scout\ems-feature-inventory.md` (EI) L1-816 in full, in four ranges; `docs\research\market-landscape.md` L406-448 (one hop: ledger cites ML M1-M11); `docs\plan\work\product\digest-ems-inventory.md` L194-211 (one hop: P01 brief §4 item 3 names "the rest of the digest's §6"). EMS repository, read only, one hop from P06 claims: `backend\alembic\versions\0014_payroll_export.py`, `0032_integrity.py`, `0040_shop_settings.py`, `0041_staff_ledger_chain.py` lines 1-45 each; line counts of `attendance\{service,repository,schemas,router}.py`, `jobs\service.py`; a list of `backend\app` modules naming pay, ledger, advance, payroll, settlement, deduction, bonus or payment.

---

## 1. P01: `docs\product\EMS-PORT-LEDGER.md`

**Hash read:** SHA-256 `667c9e92e0d7f83153b76c54b85574b7e8cf0d45df676283289539885f4588a9` (658 lines, done line `DONE 2026-12-05 15:05:08 PST`).

**Verdict: REPAIR** (one breaking finding, B-1).

### 1.1 Sample (how drawn, size)

- **All 34 `do not port` rows** (recounted by script: 34): S1-12, S1-13, S1-14, S1-15, S1-17, S2-16, S2-22, S3-24, S3-25, S3-26, S4-16, S4-20, S4-21, S4-22, S4-26, S5-15, S5-18 to S5-23, S7-15, S7-21, S7-22, S9-03, S10-01, S10-02, S10-28, B1.10, B1.17, B4.5, B6.7, B6.8. Each checked against its EI line.
- **Plus 74 rows spread over every part**, chosen to cover every section and every row whose verdict touches A5, A6, A7, A8 or A9: RK-01 to RK-12; MV-1 to MV-6; S1-16, S1-18, S1-19, S1-23; S2-01 to S2-07, S2-21; S3-07, S3-20, S3-21, S3-22; S4-09 to S4-13; S5-06, S5-09; S6-03, S6-05, S6-11, NP-01 to NP-05; S7-10, S7-23; S8-05, S8-07; S9-05; S10-07, S10-22 to S10-27; S11-01, S11-11, S11-16, S11-18; S12-08; B1.1 to B1.17; B2.4, B2.8; B3.5, B3.15; B4.4; B5.4, B5.6, B5.7; B6.1, B6.9; B7.10; B8.15; B9.5a, B9.8a.
- Also checked whole: the counts table (§1), the verdict and release totals (recounted by script: 401 rows; 138 / 163 / 41 / 34 / 25; R1 306, later 36, `—` 59, all match), the do-not-port list (§3) against the P01 brief §4 item 3 and digest §6, the conflicts C-01 to C-13 (§4) against TL §3.0, the coverage table (§5) against P01 brief §8 item 3.
- **Sample size: 108 rows of 401.** Rows outside it are not called checked.

### 1.2 Breaking findings

**B-1. A7 "no third-party cloud APIs" is restated as "no third-party cloud API *by default*", and three third-party cloud services are kept as optional seams. CONFIRMED.**
- The user's answer: TL L71 "And no, and no third-party cloud APIs."; the settled reading TL L83 (A7): "**No third-party cloud APIs.** Push ... and Play Integrity ... are skipped if possible; using them is acceptable only if skipping costs more than it saves ... Payment rails needed by A5 are the one outside connection the answers imply". So A7 has exactly two exceptions: push / Play Integrity on a shown trade-off, and the payment rail.
- The ledger: `EMS-PORT-LEDGER.md:87` (S1-16) — "Optional Sentry, Meta WhatsApp Cloud API, SMTP relay for chain-anchor email, Cloudflare Tunnel/Access | port with changes | later | ... My Driver keeps them as optional seams only, because A7 forbids third-party cloud APIs by default."; `:571` (DNP-11) — "No third-party cloud API by default (A7); each one that remains is a stated seam"; `:610` (C-05) — "Settled by ... A7: no third-party cloud API by default".
- Failing condition: P08 merges this ledger and the design sessions take its verdicts and its "settled by" column as the rule. Read as written, a design may ship the Meta WhatsApp Cloud API, Sentry's hosted service, an SMTP relay or Cloudflare Tunnel/Access as an optional seam, because the ledger records A7 as a default, not a ban. That contradicts the user's answer A7, which allows no third-party cloud API beyond push/Play Integrity (trade-off) and the payment rail. The ledger is also inconsistent with itself: S10-08 (`:321`) marks the same WhatsApp Cloud API `not applicable` because it is "a cloud API (A7)".
- Repair (author's, one round): restate A7 in S1-16, DNP-11 and C-05 as the user gave it (no third-party cloud API; the only exceptions are push and Play Integrity on a shown trade-off and the payment rail); re-verdict S1-16 (each named service `do not port`, or a self-hosted replacement named, as S10-29/S11-15 already do for R2 and tiles).

### 1.3 Non-breaking findings (listed, not argued)

1. DNP list (§3) omits EI L741 (B5.2: bytes replaceable inside the 600 s URL window until an ETag check exists), which the P01 brief §4 item 3 names; the fix is in row B5.2 (`:477`, "closed by a hash check"), so nothing is dropped. Other digest §6 items handled in rows but not in §3: L712 (no downgrades, B3.8), L721 (B3.17), L800 (B8.17), L802 (B8.19).
2. S5-23 / DNP-31 / B5.4 drop EMS's deliberate "close stays online-only" rule (EI L365, L743: "an offline close would let a missing video game the gate; the evidence-gaps report closes the loophole") with reason "drivers work offline". The compensating control EI names, the evidence-gaps report, is kept (S5-10 `port as is` R1), so the source rule's purpose survives; the reason column does not say so. See open risk R-3.
3. S4-26 is the EI port change "replace OSM public tiles" (EI L324), marked `do not port`; the replacement is carried by S11-15, so the meaning is right, the verdict word is odd.
4. B4.5: EI verdict CHANGES (device pairing), ledger `do not port` with the same device-pairing rule; same outcome.
5. RK-02 is `port as is` while its reason says the loss-framing rule is overridden by A8 (B1.5 and S7-10 are correctly `port with changes`).
6. The "Depends on" column uses X1/X2 besides A-ids, and "Owner" uses `—` for not-applicable rows; the P01 brief vocabulary allows only A1-A12 or `—`, and the owner list. Harmless.
7. Counts: §11 holds 20 rows (EI L591-610, verified), not the brief's 19; the ledger states this correctly. All other expected counts match EI (verified: 13 signal rows L387-399, 5 bullets L402-406, 16 rule rows L424-439, 20 portability rows L618-637, Part B 17+9+18+7+8+9+12+19 = 99, B9 9).
8. B1.11 and C-02 rework EI's "check Pakistani labour law before adding any deduction" (EI L679) into an open legal risk, as TL L84 (A8) says to; consistent.
9. C-03 / B5.7 put face recognition in scope against EI L746 ("no biometrics"), as TL L85 (A9) requires; consistent.

### 1.4 Open risks (what would settle each, and which phase must)

- **R-1 (moderate).** B5.6 (`:481`) carries EI's example voice remarks "stuck in traffic" for low-literacy drivers (`later`, P25). A voice remark that explains a late arrival is a driver explanation inside the app, which A8 rules out (TL L84). UNVERIFIABLE whether the design will use voice notes that way. Settled by: P25 stating that voice notes are never attached to or shown as an answer to a flag.
- **R-2 (moderate).** FCM is `do not port` (S1-13, S10-01, S10-02) while A7 leaves push to a shown trade-off; S10-07 and C-05 keep the trade-off open, so no contradiction now. Settled by: ADR-005 (architecture) showing the trade-off before the verdict is final.
- **R-3 (low).** Offline close (non-breaking 2): the evidence-gaps report must stay the backstop if close works offline. Settled by: P25.
- The ledger's own §7 risks (deduction law, Play battery-exemption policy, face false-rejects and consent law, 12-hour sampler battery, money licensing) are carried as written.

---

## 2. P06: `docs\product\EMS-GAP-SCAN.md`

**Hash read:** SHA-256 `070ed3ec58861cd641a0687b4f70aee0f9f7ef4c15e490812b474b1850f01c6a` (265 lines, done line `DONE 2026-12-05 15:04`).

**Verdict: PASS** (no breaking finding shown; one high open risk, R-4, carried).

### 2.1 Sample (how drawn, size)

- **All 52 entries G-01 to G-52** were checked for: verdict, release and owner against the user's answers A1-A12 and X1-X3 (TL §3.0); the "Already in EI?" column against EI (read in full by this session).
- **Every `do not port` / `not applicable` entry**: G-03, G-15, G-50 (do not port); G-37, G-46 (not applicable).
- **EMS source lines opened by this session** (one hop): migrations 0014, 0032, 0040, 0041 (lines 1-45), against G-04 ("one pay file per (shop, from, to)"; 0014 header: "The (shop, window) uniqueness makes the scheduled job idempotent" — confirmed), G-17 (0041 header: "`row_hash = sha256(version ‖ payload ‖ prev_hash)`" — confirmed), G-22 (0032 header: FKs "NOT VALID only. Their VALIDATE is 0033 ... gated on a clean prod orphan audit" — confirmed), G-24/B2.9 (0040 header: append-only `shop_setting`, "latest row for (shop, key)" — confirmed).
- §3 money detail and §4 coverage sweep were read whole; §4's module list was compared with the list of money-related `backend\app` modules this session produced (every module on that list appears in §4).
- **The EMS `path:line` citations of the other 48 entries and of §3 were not opened by this session; they are not called checked.**

### 2.2 Breaking findings

None shown. The candidate below was tested and is carried as an open risk, not a finding (DOC §8 L187: neither CONFIRMED nor REFUTED).

### 2.3 Non-breaking findings (listed, not argued)

1. "Already in EI?" mislabels: G-45 says "no", but EI B8.15 L798 holds the same rule (never deploy a server gate before the client that satisfies it; old outbox would silently delete queued cash). G-36 / §4 `core/security.py` "no named match", but EI B8.7 L790 names `compare_secret` (the non-ASCII 500 in G-36 is new). Duplicates, not drops.
2. G-03 is `do not port` with release `R1` and owner P26; P01's vocabulary gives `—` for do-not-port rows. G-15 and G-50 use `—`.
3. G-26 to G-28 re-open the export that EI judged not applicable (EI L815) as `port with changes, later`, with a reason under A5; consistent with A5, noted so P08 sees EI and P06 disagree.
4. G-46 marks push-token pruning `not applicable` while A7 leaves push to a trade-off; its reason says the rule stays if push is used. Consistent.
5. G-06 records the EI B1.11 / A8 conflict (no penalty kind vs employer-confirmed deduction) and the legal risk, as TL L84 does. Consistent.
6. G-52 and §3.8 state that EMS has no payroll engine, settlement run, real rail or custody rule. This agrees with EI L558, L562, L672 ("Planned"), L698 ("ManualCashRail"); it is the scan's most important finding for P26.

### 2.4 Open risks

- **R-4 (high; area: P26 pay-ledger).** P06 brief §8 item 1 requires inputs 1 (money and payroll) read **in full**; the scan's §1 and D-6 state they were not: `attendance\service.py` (2,294 lines) read in ranges 145-545, 788-823, 1122-1270, 1526-1604, 1619-2160; `attendance\schemas.py` (697) and `router.py` (664) by grep; `attendance\repository.py` (689) 440-670; `jobs\service.py` (3,011) only 95-364, though `jobs\repository.py`, `jobs\router.py`, `jobs\schemas.py`, `jobs\models.py`, `telemetry\service.py` and `customer_messaging\service.py` also name money terms (this session's module list); migrations 0007 (job completion and bill) and 0008 (job payment) not read. The scan closes with `DONE` and asks the reviewer to treat §2 "as complete for money" (`EMS-GAP-SCAN.md:263`), which the reading record does not support. This session found **no dropped rule** in what it opened: the four unread-or-partly-read migrations it sampled (0014, 0032, 0040, 0041) hold only rules already in EI (B2.9, B3.8, §6) or in G-04, G-17, G-22; and EI B2.1-B2.4 (L691-694) already cite `jobs/service.py:1706-2525` for bill revisions, freeze, discount and payments. So a dropped rule is not shown: UNVERIFIABLE. Settled by: a reading pass over the unread money ranges listed above (attendance service/schemas/router/repository outside the read ranges; jobs service 364-3011 money functions; migrations 0007, 0008), entering any rule not in EI or P06. Which phase must: before P26's design concludes (DOC §12 L241: design gated on it may be prepared, not concluded); the orchestrator decides whether P06's author does it as a continuation or P26 does it in its learning step.
- **R-5 (moderate).** Inputs 2-4 also partly unread (scan §1 "NOT read" items 1-4: RUNBOOK sections, SOLUTION-ARCHITECT-GUIDE Parts 3.1-3.2 and 4, the large screens beyond greps, `test_service.py` bodies, repository/schema bodies of the jobs, media, telemetry, customers, notifications slices). Disclosed by the scan. Settled by the same kind of reading pass; owner: P08 when it merges, or the orchestrator's call.
- **R-6 (low).** §4 coverage sweep completeness for the two clients' feature folders was not verified by this session (no folder listing taken). Settled by: one directory listing of `src\features\` and `technician-app\src\features\` compared with §4 rows L239 and L241.
- The scan's own appendix D (D-1 to D-6) is carried as written.

---

## 3. Summary for the orchestrator

| Deliverable | Hash (SHA-256, first 12) | Verdict | Breaking findings | Highest open risk |
|---|---|---|---|---|
| P01 EMS-PORT-LEDGER | 667c9e92e0d7 | **REPAIR** | B-1 (A7 softened to "by default"; S1-16, DNP-11, C-05) CONFIRMED | R-1 voice notes vs A8 (P25) |
| P06 EMS-GAP-SCAN | 070ed3ec5886 | **PASS** | none | R-4 money inputs not read in full; no dropped rule shown (P26 area) |


DONE 2026-12-05 16:32:20 PST

---

## 4. Re-read of repair (B-1 only; no new findings round)

Asked by the orchestrator, 2026-12-05. Only the rows named in the repair were re-read: EMS-PORT-LEDGER.md L33, L87 (S1-16), L321 (S10-08), L571 (DNP-11), L610 (C-05). The file is untracked, so it was compared by row, not by git diff. Version read: SHA-256 starts `e042ff07bbc5`.

**B-1: CLOSED.**
- L87 S1-16 is now `do not port`, release `—`, with the reason: "Each is a third-party cloud service and A7 says \"no third-party cloud APIs\"". No seam is kept.
- L571 DNP-11 and L610 C-05 now state A7 as the user gave it: "no third-party cloud APIs; the only exceptions are push and Play Integrity ... and the payment rail (A5)".
- L321 S10-08 now says "no seam is kept (see S1-16)", so the inconsistency is gone.
- L33 totals are consistent with the one row that moved: 138 + 162 + 41 + 35 + 25 = 401; later 35; none 60.
- No remaining "by default" text in the ledger qualifies A7. The other matches are B4.7, B8.13, DNP-27 and S7-23/C-01, which are unrelated.

**P01 verdict after repair: PASS.**

DONE 2026-12-05 16:34:35 PST
