# P39 R10 exactness reading

Quotes via WebFetch (a small model answers from the page; quotes are as returned, not independently re-checked).

### G1 On Calibration of Modern Neural Networks — https://arxiv.org/html/1706.04599 — fetched yes
1. ECE (Sec. 2, Eq. 3): "partitions predictions into M equally-spaced bins", weighted average of bin accuracy/confidence difference, each bin weighted |B_m|/n; Table 1 uses M=15 bins. Denominator: n test samples.
2. Temperature scaling (Sec. 4.2): "the simplest extension of Platt scaling, uses a single scalar parameter"; logits divided by T, fit on validation NLL; does not change predicted class (accuracy unchanged).
3. Table 1, ECE % (M=15): CIFAR-100/ResNet110 16.53 -> 1.26 (temp. scaling); ImageNet/DenseNet161 6.28 -> 1.99; ImageNet/ResNet152 5.48 -> 1.86. Histogram binning on CIFAR-100: 2.66; matrix scaling 25.49. Test sets: 10,000 CIFAR, 25,000 ImageNet (Sec. 5).
4. Sec. 6: "Temperature scaling is the simplest, fastest, and most straightforward of the methods" and "surprisingly is often the most effective."

### G2 Selective Classification for Deep Neural Networks — https://arxiv.org/html/1705.08500 — fetched yes
1. Sec. 2: coverage = "the probability mass of the non-rejected region"; selective risk = expected loss on accepted inputs divided by coverage; guarantee: P(selective risk > r*) < delta.
2. Sec. 4: confidence = max softmax output, "softmax response (SR)".
3. Desired risk 0.02, delta 0.001: CIFAR-10 VGG-16 coverage 0.8466, test risk 0.0149, bound 0.0199 (Table 1, ~5,000 test); CIFAR-100 coverage 0.2134, risk 0.0187 (Table 2); ImageNet top-5 VGG-16 coverage 0.5351 (Table 4), ResNet-50 0.5935, risk 0.0189 (Table 6) (~25,000 test).
4. Sec. 5.1: "the test risk is always bounded above by the bound." Footnote 2: no Bonferroni correction across experiments.

### G3 A Gentle Introduction to Conformal Prediction — https://arxiv.org/html/2107.07511 — fetched yes (first 100k of 230k chars read)
1. Eq. 1: "1−α ≤ ℙ(Y_test ∈ 𝒞(X_test)) ≤ 1−α + 1/(n+1)"; "the probability that the prediction set contains the correct label is almost exactly 1−α."
2. Assumption (Sec. 1.1, Thm 1): calibration and test pairs i.i.d.; Sec. 4.4 calls it "null hypothesis of exchangeability". Holds "for any (possibly uninformative) score function and (possibly unknown) distribution."
3. Calibration data (Sec. 1, 3.2): "a moderate number (e.g., 500) of fresh i.i.d. pairs"; guarantee "holds for any n"; "choosing n=1000 ... coverage that is typically between .88 and .92" (for 0.9 target). Table 1: n=22 (eps 0.1) or 102 (eps 0.05) at alpha=0.1, delta=0.1.
4. Guarantee is marginal, averaged over calibration and test draws (Sec. 1); "in the most general case, conditional coverage is impossible to achieve" (Sec. 3.1).
5. Split recipe: score s(x,y); q-hat = ceil((n+1)(1-α))/n quantile of calibration scores; set = {y: s ≤ q-hat}.

### G4 Language Models (Mostly) Know What They Know — https://arxiv.org/html/2207.05221 — fetched yes (first 100k of 140k chars read)
1. Sec. 1, 2: larger models (800M-52B) "well calibrated" on lettered multiple-choice (BIG Bench, MMLU, TruthfulQA, QuALITY, LogiQA); "calibration improves with model size and few-shot prompting".
2. Breaks: "none of the above" option "degraded performance very significantly" and calibration (Sec. 3.1, Fig. 7); True/False reformulation overconfident near tails (Sec. 3.2); RLHF policies look miscalibrated, temperature T=2.5 largely fixes (Sec. 3.3).
3. P(True) (Sec. 4): zero-shot poorly calibrated, often near 50%; few-shot much better; tested on TriviaQA, Lambada, GSM8k, HumanEval, arithmetic.
4. P(IK) value head, trained on TriviaQA (30 samples/question): very well calibrated in-distribution; OOD AUROC (Table 1) 0.928 Mixed-Arithmetic, 0.606 LAMBADA, 0.687 Python synthesis, 0.624 GSM8k; OOD calibration often poor, LAMBADA "terrible".
5. Sec. 6.1 limits: pretrained models only; RLHF-tuned less calibrated; only five sampling datasets.

### G5 UQ and Confidence Calibration in LLMs: A Survey — https://arxiv.org/html/2503.15850 — fetched yes (first 100k of 106k chars)
1. Sec. 2.2.3: confidence estimation families: UQ with confidence estimation, LLM-as-a-judge, trainable estimators; "prompting could be used to elicit verbalized confidence values" (no training); white-box "mostly compute the confidence from the output logits".
2. Sec. 3.4.2: consistency methods "assume that if a model is confident, its outputs should be stable across different sampling conditions."
3. Sec. 2.2.2: "Evaluation typically relies on variants of Expected Calibration Error (ECE)." No ECE figures given; no claim found on whether verbalized or logit confidence is calibrated; no RLHF-calibration discussion found.

