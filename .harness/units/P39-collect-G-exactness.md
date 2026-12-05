# P39 collect G: exactness (calibration, abstention, HITL, validation, ledger integrity, tampering)

Web tools (WebSearch, WebFetch) worked. Quotes are limited by the fetch tool to short excerpts; abstracts are paraphrased where the tool refused verbatim text.

## Tried

Searches (all worked, mode standard):
1. On Calibration of Modern Neural Networks Guo temperature scaling
2. Selective Classification for Deep Neural Networks Geifman El-Yaniv
3. gentle introduction to conformal prediction and distribution-free uncertainty quantification
4. Language Models (Mostly) Know What They Know Kadavath
5. Data Validation for Machine Learning Breck 2019 schema skew drift
6. Amazon Augmented AI human review workflow confidence threshold Textract
7. Azure AI Document Intelligence accuracy and confidence scores interpret guidance human review
8. Martin Fowler Accounting Patterns event sourcing audit log
9. NIST SP 800-92 Guide to Computer Security Log Management
10. image forgery detection survey document tampering deep learning
11. double-entry ledger engineering immutable ledger design blog payments
12. human-in-the-loop machine learning survey Wu
13. Google Cloud Document AI human-in-the-loop confidence threshold review
14. survey of uncertainty estimation and confidence calibration in large language models
15. Settles Active Learning Literature Survey
16. Efficient Data Structures for Tamper-Evident Logging Crosby Wallach
17. three-way match reconciliation accounts payable controls purchase order invoice receipt
18. Human-in-the-Loop Machine Learning Monarch Manning book active learning annotation quality

Fetches:
- https://arxiv.org/abs/1706.04599 worked
- https://arxiv.org/abs/1705.08500 worked
- https://arxiv.org/abs/2107.07511 worked
- https://arxiv.org/abs/2207.05221 worked
- https://arxiv.org/abs/2108.00941 worked
- https://learn.microsoft.com/azure/ai-services/document-intelligence/concept-accuracy-confidence worked
- https://docs.aws.amazon.com/sagemaker/latest/dg/a2i-textract-task-type.html worked
- https://www.martinfowler.com/eaaDev/AccountingNarrative.html worked
- https://stripe.com/br/blog/ledger-stripe-system-for-tracking-and-validating-money-movement refused (301 redirect to stripe.dev; not followed automatically)
- https://stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement worked
- https://www.moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger worked
- https://research.google/pubs/pub47967/ worked
- https://arxiv.org/abs/2212.05667 worked
- https://www.martinfowler.com/eaaDev/AuditLog.html worked
- https://csrc.nist.gov/pubs/sp/800/92/final worked
- https://docs.cloud.google.com/document-ai/docs/hitl/concepts failed (page returned only a deprecation-policy text, not the HITL concepts; HITL facts are snippet only)
- https://arxiv.org/abs/2503.15850 worked
- https://research.cs.wisc.edu/techreports/2009/TR1648.pdf partly (PDF binary; only contents list readable)
- https://static.usenix.org/events/sec09/tech/slides/crosby.pdf failed (compressed PDF unreadable)
- https://www.corpay.com/en-NZ/resources/blog/three-way-matching worked
- https://link.springer.com/10.1007/s11042-022-13797-w refused (redirect to a login/authorize host; not followed)

## Resources