### G6 A Survey of Human-in-the-loop for ML — https://arxiv.org/html/2108.00941 — fetched yes (first 100k of 133k chars)
1. Abstract: "aims to train an accurate prediction model with minimum cost by integrating human knowledge and experience."
2. Sec. 3.2.1: people "correct a few annotations proposed by a detector"; Sec. 3.2.2: refined images "are sent back to the input of DIP again" (correction fed back).
3. Sec. 2: active learning picks samples the model cannot recognise, humans label, model retrained; Sec. 2.2: interface "for manual proofreading of automatically processed tags"; Sec. 2.1: method "marked potentially incorrect labels with high sensitivity."
4. Human cost/error: Sec. 1 "annotating all samples is labor-intensive and time-consuming"; Sec. 4.1 coupled systems can cause "continuous amplification of errors"; Sec. 5.2.3 "with the increase of work overload, erroneous decisions are potential to occur."

### G12 Breck et al., data validation for ML (MLSys 2019) — https://research.google/pubs/pub47967/ — fetched yes (abstract only; PDF https://mlsys.org/Conferences/2019/doc/2019/167.pdf returned unreadable binary: body not read)
1. Abstract: "errors in the input data can nullify any benefits on speed and accuracy for training and inference"; system "designed to detect anomalies specifically in data fed into machine learning pipelines."
2. Abstract: deployed in TFX; "hundreds of product teams ... continuously monitor and validate several petabytes of production data per day" (self-reported by authors).
3. Abstract: challenges: pipelines that "soldier on in the face of unexpected patterns, schema-free data, or training/serving skew"; benefits claimed: early detection of errors, model-quality wins, saved debugging hours. Schema and anomaly test details not read.

### G13 Fowler, Accounting Narrative — https://www.martinfowler.com/eaaDev/AccountingNarrative.html — fetched yes
1. The fetched text had no discussion of narrative/explanation of entries; only a list of entries "which represent every change to the Account."
2. Adjustment by replacement: "deletes the incorrect Accounting Transactions and creates the correct set"; you "lose history".
3. Reversal: "you leave the incorrect Accounting Transactions in place, but for each one you post an opposite Accounting Entry to cancel it out." Difference: post "new entries that represent the difference."
4. Transactions "link together the Accounting Entrys involved in a transfer"; accounts "work very well with Event Sourcing."

### G15 Stripe, Ledger — https://stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement — fetched yes (all figures self-reported by Stripe, Feb 2024)
1. Ledger is an immutable append-only log: "Transactions previously published into Ledger cannot be deleted or modified"; state rebuilt by replay; built on double-entry bookkeeping.
2. Invariants: credits/debits offset; clearing accounts reach zero at steady state ("Clearing measures the fraction of Ledger that is appropriately zeroed out"); out-of-order creation/release events matched by identifiers.
3. Detection: nonzero clearing balances; timeliness (delay to Ledger vs threshold); completeness (cross-system ID checks, statistical arrival models); rolled into a DQ score.
4. Self-reported figures: 300 M transactions, $18.6B volume (Black Friday-Cyber Monday); ~5 billion events/day; 99.99% of dollar volume ingested and verified within four days; 99.999% of activity monitored/triaged; money-movement explainability over 99.9999%; DQ readiness target 99.999%.

### G16 Modern Treasury, Enforcing immutability — https://www.moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger — fetched yes
1. "A ledger transaction is mutable while pending and immutable once posted."
2. Pending exists because ACH/wires can fail; a failed one is marked "archived" rather than reversed.
3. Corrections: reverse "by creating a new ledger transaction with the opposite amount", or one new transaction that "sums the two to the correct amount" (difference only).
4. Invariant example: "The sum of all ledger transactions should equal the mutable Order.amount column", with caveat for fees. No database-level enforcement (constraints, triggers, permissions) described on the page.

## Questions raised
1. Which receipt fields can use a single softmax or token-probability confidence, and does temperature scaling on a small validation set hold on a phone model?
2. How many labelled receipts would a conformal calibration set need for a field-level coverage target, and are receipts exchangeable across stores, languages and photo conditions?
3. Where the model self-reports confidence (verbalized), what evidence shows it is calibrated for small local models, given G4 results are for pretrained large models and degrade zero-shot and out of distribution?
4. How is a target error rate on money fields mapped to the share of fields sent to a person (risk-coverage), and is that risk per field or per receipt?
5. What counts as an error when the person confirms without looking (the G6 workload and error-amplification point)?
6. Should user corrections be fed back to recalibrate or retrain, and how is drift in correction rates detected?
7. Is a receipt in "pending" state mutable and "posted" immutable, and what does a correction after posting look like: reversal plus new entry, or difference entry?
8. Which Stripe-style checks (clearing to zero, timeliness, completeness) apply to a household ledger, and what is the equivalent of a data-quality score?

DONE 2026-12-05 21:02:36 +05:00