| # | Title (authors/publisher, year) | URL | Kind | What it covers | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | On Calibration of Modern Neural Networks (Guo, Pleiss, Sun, Weinberger; ICML 2017) | https://arxiv.org/abs/1706.04599 | paper | Modern nets are poorly calibrated; depth, width, weight decay, batch norm matter; temperature scaling (one-parameter Platt scaling) is the simple fix; ECE metric | wider (general classifier calibration, not extraction) | yes |
| 2 | Selective Classification for Deep Neural Networks (Geifman, El-Yaniv; NeurIPS 2017) | https://arxiv.org/abs/1705.08500 | paper | Turns a trained net into a selective classifier: user sets risk level, model abstains to meet it; softmax-response threshold; CIFAR, ImageNet | wider (general reject option) | yes |
| 3 | A Gentle Introduction to Conformal Prediction and Distribution-Free UQ (Angelopoulos, Bates; 2021, v6 2022) | https://arxiv.org/abs/2107.07511 | tutorial paper | Prediction sets with user-set coverage without model/distribution assumptions; risk control; extensions to structured outputs, shift, abstaining models | wider | yes |
| 4 | Language Models (Mostly) Know What They Know (Kadavath et al., Anthropic; 2022) | https://arxiv.org/abs/2207.05221 | paper | LM self-evaluation: P(True), P(IK); calibration on multiple-choice/true-false; weaker on new tasks | wider (LLM self-confidence generally) | yes |
| 5 | Uncertainty Quantification and Confidence Calibration in LLMs: A Survey (Liu et al.; 2025) | https://arxiv.org/abs/2503.15850 | survey | Taxonomy of LLM UQ by compute cost and four dimensions (input, reasoning, parameter, prediction); supports selective prediction | wider | yes |
| 6 | A Survey of Human-in-the-loop for Machine Learning (Wu et al.; 2021, FGCS 2022) | https://arxiv.org/abs/2108.00941 | survey | HITL from a data view: data processing, interventional training, system-independent designs; NLP and vision | wider | yes |
| 7 | Active Learning Literature Survey (Settles; UW-Madison TR 1648, 2009) | https://research.cs.wisc.edu/techreports/2009/TR1648.pdf | survey | Query scenarios (membership synthesis, stream-based, pool-based) and query strategies | wider (a little above the case; about choosing items for humans to label) | partly (contents list only) |
| 8 | Human-in-the-Loop Machine Learning (Monarch/Munro; Manning, 2021) | https://www.manning.com/books/human-in-the-loop-machine-learning | book | Annotation, annotation quality control, active learning (uncertainty and diversity sampling), interfaces | wider | snippet only |
| 9 | Interpret and improve model accuracy and confidence scores (Microsoft Learn, Azure AI Document Intelligence; updated 2026) | https://learn.microsoft.com/azure/ai-services/document-intelligence/concept-accuracy-confidence | vendor method doc (cloud service) | Field/word/table-cell confidence; accept-or-review use; near-100% target for financial records; accuracy-vs-confidence table | equal (document extraction with review; method only) | yes |
| 10 | Use Amazon Augmented AI with Amazon Textract (AWS SageMaker docs) | https://docs.aws.amazon.com/sagemaker/latest/dg/a2i-textract-task-type.html | vendor method doc (cloud service; closed to new customers) | Human-review activation: low confidence in range, missing keys, random sample | equal | yes |
| 11 | Document AI Human-in-the-Loop overview and concepts (Google Cloud) | https://docs.cloud.google.com/document-ai/docs/hitl/concepts | vendor method doc (cloud service; reported deprecated) | Field-level and document-level confidence filters sending pages to review | equal | snippet only (fetch returned wrong content) |
| 12 | Data Validation for Machine Learning (Breck et al., Google; MLSys 2019) | https://research.google/pubs/pub47967/ | paper | TFX data validation: schema, skew, drift checks on production data | wider (pipeline-level validation) | yes |
| 13 | Patterns for Accounting (Martin Fowler) | https://www.martinfowler.com/eaaDev/AccountingNarrative.html | engineering pattern page | Accounting transactions with Event Sourcing; Reversal Adjustment and Retroactive Event for corrections | wider | yes |
| 14 | Audit Log (Martin Fowler) | https://www.martinfowler.com/eaaDev/AuditLog.html | pattern page | Simple record of what happened and when; hard to read as it grows | wider | yes |
| 15 | Ledger: Stripe's system for tracking and validating money movement (Stripe, 2024 era) | https://stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement | engineering blog | Immutable event log, double-entry, clearing checks, data-quality metrics | wider (self-reported figures) | yes |
| 16 | Enforcing immutability in your double-entry ledger (Modern Treasury) | https://www.moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger | engineering blog | Pending vs posted; posted entries immutable; correct by reversal or difference entry | wider | yes |
| 17 | Guide to Computer Security Log Management, SP 800-92 (NIST, 2006) | https://csrc.nist.gov/pubs/sp/800/92/final | standard | High-level log management guidance; Rev. 1 draft (2023) exists | wider (a little above the case; organisation-scale logging) | yes |
| 18 | Fighting Malicious Media Data: Tampering Detection and Deepfake Detection survey (2022) | https://arxiv.org/abs/2212.05667 | survey | Deep-learning detection of image tampering and deepfakes | wider (natural images, not documents) | yes |
| 19 | Efficient Data Structures for Tamper-Evident Logging (Crosby, Wallach; USENIX Security 2009) | https://static.usenix.org/events/sec09/tech/slides/crosby.pdf | paper slides | History tree vs hash chain for auditable logs | wider | snippet only |
| 20 | Three-way matching (Corpay blog; also Sage, Microsoft Learn) | https://www.corpay.com/en-NZ/resources/blog/three-way-matching | industry explainer | Match PO, goods receipt, invoice; tolerance; exceptions go to human review | equal-ish (reconciliation control; not a technical source) | yes |

Note: no wider source found for document-specific forgery (receipts, forms): the survey searches returned natural-image forgery surveys only (#18 and snippet-only Springer/IEEE surveys of copy-move and splicing, not fetched).

## Facts seen

- Guo et al.: "temperature scaling -- a single-parameter variant of Platt Scaling" works on most datasets; abstract also says modern nets "are poorly calibrated" (https://arxiv.org/abs/1706.04599, fetched). Temperature scaling does not change accuracy (snippet, search summary).
- Geifman & El-Yaniv: a user sets a desired risk level; the classifier abstains to meet it; selection is a threshold on softmax response (snippet); for ImageNet top-5, 2% error guaranteed with probability 99.9% at about 60% coverage (https://arxiv.org/abs/1705.08500, fetched, authors' figure).
- Angelopoulos & Bates: conformal sets contain the true outcome with a user-specified probability (e.g. 90%), valid "without distributional or model assumptions", works with any pretrained model; covers models that abstain (https://arxiv.org/abs/2107.07511, fetched).
- Kadavath et al.: larger models are well calibrated on multiple-choice and true/false when formatted properly; P(IK) generalises partly across tasks but calibration drops on new tasks (https://arxiv.org/abs/2207.05221, fetched).
- Azure: "Field confidence indicates an estimated probability between 0 and 1 that the prediction is correct... 0.95... likely correct 19 out of 20 times. For scenarios where accuracy is critical, confidence can be used to determine whether to automatically accept the prediction or flag it for human review." (https://learn.microsoft.com/azure/ai-services/document-intelligence/concept-accuracy-confidence, fetched).
- Azure: "It's best to target a score of 80% or higher. For more sensitive cases, like financial or medical records, we recommend a score of close to 100%." (same page; vendor guidance).
- Azure: check both read (OCR) confidence and extraction confidence; "The confidence of the read results doesn't affect the confidence of the key/value extraction results, so you should check both." (same page).
- AWS A2I with Textract activation conditions: review by key confidence, missing keys, confidence in a range, and "Randomly send a sample of forms to humans for review." (https://docs.aws.amazon.com/sagemaker/latest/dg/a2i-textract-task-type.html, fetched). The page notes A2I "is no longer open to new customers".
- Google Document AI HITL: field-level and document-level thresholds; one field below threshold sends the page; threshold 100% sends everything (snippet only; reported deprecated, status unclear).
- Breck et al.: data validation checks incoming data against a schema, with skew and drift comparators; deployed in TFX on "several petabytes of production data per day" (https://research.google/pubs/pub47967/, fetched; self-reported).
- Fowler: "Accounts keep track of the monetary consequences of events, which means they work very well with Event Sourcing"; correct by Reversal Adjustment: "you leave the incorrect Accounting Transactions in place" (https://www.martinfowler.com/eaaDev/AccountingNarrative.html, fetched); replacement "means you lose history".
- Stripe Ledger: "At its core, Ledger is an immutable log of events"; published transactions "cannot be deleted or modified"; "A single missing, late, or incorrect transaction immediately creates a detectable accuracy issue" (https://stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement, fetched; self-reported). Figure "99.99% of our dollar volume is fully ingested and verified within four days" (self-reported).
- Modern Treasury: "A ledger transaction is mutable while pending and immutable once posted"; correction by new reversing transaction or a difference entry (https://www.moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger, fetched; vendor).
- Three-way match: matches PO, goods receipt and invoice; tolerance "usually 2-5% or $50, whichever is greater" (vendor claim); outside tolerance goes to human review (https://www.corpay.com/en-NZ/resources/blog/three-way-matching, fetched).
- Fowler Audit Log: "Audit Log is easy to write but harder to read, especially as it grows large." (https://www.martinfowler.com/eaaDev/AuditLog.html, fetched).
- Crosby & Wallach: hash-chain audit is linear time; history tree gives logarithmic audits (snippet only, search summary; PDF unreadable).
- Forgery surveys found cover copy-move and splicing in natural images, with no document or receipt survey surfaced (snippet, search result summary).

DONE 2026-12-05 20:54:58 +05:00
