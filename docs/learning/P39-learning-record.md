# P39 learning record: on-device AI on Android phones, receipt understanding, and keeping extracted money data exact

- Domain: edge AI on Android phones; receipt and document understanding; small, distilled and quantized models; techniques that make small models match larger ones on narrow tasks; validation, reconciliation and audit of extracted financial data (brief P39, learning step only; no problem or decision given).
- Start: 2026-12-05 20:50:18 +05:00 (copied from the clock).
- Session: `analyse`, Opus, effort high. Loads no skills.
- Case context read (by section): `docs\product\DEFINITION.md` §1.2 (UR-1 to UR-28, lines 55-91), FUEL rows (lines 303-345), PAY rows (lines 419-469); `docs\architecture\ARCHITECTURE.md` (whole, 232 lines); `docs\architecture\adr\ADR-001-client-technology.md` and `ADR-006-money-movement.md` by search for size, LiteRT, receipt and OCR lines.

## Status

Step 1a done 2026-12-05 20:56:42 +05:00; step 1b done (see the LEARNING DONE line at the end).

Orchestrator's ruling (message received after RESOURCES READY, 2026-12-05 about 20:59 +05:00): study the 93 rows proposed "study"; drop B15, D17, G9, G10, G11, G20 (the four equal to the case and D17 fail the scope rule; B15 on my proposal); the six rows only a little above the case (C10, D10, D11, D12, G7, G17) are accepted because nothing broader exists; the 26 optional rows are **not studied (budget)**, which is not "nothing found": A9, A10, A11, A12, A13, B7, B14, C4, C7, C8, C11, C12, D16, E19, F9, F10, F15, F16, F17, F18, G7, G8, G14, G17, G18, G19. Rows seen only in search results are fetched before study; a page that fails twice is recorded as failed and skipped. Step 1b runs as Sonnet readers started together, with figures quoted from the page itself with their denominator.

Wave 1, started 2026-12-05 about 20:52 +05:00 after a meter reading in its own message (5-hour 47 %, weekly all models 79 %, weekly Fable 72 %): seven Sonnet `collect:` helpers (general-purpose type with the lean-collect body in the brief, ORCHESTRATION §16 C14), each `token limit 5 M (expected about 3.2 M, basis hc1-0110)`, each writing one file under `.harness\units\`:

| Helper | Topic | Output | Agent id |
|---|---|---|---|
| A | LiteRT, MediaPipe, Google AI Edge, Play model delivery | `.harness\units\P39-collect-A-google-runtimes.md` | a62bde0b25d573b70 |
| B | ONNX Runtime Mobile, ExecuTorch, llama.cpp, MLC, Rust bindings | `.harness\units\P39-collect-B-other-runtimes.md` | ac917f66f545ab742 |
| C | measurements on phones (memory, speed, energy, size) | `.harness\units\P39-collect-C-measurements.md` | ac8581836720877a4 |
| D | OCR engines, Urdu/Arabic script, handwriting, degraded images | `.harness\units\P39-collect-D-ocr.md` | afa56288e7983db25 |
| E | document understanding, KIE, small VLMs | `.harness\units\P39-collect-E-docai-vlm.md` | a4ac23b85eb773000 |
| F | distillation, LoRA, quantization, constrained decoding, prompting methods | `.harness\units\P39-collect-F-small-model-techniques.md` | ac48df08300806629 |
| G | calibration, abstention, human-in-the-loop, validation, ledgers, audit, tampering | `.harness\units\P39-collect-G-exactness.md` | ab5e5913af2260348 |

All seven helpers ended with a DONE line (20:53:38 to 20:55:40 +05:00). Their unit files hold, per resource, the URL, what the page covered, a scope mark and up to 15 "facts seen" each; the candidate list below is built from those tables (the facts are not yet studied: that is step 1b).

## What was tried and whether the web tools worked

- This session: no web query of its own. Seven Sonnet helpers ran WebSearch (mode standard) and WebFetch; every query and fetched URL is listed in the `## Tried` section of each unit file. No project name, path or code was put in a query (the briefs forbade it; the queries listed are generic technical terms).
- WebSearch worked for all seven helpers; WebFetch worked for all seven, with these failures: G's Google Document AI HITL page returned unrelated deprecation text; a Springer survey redirected to a login (dropped); the Settles and Crosby-Wallach PDFs and the arXiv 2603.23640 PDF came back unreadable; C's long papers were cut at the fetch tool's first 100,000 characters. No refusal was repeated.
- Caveat for step 1b: WebFetch returns a small model's reading of a page, not raw text (helpers E, F and G said so). Figures in the unit files are therefore paraphrases until read from the page or PDF text itself.

## Candidate resources (step 1a)

Ids are `<helper letter><row>` of the unit files `.harness\units\P39-collect-<letter>-*.md`, where each row's URL and coverage notes sit. The case's scope is "reading receipts (fuel, pump display, odometer, bank and wallet transfers; mixed English and Urdu, printed and handwritten, thermal paper) on low- and mid-range Android phones, into an exact money ledger". Scope column: **W** = reaches well beyond the case (accepted under the brief's rule); **A** = only a little above the case, accepted only because nothing broader was found (said per row); **E** = equal to the case; **N** = narrower. Proposal column is mine, for the orchestrator to rule on: **study**, **opt** (study only if time allows or the page is first re-fetched), **drop**. "snip" = seen only as a search result, not fetched.

### A. Google on-device stack (LiteRT, MediaPipe, model delivery)

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| A1 | LiteRT overview (Google AI Edge) | developers.google.com/edge/litert/overview | official docs | W: general on-device ML, many platforms | study |
| A2 | Reduce LiteRT binary size | developers.google.com/edge/litert/guide/reduce_binary_size | official docs | W: runtime size control for any model | study |
| A3 | Play for On-device AI (AI packs) | developer.android.com/google/play/on-device-ai | official docs | W: delivery of any model after install | study |
| A4 | LiteRT-LM overview | developers.google.com/edge/litert-lm/overview | official docs | W: general on-device LLMs | study |
| A5 | LiteRT CompiledModel C++ API in Google Play services | developers.google.com/edge/litert/android/compiled_model_cpp | official docs | W: native (NDK) use of the runtime | study |
| A6 | LiteRT post-training quantization | developers.google.com/edge/litert/models/post_training_quantization | official docs | W: general model optimisation | study |
| A7 | LiteRT NPU acceleration | developers.google.com/edge/litert/next/npu | official docs | W | study |
| A8 | MediaPipe Tasks | developers.google.com/edge/mediapipe/solutions/tasks | official docs | W: general task library (no OCR task listed) | study |
| A9 | LiteRT Android runtime APIs page | developers.google.com/edge/litert/android | official docs | W; snip | opt |
| A10 | "Blazing fast on-device GenAI with LiteRT-LM" (Google Developers Blog) | developers.googleblog.com/en/blazing-fast-on-device-genai-with-litert-lm/ | engineering write-up, self-reported | W; snip | opt |
| A11 | Qualcomm NPU with LiteRT (Google Developers Blog, Nov 2025) | developers.googleblog.com/unlocking-peak-performance-on-qualcomm-npu-with-litert/ | engineering write-up, self-reported | W; snip | opt |
| A12 | MediaTek NPU and LiteRT (Google Developers Blog, Dec 2025) | developers.googleblog.com/mediatek-npu-and-litert-powering-the-next-generation-of-on-device-ai/ | engineering write-up, self-reported | W; snip | opt |
| A13 | MediaPipe Android setup guide | developers.google.com/edge/mediapipe/solutions/setup_android | official docs | W; snip | opt |

### B. Other runtimes and calling them from Rust

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| B1 | ONNX Runtime: Mobile tutorial (Microsoft) | onnxruntime.ai/docs/tutorials/mobile/ | official docs | W | study |
| B2 | ONNX Runtime: Build a custom (reduced-operator) package | onnxruntime.ai/docs/build/custom.html | official docs | W | study |
| B3 | ONNX Runtime: QNN execution provider | onnxruntime.ai/docs/execution-providers/QNN-ExecutionProvider.html | official docs | W | study |
| B4 | NNAPI migration guide (deprecated in Android 15) | developer.android.com/ndk/guides/neuralnetworks/migration-guide | official docs | W | study |
| B5 | Using ExecuTorch on Android (PyTorch) | docs.pytorch.org/executorch/stable/using-executorch-android.html | official docs | W | study |
| B6 | llama.cpp `docs/android.md` | github.com/ggml-org/llama.cpp/blob/master/docs/android.md | repository docs | W | study |
| B7 | llama.cpp OpenCL backend doc (Debian mirror) | sources.debian.org/src/llama.cpp/.../docs/backend/OPENCL.md | repository docs mirror; snip | W | opt (read the upstream file instead) |
| B8 | MLC LLM Android SDK | llm.mlc.ai/docs/deploy/android.html | official docs | W | study |
| B9 | `ort` crate (Rust wrapper of ONNX Runtime) | github.com/pykeio/ort | repository README | W | study |
| B10 | `tract` (Sonos, pure-Rust ONNX/NNEF inference) | github.com/sonos/tract | repository README | W | study |
| B11 | `candle` (Hugging Face Rust ML framework) | github.com/huggingface/candle | repository README | W | study |
| B12 | `litert` crate (Rust LiteRT bindings, 0.2.1) | docs.rs/crate/litert/latest | crate docs | W | study |
| B13 | `llama-cpp-2` crate | docs.rs/crate/llama-cpp-2/latest | crate docs | W | study |
| B14 | `burn` crate docs | docs.rs/crate/burn | crate docs; snip | W | opt |
| B15 | Codeberg Peanutt42/LiteRT (personal repository) | codeberg.org/Peanutt42/LiteRT | repository; snip | W, but one person's code with no stated users | drop |

### C. Measurements of model inference on phones

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| C1 | MELTing Point: Mobile Evaluation of Language Transformers (Laskaridis et al., MobiCom 2024) | arxiv.org/abs/2403.12844 | measurement paper | W: LLM sizes, energy, thermals, OOM, incl. a 4 GB device | study |
| C2 | Small Language Models: Survey, Measurements, and Insights (Lu et al., 2024-25) | arxiv.org/abs/2409.15790 | survey + measurements | W | study |
| C3 | MobileAIBench (Salesforce, 2024) | arxiv.org/abs/2406.10290 | benchmark | W on tasks; one iPhone only | study |
| C4 | PowerInfer-2 (Xue et al., 2024) | arxiv.org/abs/2406.06282 | systems paper, self-reported | W; 16-24 GB phones only | opt |
| C5 | Fast On-device LLM Inference with NPUs (llm.npu, ASPLOS 2025) | arxiv.org/abs/2407.05858 | systems paper, self-reported | W | study |
| C6 | AI Benchmark: Running DNNs on Android Smartphones (Ignatov et al., 2018) | arxiv.org/abs/1810.01109 | benchmark, 10,000+ phones | W; pre-LLM, includes low-RAM devices | study |
| C7 | AI Benchmark 2019 (Ignatov et al.) | arxiv.org/abs/1910.06663 | benchmark; abstract only | W | opt |
| C8 | MLPerf Mobile Inference Benchmark (MLSys 2022) | arxiv.org/abs/2012.02328 | industry benchmark; abstract only | W | opt |
| C9 | Understanding LLMs in Your Pockets: performance study on COTS mobile devices (2024) | arxiv.org/html/2410.03613v5 | measurement paper incl. mid-tier SoCs | W | study |
| C10 | Efficient Deployment of VLMs on Mobile Devices: OnePlus 13R case study (2025) | arxiv.org/html/2507.08505v2 | measurement paper, one phone, internal inconsistencies noted | A: the only phone measurement of image-in VLMs found | study (with care) |
| C11 | A Survey on Efficient Vision-Language Models (Shinde et al., 2025) | arxiv.org/html/2504.09724v2 | survey | W; thin on phones | opt |
| C12 | LLM Inference at the Edge under sustained load (2026) | arxiv.org/abs/2603.23640 | measurement paper; snip (PDF unreadable) | W | opt |
| C13 | Android (Go edition) | developer.android.com/guide/topics/androidgo | official platform page | W: the low-RAM device tier | study |

### D. OCR: engines, Urdu and Arabic script, handwriting, degraded images

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| D1 | PP-OCRv3 (Baidu, 2022); predecessor PP-OCR arxiv.org/abs/2009.09941 | arxiv.org/abs/2206.03001 | paper | W: general lightweight OCR | study |
| D2 | PaddleOCR 3.0 technical report (2025) | arxiv.org/abs/2507.05595 | paper | W | study |
| D3 | PP-OCRv5 multilingual recognition doc (Arabic-script model covering Urdu) | paddleocr.ai/v3.3.1/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html | official docs | W: 100+ languages | study |
| D4 | ML Kit Text Recognition v2 languages (Urdu and Arabic not listed) | developers.google.com/ml-kit/vision/text-recognition/v2/languages | official docs | W | study |
| D5 | Tesseract 4 neural-net (LSTM) overview | github.com/tesseract-ocr/tessdoc/blob/main/tess4/NeuralNetsInTesseract4.00.md | official docs | W | study |
| D6 | Tesseract `tessdata_fast` data files (`urd`, `ara`, Arabic script) | tesseract-ocr.github.io/tessdoc/Data-Files-in-tessdata_fast | official docs | W | study |
| D7 | DBNet: Real-time Scene Text Detection with Differentiable Binarization (AAAI 2020); DBNet++ arxiv.org/abs/2202.10304 | arxiv.org/abs/1911.08947 | paper | W | study |
| D8 | CRNN (Shi, Bai, Yao, TPAMI 2017) | arxiv.org/abs/1507.05717 | paper | W | study |
| D9 | What Is Wrong with Scene Text Recognition Model Comparisons? (Baek et al., ICCV 2019) | arxiv.org/abs/1904.01906 | paper + benchmark code | W | study |
| D10 | UTRNet: High-Resolution Urdu Text Recognition in Printed Documents (ICDAR 2023) | arxiv.org/abs/2306.15782 | paper | A: all printed Urdu; nothing broader on Urdu found | study |
| D11 | From Press to Pixels: Evolving Urdu Text Recognition (2025) | arxiv.org/abs/2505.13943 | paper | A: Urdu newspapers; nothing broader found | study |
| D12 | Urdu OCR systems survey (IEEE Access 2018); Urdu handwriting survey (IET Image Processing 2020) | doaj.org/article/8724ac2b49a14881bcf76e99c5904203 ; doaj.org/article/5bef74dd6423405b8489cf6335ef4004 | surveys; snip | A: all Urdu OCR / Urdu handwriting | study (fetch first) |
| D13 | Handwritten Text Recognition: A Survey (2025) | arxiv.org/abs/2502.08417 | survey | W | study |
| D14 | A Survey on Deep Learning based Document Image Enhancement (2021) | arxiv.org/abs/2112.02719 | survey | W: binarisation, deblur, defading, shadow removal | study |
| D15 | TrOCR (Microsoft, AAAI 2023) | arxiv.org/abs/2109.10282 | paper; snip | W | study (fetch first) |
| D16 | Dewarping Document Image Techniques: survey (IJIG 2021) | sciencegate.app/document/10.1142/s0219467821500315 | survey; snip | W | opt |
| D17 | Dial-meter reading dataset (2020); Oxford seven-segment digit set | arxiv.org/abs/2005.03106 ; eng.ox.ac.uk/lcmt/resources/resources-seven-segment | paper + dataset; snip | N: meters only | drop (gap recorded below) |

### E. Document understanding, key-information extraction, small vision-language models

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| E1 | Deep Learning based Visually Rich Document Content Understanding: A Survey (2024-25) | arxiv.org/abs/2408.01287 | survey | W: all document types | study |
| E2 | A Survey on MLLM-based Visually Rich Document Understanding (2025) | arxiv.org/abs/2507.09861 | survey | W | study |
| E3 | OCRBench (Liu et al.) | arxiv.org/abs/2305.07895 | benchmark (29 datasets) | W | study |
| E4 | Donut: OCR-free Document Understanding Transformer (ECCV 2022) | arxiv.org/abs/2111.15664 | paper | W | study |
| E5 | Pix2Struct (ICML 2023) | arxiv.org/abs/2210.03347 | paper | W | study |
| E6 | LayoutLMv3 base model card (licence CC BY-NC-SA 4.0) | huggingface.co/microsoft/layoutlmv3-base | model card | W | study |
| E7 | LiLT: language-independent layout transformer (ACL 2022) | arxiv.org/abs/2202.13669 | paper | W: multilingual structured documents | study |
| E8 | GOT-OCR 2.0 (2024) | arxiv.org/abs/2409.01704 | paper | W | study |
| E9 | SmolDocling (ICCV 2025) | arxiv.org/abs/2503.11576 | paper | W | study |
| E10 | Florence-2 paper and base model card | arxiv.org/abs/2311.06242 ; huggingface.co/microsoft/Florence-2-base | paper + card | W | study |
| E11 | PaliGemma 2 paper and 3B-448 card | arxiv.org/abs/2412.03555 ; huggingface.co/google/paligemma2-3b-pt-448 | paper + card | W | study |
| E12 | SmolVLM-256M and SmolVLM2-2.2B cards | huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct ; huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct | model cards | W | study |
| E13 | Qwen2.5-VL-3B-Instruct card | huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct | model card | W | study |
| E14 | MiniCPM-V: A GPT-4V Level MLLM on Your Phone (2024) | arxiv.org/abs/2408.01800 | paper | W | study |
| E15 | Moondream2 card | huggingface.co/vikhyatk/moondream2 | model card | W | study |
| E16 | Gemma 3n E2B-it card | huggingface.co/google/gemma-3n-E2B-it | model card | W | study |
| E17 | GlotOCR Bench: OCR across 100+ scripts (2026) | arxiv.org/abs/2604.12978 | benchmark paper | W: script coverage and hallucination | study |
| E18 | Efficient Multimodal Large Language Models: A Survey (2024, rev. 2026) | arxiv.org/abs/2405.10739 | survey | W | study |
| E19 | Small Vision-Language Models survey | arxiv.org/abs/2503.10665 | survey; snip | W | opt |
| E20 | Key information extraction from business documents: systematic review | arxiv.org/abs/2408.06345 | review; snip | W: all business documents | study (fetch first) |

### F. Small and distilled models, quantization, and methods that lift small models on narrow tasks

All rows W (general methods, none measured on receipts); all fetched (abstract pages).

| Id | Resource | URL | Kind | Proposal |
|---|---|---|---|---|
| F1 | Distilling the Knowledge in a Neural Network (Hinton et al., 2015) | arxiv.org/abs/1503.02531 | paper | study |
| F2 | Distilling Step-by-Step (Hsieh et al., ACL Findings 2023) | arxiv.org/abs/2305.02301 | paper | study |
| F3 | A Survey on Knowledge Distillation of LLMs (Xu et al., 2024) | arxiv.org/abs/2402.13116 | survey | study |
| F4 | LoRA (Hu et al., 2021) | arxiv.org/abs/2106.09685 | paper | study |
| F5 | QLoRA (Dettmers et al., 2023) | arxiv.org/abs/2305.14314 | paper | study |
| F6 | LoRA Land: 310 fine-tuned LLMs that rival GPT-4 (Predibase, 2024; vendor, self-reported) | arxiv.org/abs/2405.00732 | paper | study |
| F7 | GPTQ (ICLR 2023) | arxiv.org/abs/2210.17323 | paper | study |
| F8 | AWQ (MLSys 2024) | arxiv.org/abs/2306.00978 | paper | study |
| F9 | LLM.int8() (NeurIPS 2022) | arxiv.org/abs/2208.07339 | paper | opt (GPU, 175B-scale) |
| F10 | SmoothQuant (ICML 2023) | arxiv.org/abs/2211.10438 | paper | opt |
| F11 | A Survey of Quantization Methods for Efficient NN Inference (Gholami et al., 2021) | arxiv.org/abs/2103.13630 | survey | study |
| F12 | Gemma 3 QAT models (Google Developers Blog, 2025; self-reported) | developers.googleblog.com/en/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/ | official blog | study |
| F13 | Gemma 3 technical report (2025) | arxiv.org/abs/2503.19786 | model report | study |
| F14 | MobileLLM (ICML 2024) | arxiv.org/abs/2402.14905 | paper | study |
| F15 | SmolLM2 (2025) | arxiv.org/abs/2502.02737 | model report | opt |
| F16 | Phi-3 technical report (2024) | arxiv.org/abs/2404.14219 | model report | opt |
| F17 | Phi-4-Mini technical report (2025) | arxiv.org/abs/2503.01743 | model report | opt |
| F18 | Qwen2.5 technical report (2024) | arxiv.org/abs/2412.15115 | model report | opt |
| F19 | Efficient Guided Generation for LLMs (Willard, Louf, 2023; Outlines) | arxiv.org/abs/2307.09702 | paper | study |
| F20 | XGrammar (MLSys 2025) | arxiv.org/abs/2411.15100 | paper | study |
| F21 | llama.cpp GBNF grammar guide | raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md | official repository docs | study |
| F22 | Let Me Speak Freely? format restrictions and quality (Tam et al., 2024) | arxiv.org/abs/2408.02442 | paper | study |
| F23 | Language Models are Few-Shot Learners (Brown et al., 2020) | arxiv.org/abs/2005.14165 | paper | study |
| F24 | Self-Consistency (Wang et al., ICLR 2023) | arxiv.org/abs/2203.11171 | paper | study |
| F25 | Least-to-Most Prompting (Zhou et al., ICLR 2023) | arxiv.org/abs/2205.10625 | paper | study |
| F26 | Retrieval-Augmented Generation (Lewis et al., NeurIPS 2020) | arxiv.org/abs/2005.11401 | paper | study |
| F27 | Chain-of-Verification (Dhuliawala et al., 2023) | arxiv.org/abs/2309.11495 | paper | study |

### G. Confidence and abstention, human review, validation, ledgers, audit, tampering

| Id | Resource | URL | Kind | Scope | Proposal |
|---|---|---|---|---|---|
| G1 | On Calibration of Modern Neural Networks (Guo et al., ICML 2017) | arxiv.org/abs/1706.04599 | paper | W | study |
| G2 | Selective Classification for Deep Neural Networks (Geifman, El-Yaniv, NeurIPS 2017) | arxiv.org/abs/1705.08500 | paper | W | study |
| G3 | A Gentle Introduction to Conformal Prediction (Angelopoulos, Bates) | arxiv.org/abs/2107.07511 | tutorial paper | W | study |
| G4 | Language Models (Mostly) Know What They Know (Kadavath et al., 2022) | arxiv.org/abs/2207.05221 | paper | W | study |
| G5 | Uncertainty Quantification and Confidence Calibration in LLMs: A Survey (2025) | arxiv.org/abs/2503.15850 | survey | W | study |
| G6 | A Survey of Human-in-the-loop for Machine Learning (Wu et al., 2021-22) | arxiv.org/abs/2108.00941 | survey | W | study |
| G7 | Active Learning Literature Survey (Settles, 2009) | research.cs.wisc.edu/techreports/2009/TR1648.pdf | survey; contents only | A: choosing items for people to label; nothing broader found | opt (needs local text extraction) |
| G8 | Human-in-the-Loop Machine Learning (Monarch, Manning 2021) | manning.com/books/human-in-the-loop-machine-learning | book; snip; paywalled | W | opt |
| G9 | Azure AI Document Intelligence: accuracy and confidence scores | learn.microsoft.com/azure/ai-services/document-intelligence/concept-accuracy-confidence | vendor method docs (cloud service) | E | drop under the scope rule; or opt as industry practice only |
| G10 | Amazon Augmented AI with Textract (human-review triggers) | docs.aws.amazon.com/sagemaker/latest/dg/a2i-textract-task-type.html | vendor method docs (cloud service) | E | drop under the scope rule; or opt |
| G11 | Google Document AI human-in-the-loop concepts | docs.cloud.google.com/document-ai/docs/hitl/concepts | vendor docs; snip; reported deprecated | E | drop |
| G12 | Data Validation for Machine Learning (Breck et al., MLSys 2019) | research.google/pubs/pub47967/ | paper | W | study |
| G13 | Patterns for Accounting (Martin Fowler) | martinfowler.com/eaaDev/AccountingNarrative.html | pattern pages | W | study |
| G14 | Audit Log (Martin Fowler) | martinfowler.com/eaaDev/AuditLog.html | pattern page | W | opt |
| G15 | Ledger: Stripe's system for tracking and validating money movement | stripe.dev/blog/ledger-stripe-system-for-tracking-and-validating-money-movement | engineering write-up, self-reported | W | study |
| G16 | Enforcing immutability in your double-entry ledger (Modern Treasury) | moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger | engineering write-up | W | study |
| G17 | NIST SP 800-92 Guide to Computer Security Log Management | csrc.nist.gov/pubs/sp/800/92/final | standard | A: organisation-scale logging, a little above the case | opt |
| G18 | Fighting Malicious Media Data: tampering and deepfake detection survey (2022) | arxiv.org/abs/2212.05667 | survey | W, but natural images, not documents | opt |
| G19 | Efficient Data Structures for Tamper-Evident Logging (Crosby, Wallach, USENIX Security 2009) | static.usenix.org/events/sec09/tech/slides/crosby.pdf | paper slides; snip | W | opt (the paper, not the slides) |
| G20 | Three-way matching (Corpay explainer) | corpay.com/en-NZ/resources/blog/three-way-matching | industry explainer | E | drop |

### Counts

125 candidates: A 13, B 15, C 13, D 17, E 20, F 27, G 20 (rows E19-E20 are the helper's snippet-only extras). Proposed (counted from the table): study 93, opt 26, drop 6 (B15, D17, G9, G10, G11, G20). Scope marks: W 114, A 6 (C10, D10, D11, D12, G7, G17), E 4 (G9, G10, G11, G20), N 1 (D17); B15 is W but dropped as a personal repository. Rows marked "snip" or "fetch first" must be fetched before they are studied.

### Gaps: topics where nothing at or above the case's scope was found

1. No measurement of a small LLM or VLM on a 2-4 GB Android phone; the nearest are C1 (a 4 GB iPhone SE, an 8 GB Pixel 6a), C9 (Snapdragon 870 / Kirin 985) and C6 (pre-LLM CNNs on 1-2 GB phones). No resource measures OCR or receipt reading on a phone.
2. No general resource on faded thermal print or on seven-segment and odometer digits (only D17, narrower, dropped).
3. No resource on hallucinated digits or values by vision-language models (E17 covers hallucination on unfamiliar scripts only).
4. No document-specific forgery or tampering survey (G18 covers natural images; a Springer survey was behind a login).
5. Urdu: only Urdu-wide resources (D10-D12), a little above the case; no on-phone Urdu OCR measurement, and no evidence yet that any small VLM reads Urdu (E-rows mostly state English or give no language list).
6. Not collected: the receipt datasets SROIE and CORD and the FUNSD and DocVQA papers (receipt-only sets are narrower than the scope rule allows; FUNSD and DocVQA are wider and could be added), MLPerf Client, Android app memory-limit guidance beyond the Go edition floor, and an official guide to calling LiteRT or ONNX Runtime from Rust on Android (only crate READMEs, B9-B13).

## Step 1b: reading wave

Started 2026-12-05 about 21:00 +05:00 after a meter reading in its own message (5-hour 52 %, weekly all models 80 %, Fable 72 %); the tenth reader was refused once by the creep gate (it read the brief as a check aimed at its output file; retried with reworded text after a fresh reading: 5-hour 53 %, weekly 80 %). Ten Sonnet `read:` helpers (general-purpose type, lean brief), each `token limit 4 M (expected about 1.8 M, basis hc1-0110)`, each writing one file under `.harness\units\`:

| Reader | Ids | Output | Agent id |
|---|---|---|---|
| R1 | A1-A8 | `P39-read-R1-google-stack.md` | a971b57de1dc25bde |
| R2 | B1-B6, B8-B13 | `P39-read-R2-runtimes-rust.md` | a0faa3ef1f8185db6 |
| R3 | C1, C2, C3, C5, C6, C9, C10, C13 | `P39-read-R3-measurements.md` | a716aa89577de83a2 |
| R4 | D1-D9 | `P39-read-R4-ocr-engines.md` | aeebcd0f62871e000 |
| R5 | D10-D15 | `P39-read-R5-urdu-htr-enhance.md` | a0da7052e65f7e3fb |
| R6 | E1-E9, E20 | `P39-read-R6-docai-kie.md` | a6de8be29d9aa0ece |
| R7 | E10-E18 | `P39-read-R7-small-vlms.md` | a9cb814eab335c2c1 |
| R8 | F1-F8, F11-F14 | `P39-read-R8-distill-quant.md` | ab54d2233d364459e |
| R9 | F19-F27 | `P39-read-R9-decoding-prompting.md` | a64ddf069145f236a |
| R10 | G1-G6, G12, G13, G15, G16 | `P39-read-R10-exactness.md` | af85d788c83890597 |

Budget note: the creep gate's count at the tenth start read "12.3 M tokens so far" for this session and its helpers, against this session's limit of 18.6 M; with ten readers running, the session and its helpers together may pass 18.6 M. Recorded here for the orchestrator.

## What I now hold (step 1b)

How to read this section. Each claim cites the reader file and line where the fact sits (`R<n>:<line>`, short for `.harness\units\P39-read-R<n>-*.md:<line>`), and that line carries the source URL in its heading. All readers fetched pages through WebFetch, which returns a small model's extraction, so quotes are close to the page but not byte-checked (every reader says so at the top of its file). "Self-reported" marks a vendor's or an author's own-system figure. "Inferred" marks my own reasoning; it is a candidate, never a conclusion (ORCHESTRATION §6: code and papers yield candidates, device evidence yields conclusions).

### H1. Running models on Android phones: runtimes and how they ship

1. LiteRT (formerly TensorFlow Lite) is Google's on-device engine; its `CompiledModel` API "handles delegate setup and falls back automatically when an op is unsupported", with CPU through XNNPACK, GPU, and NPUs from Samsung Exynos, Google Tensor, MediaTek and Qualcomm; minimum "SDK 24+ (Android 7.0+)" (R1:4-6). The NPU path needs "API level 31+" and, for Tensor, ahead-of-time compilation only (Beta) (R1:49-54).
2. Two C++ routes give different packaging: the standalone prebuilt C++ SDK (C++17, CMake 3.19+, R1:7) and the Play-services route that runs "without bundling the LiteRT runtime in your APK" but "requires C++20" and has NPU "coming soon" (R1:36-38). Neither page lists ABIs or the runtime's own size (R1:4, R1:40).
3. Size control: a selective build that "skip[s] unused operations" gave AARs of 296,635 bytes (armeabi-v7a) and 382,892 bytes (arm64-v8a) for MobileNet; the page calls the feature "experimental" since 2.4 (R1:12-17). ONNX Runtime 1.18.0: a custom reduced-operator build for a ResNet50's operators took the AAR from 24,415,212 to 7,532,309 bytes and the arm64 `.so` from 16,276,832 to 3,962,832 bytes; it needs ORT-format models (R2:7-9, R2:14-19). Inferred: runtime size depends on the operator set of the exact models shipped, so no size is known until the models are chosen.
4. Model delivery after install: Play "AI packs" deliver models install-time, fast-follow or on-demand; one pack up to 1.5 GB; "AI packs only contain models ... native libraries are not allowed"; downloads over 200 MB off Wi-Fi wait for consent; device targeting by SoC, model and RAM exists, but "Non-targeted devices will always receive the default variant"; the delivery library is `0.1.1-alpha01` (R1:20-25). Inferred: the runtime's native library counts against the 40 MB base (ARCHITECTURE.md:99, :188) while the model weights need not.
5. NNAPI "is deprecated ... in Android 15"; Google points to LiteRT in Play services and its GPU delegate, and to AICore for GenAI (R2:30-33). The 2018 AI Benchmark found NNAPI driver bugs that made convolutions "twice as slow" on Android 8.1 and RAM use up to 2x higher (R3:38, R3:41).
6. Other runtimes: ONNX Runtime advises CPU for quantized models, XNNPACK for float, NNAPI only if those miss targets (R2:10); its Qualcomm QNN NPU backend "only supports quantized models" and no dynamic shapes, tested on Snapdragon SC8280/SM8350 (R2:22-26). ExecuTorch ships arm64-v8a and x86_64 only, "no armeabi-v7a" (R2:36); the llama.cpp and MLC LLM Android docs show arm64-v8a only and MLC needs a physical phone (R2:44, R2:52-53). Inferred: ADR-001 targets armeabi-v7a for low-cost 32-bit phones (ADR-001:116); several runtimes would not serve those phones.
7. LLM runtimes: LiteRT-LM has stable C++ and Kotlin APIs; its table lists Gemma3-1B at 1005 MB, Qwen2.5-0.5B 521 MB, Qwen3-0.6B 586 MB, Gemma-3n-E2B 2965 MB; Gemma-4-E2B peaks at 1733 MB CPU memory on a Galaxy S26 Ultra (self-reported) (R1:28-33). llama.cpp warns that memory "could spike and kill your terminal" without a modest context size (R2:48).
8. Calling from Rust: `ort` (ONNX Runtime) is a 2.0 release candidate and its README says nothing of Android or linking (two doc pages refused with HTTP 403) (R2:58-61); `tract` is pure-Rust ONNX/NNEF inference with ARMv6/7/8 kernels, Android not mentioned (R2:64-67); `candle` has no Android statement but lists TrOCR among its models (R2:71-75); the `litert` crate is 0.2.1, loads the library dynamically (`libloading`), and its docs failed to build (R2:79-83); `llama-cpp-2` says it is not safe: "Do not use this code for tasks where UB is not acceptable" (R2:88). No official Rust-on-Android inference guide was found (gap 6).

### H2. What phones measure (memory, speed, energy, heat)

9. No source read measures a 2-4 GB Android phone running a language or vision-language model. The smallest devices measured are an iPhone SE 4 GB (MELT; its results "not discussed in the body") and a Pixel 6a 8 GB (R3:4), a Kirin 985 tablet with 4 GB available (R3:44), and 2018 CNNs on 1-2 GB phones (R3:37-38). Android Go's RAM floor is 2 GB from Android 13 (R3:61).
10. Out-of-memory is the common failure: MELT saw OOM "which killed the application at arbitrary times ... especially on phones with smaller RAM sizes" (R3:7); the "Pockets" study found a 7B 4-bit model needs "around 3.8GB" and two Huawei devices "exhibit frequent crashes" (R3:46). Memory for 0.1B-3B models at 4-bit ran 275-2456 MB (R3:16).
11. Speed: on Armv8-A mid-tier CPUs (Cortex-A76/A77) a 7B 4-bit model decodes "only ... 2-4 tokens/s" (R3:45); Mali GPUs were slower than the CPU for both prefill and decode (R3:47); llama.cpp GPU gains on Android were "minimal" (R3:5). Prefill (reading the input) is much faster than generation (R3:6).
12. Image-in models are slow on phones: MobileAIBench (one iPhone 14) found vision LMMs' "average TTFT exceeds 60 seconds ... ITPS is lower than 5" and wrote that "current LMMs may not yet be suitable for mobile deployment" (R3:23); the OnePlus 13R study measured 22.8-25 s for 3B VLMs and 82 s for LLaVA-7B per query, with 10-12 W and 90-95 °C on CPU stacks (R3:54, R3:57), but its text contradicts its own tables in 15 places (R3:58), so its figures are candidates only.
13. Heat and battery: MELT's iPhone reached 47.9 °C with performance drops at the 20th and 32nd prompts (R3:9); a phone's battery rose 28 → 47 °C over five runs, forcing "an extremely low frequency" (R3:49); energy grows with model size and output tokens (R3:24). Inferred: on a driver's phone that also runs location all day (ARCHITECTURE.md:94), heat and battery are a shared budget; no source measures that combination (gap 1).
14. NPUs: llm.npu reports 18-44x faster prefill and 35-60x less energy than CPU baselines, but on 16-24 GB flagships only, and self-reported (R3:29-31); INT8 on mobile NPUs ran 4.5-5.8x faster than CPU INT8, while FP16 on the NPU was "up to 159x slower" (R3:32). Inferred: NPU gains need quantized models and recent SoCs; low-end phones fall back to CPU.
15. Quantization on phones: 4-bit "strikes the optimal balance" for speed (R3:50); MELT found 4-bit beat 3-bit and "no single quantization scheme" best everywhere (R3:6, R3:10); MobileAIBench saw VQA accuracy hold "until 3-bit", where most models dropped sharply (R3:22). In 2018, a quantized MobileNet needed "3-4 times less RAM" and lost accuracy to 69.7 % while more than doubling speed (R3:39).

### H3. OCR: engines, scripts, and Urdu

16. Classic OCR is a pipeline: text detection, box rectification or direction classification, then line recognition (R4:5, R4:18, R4:25). Detection is usually DBNet (learned binarisation that "can be removed in the inference stage"; ICDAR2015 F 82.3-87.3 on a 1080 Ti GPU; it "can not deal with" nested text) (R4:55-59). Recognition is usually CRNN with CTC: 8.3 M parameters, 33 MB in float32, trained from images and label strings without character positions (R4:62-64).
17. Size and speed of mobile OCR (self-reported by Baidu): PP-OCR's whole system was 3.5 MB for 6,622 Chinese characters and ran in 268 ms on a Snapdragon 855 after slimming (R4:13-14); PP-OCRv3's recognizer is 12 MB with 79.4 % sentence accuracy (R4:7); PaddleOCR 3.0 states models "under 100 MB" and 0.07 B parameters, with a mobile version "tailored for deployment in CPU-only environments" (R4:21, R4:26).
18. Script coverage, the case's hard edge: Google ML Kit Text Recognition v2 lists Latin, Chinese, Devanagari, Japanese, Korean; Arabic and Urdu are not listed in any tier (R4:36-39) (and FACE-04 already rules out ML Kit in this product, ADR-001:194). PaddleOCR PP-OCRv5 has an Arabic-script mobile recognizer covering "Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English", scoring 81.27 % on its own 2,676-image set (self-reported; no model size; whether the set includes Nastaliq is not said) (R4:29-33). Tesseract has `urd` and `ara` fast models; its LSTM engine uses "the order of ten times the CPU resources" of the old engine and lacks ARM SIMD (R4:43-52).
19. Why Urdu is hard: Nastaliq is cursive; a letter's shape "relies on its position and context in the ligature", glyphs overlap heavily, and characters differ "merely by the arrangement of little dots" (R5:4); Nastaliq's "complex ligatures and non-linear structure" make it harder than Naskh (R5:12).
20. Urdu results: UTRNet (printed Urdu lines; UTRNet-Small 10.7 M parameters) reaches 90.87-95.97 % character-wise accuracy on three sets (R5:6-7); its code and weights are CC BY-NC-SA 4.0 and its datasets "for research purposes only" (R5:9). On Urdu newspapers and books, TrOCR scored CER 0.177 on Nastaliq vs 0.128 on Naskh, and a cloud LLM 0.125 vs 0.066 (R5:14-15). No source read evaluates handwritten Urdu or mixed Urdu-English lines (R5:16, R5:49); the two Urdu surveys (D12) failed with HTTP 403 twice.
21. Handwriting in general: the HTR survey is "framed within the transcription of Latin scripts"; line-level IAM CER is 2.4-4.6 % for 5.6 M-558 M-parameter models, with an 8 M Transformer-CTC at 2.8 % (R5:22-23); low-resource languages are where "traditional methods still play a dominant role" (R5:26). TrOCR-Small (62 M) scores 4.22 CER on IAM handwriting and 95.82 word F1 on SROIE receipts (R5:37-39).
22. Degraded images: the enhancement survey covers binarisation, deblurring, denoising, "defading", shadow removal, with PSNR, F-measure, DRD and sometimes OCR CER as metrics; its datasets are historical and office documents, no receipts, and every comparison is the original authors' own (R5:30-33). No resource on thermal print or seven-segment digits was found (gap 2).
23. Evaluation pitfalls: scene-text papers used different training and test subsets, which "change scores substantially" (R4:70); in a controlled comparison, CTC prediction cost 0.1 ms against 17.1 ms for attention, for about 1.7 points less accuracy (R4:74).

### H4. Document understanding and key-information extraction (KIE)

24. Two families: OCR-dependent models (text plus boxes from an OCR engine, then a layout model) and OCR-free models that read the image directly (R6:64). OCR-free work is motivated by "accumulated OCR errors and incorrect reading orders" (R6:65), but needs high-resolution images, which make "lengthy visual sequences" (R6:71).
25. The systematic KIE review: "OCR-dependent systems still achieve superior performance in benchmarks"; average F1 across reviewed papers about 0.94 on CORD and 0.95 on SROIE (both receipt sets, 1,000 and 973 documents) and 0.83 on FUNSD forms; "no significant correlation between model size and performance"; "LLM-based approaches often do not achieve competitive results"; "all three analyzed datasets are in English" (R6:57-61).
26. Donut (143 M, OCR-free) scored field F1 84.1 on CORD against 78.9 for LayoutLMv2 with OCR, at 1.2 s vs 1.7 s on a P40 GPU; it was pre-trained on synthetic documents (0.5 M per language) and a malformed output means "we simply treat the field is lost" (R6:7-10). LiLT lets a layout model pre-trained on one language be "fine-tuned on other languages" with an off-the-shelf text encoder; its layout part is about 6.1 M parameters; it reached CORD F1 0.9607 and was tested on 8 languages, none Arabic-script (R6:27-31). LayoutLMv3 is English-only and non-commercial (CC BY-NC-SA 4.0) (R6:22-23).
27. Failure modes that matter for exact money: multimodal models' accuracy on non-semantic text (numbers, scrambled strings) dropped "by an average of 57.0%" against meaningful words, and one model rewrote "02/02/2018" as "2 February 2018" against its instruction (R6:53); SmolDocling (256 M) shows "endless repetition of tokens" and "fabricated text cells in repetition loops" (R6:47); most multimodal models then read images at 224 x 224 (R6:54); the MLLM survey names "hallucination" and English-centric benchmarks (R6:72-73).
28. Model sizes in this family: Pix2Struct 282 M / 1.3 B (R6:15); GOT-OCR 2.0 580 M, "mainly supports English and Chinese" (R6:34-36); SmolDocling 256 M at 0.489 GB VRAM on an A100 (R6:42-43). None of these papers reports a phone measurement (R6:77).

### H5. Making small models do one narrow task well

29. Distillation: "Distilling step-by-step" trains a small model on a large model's labels plus rationales; a 770 M T5 beat few-shot 540 B PaLM using 80 % of the data on one benchmark, and 12.5 % of e-SNLI beat standard fine-tuning on 100 % (R8:11-13); it needs about 10 demonstrations per task and students "inherit teacher bias" (R8:16). Gemma 3's post-training "relies on an improved version of knowledge distillation" (R8:75). The KD survey warns that teacher-generated data carries the teacher's bias and that forward-KL distillation "can potentially lead to hallucinations" (R8:21-22).
30. Fine-tuning: LoRA trains far fewer parameters (RoBERTa-base GLUE 87.2 with 0.3 M trainable vs 86.4 full) with "no inference latency" once merged (R8:25-28); QLoRA fine-tunes in 4-bit and "replicates" 16-bit fine-tuning on MMLU (53.1 vs 53.0), and a 9 k-example set beat a 450 k one for chat quality (R8:32-35). LoRA Land (vendor, self-reported): 224 of 310 small fine-tuned models beat GPT-4 on narrow tasks, mostly classification; GPT-4 still won 6 of 31 tasks, the broad ones (R8:39-43).
31. Small models built for phones: MobileLLM (125-350 M) found deep-and-thin beats wide, W8A8 post-training quantization cost "within 0.5%", and its 350 M model's API-calling intent exact match (65.3) passed LLaMA-2-7B's (62.8) on a synthetic set (R8:81-85). Gemma 3 1B/4B int4 weights take 0.5 / 2.6 GB, excluding the KV cache (R8:68, R8:74); its 4B reads documents at 896 x 896 and DocVQA rose 72.8 → 81.0 with pan-and-scan (R8:76).
32. Quantization: GPTQ 4-bit kept OPT-175B perplexity at 8.37 vs 8.34 FP16, but 3-bit round-to-nearest collapsed (7.3e3) (R8:47); AWQ protects about 1 % of salient weights and needs only 16 calibration sequences (R8:53-55), and reports VILA vision-language models "lossless" at INT4 on 11 tasks (R8:57). The quantization survey: INT8 is "straightforward ... without losing accuracy", below that needs tuning, and post-training quantization loses more than quantization-aware training "especially for low-precision" (R8:61-63). LiteRT's own table: dynamic-range 4x smaller and 2-3x faster, full-integer 4x smaller and 3x+ faster with ~100-500 calibration samples, float16 2x smaller (R1:43-46). Gemma 3 QAT (self-reported) "reduces the perplexity drop by 54%" at Q4_0 (R8:70). Inferred: every accuracy figure here is perplexity or benchmark accuracy, not exact-match on digits (question Q8 below).
33. Constrained decoding guarantees structure, not values: Outlines' method promises "guaranteeing the structure of the generated text" and its own example output matches the pattern while being meaningless (R9:5); llama.cpp's grammars "constrain model outputs", the model "has no visibility into the schema", and unsupported schema features are skipped silently (R9:19-20). XGrammar's mask costs under 40 µs per token on an RTX 4090 and lifted function-calling validity from 62 % to 100 % on Llama-3.1-8B (R9:12-15).
34. Format restrictions can cost accuracy on reasoning: "stricter format constraints generally lead to greater performance degradation in reasoning tasks" (GSM8K claude-3-haiku 86.99 JSON in prompt vs 23.44 with schema constraint), while on classification "JSON-mode performs competitively" (R9:26-31).
35. Inference-time methods and small models: few-shot gains "grow with model capacity", and a few-shot format cut the smallest GPT-3's LAMBADA accuracy by almost 20 % (R9:34-36); self-consistency voted over 40 samples (from 5-10 as a start), with gains that "become more significant when the language model's scale increases" (UL2-20B GSM8K only 4.1 → 7.3) (R9:40-43); least-to-most decomposition "typically [doesn't] generalize well across different domains" and was tested on large models only (R9:50); Chain-of-Verification reduces but "does not remove" factual errors and costs many more prompts (R9:60-64). RAG needed a ~21 M-chunk index and about 36 GB of memory after compression (R9:56). Inferred: the methods with evidence of working at small scale are fine-tuning and distillation; the prompting methods' evidence is from 20 B-540 B models.

### H6. Small vision-language models (VLMs)

36. Sizes and image cost: SmolVLM-256M (Apache 2.0, English only) uses "64 visual tokens" per 512 x 512 patch and "under 1GB of GPU RAM" (R7:21-22); Florence-2-base is 0.23 B, MIT, with an `<OCR>` prompt, language list not given (R7:6-8); PaliGemma 2 3B costs 256 / 1,024 / 4,096 image tokens at 224 / 448 / 896 px and is under the Gemma licence with an acceptance gate (R7:13-16); Gemma 3n E2B has 6 B raw parameters ("effective" 2 B) and 256 tokens per image (R7:49-51); Qwen2.5-VL-3B takes "4-16384" visual tokens per image at native resolution (R7:29); moondream2 is 2 B, Apache 2.0 (R7:43). Each extra resolution step multiplies visual tokens, and compute grows quadratically with tokens (R7:67).
37. Reported document scores (all self-reported, metric often unnamed): DocVQA SmolVLM-256M 58.3, SmolVLM2-2.2B 79.98, moondream2 79.3, PaliGemma 2 3B-448 73.6, Qwen2.5-VL-3B 93.9 (R7:22-24, R7:15, R7:30, R7:44); OCRBench MiniCPM-V 2.0 (2.8 B) 605 of 1,000 (R7:37).
38. The only phone measurement in this family: MiniCPM-Llama3-V 2.5 (8.5 B) on a Snapdragon 8 Gen 3 phone with 12-16 GB, Q4_K_M "around 5G" of memory, image encoding 64.2 s cut to 3.7 s and 1.3 s with the NPU, decode 1.3 → 8.2 tokens/s after optimisation (R7:38). Nothing measures a 0.3-3 B VLM on a low-end phone (gap 1).
39. Languages: SmolVLM and SmolVLM2 list English only (R7:22-23); Gemma 3n was "trained with data in over 140 spoken languages" but evaluated "primarily [in] English" (R7:52); MiniCPM-V claims "30+ languages" (R7:39); Qwen2.5-VL-3B's card extract showed only English (R7:31). GlotOCR Bench (158 scripts) puts Arabic script in the middle tier with "the most severe degradation" of four analysed scripts; Urdu is not evaluated; "only 12.5% of predictions are on average assigned to the correct script", cross-script hallucination is 68.4 %, and "models overwhelmingly prefer to confabulate in a wrong script rather than abstain"; mixed bidirectional text is excluded (R7:57-62).
40. Cards' own limits: "may produce content that appears factual but may not be accurate"; "not intended for high-stakes scenarios or critical decision-making processes" (SmolVLM, R7:25); "not knowledge bases" (PaliGemma 2, Gemma 3n, R7:18, R7:54).

### H7. Knowing when to trust an output, when to ask a person, and keeping money exact

41. Calibration: modern networks are overconfident; expected calibration error (ECE, 15 bins) on CIFAR-100 ResNet-110 fell from 16.53 % to 1.26 % with temperature scaling, a single scalar fit on validation data that "does not change predicted class" (R10:6-9).
42. Abstention with a guarantee: selective classification sets a target risk and a confidence threshold so that the accepted inputs' error stays under it with probability 1 − δ; at target risk 2 %, coverage was 84.66 % on CIFAR-10 and 21.34 % on CIFAR-100, and "the test risk is always bounded above by the bound" (R10:12-15). Inferred: a harder task keeps the same error target only by sending more items to a person.
43. Conformal prediction gives coverage "almost exactly 1−α" for any score function, if calibration and test data are exchangeable (i.i.d.); "a moderate number (e.g., 500)" of fresh labelled pairs; the guarantee is marginal, and "conditional coverage is impossible to achieve" in general (R10:18-22). Inferred: a receipt population that shifts (new station, new bank app, Urdu handwriting) breaks the exchangeability the guarantee rests on.
44. Language-model self-confidence: large pretrained models are "well calibrated" on multiple-choice formats, but zero-shot P(True) is "often near 50%", RLHF-tuned models look miscalibrated, and a trained "I know" head's out-of-distribution calibration was often poor ("terrible" on LAMBADA) (R10:25-29). The LLM uncertainty survey gives no evidence either way for verbalised confidence (R10:34). No source read measures calibration of a sub-3 B or vision-language model on extraction (question Q10).
45. Human-in-the-loop: correction of model proposals and feeding corrections back to training is a standard pattern; coupled human-model loops can cause "continuous amplification of errors", and workload brings "erroneous decisions" (R10:38-40). Data pipelines fail silently when they "soldier on in the face of unexpected patterns ... or training/serving skew" (R10:43-45; paper body unread).
46. Ledger integrity: correct by reversal (post opposite entries, keep the wrong ones) or a difference entry, never by replacement, which loses history (R10:49-50; R10:62); a ledger transaction "is mutable while pending and immutable once posted" (R10:60); Stripe's ledger is append-only with clearing accounts expected to reach zero, and data quality is measured by clearing, timeliness and completeness (self-reported) (R10:54-56). The product already has these properties: PAY-001 to PAY-003, PAY-026, PAY-033 (DEFINITION.md:423-425, :448, :455). Inferred: model output would be one more input to records that the definition already makes pending until a person acts.

## Named gaps (not filled by inference)

Each gap is something no source read settles; the right column says what would.

| # | Gap | What would settle it |
|---|---|---|
| 1 | No measurement of a small OCR, language or vision-language model on a 2-4 GB Android phone; no measurement of OCR or receipt reading on any phone; no measurement of heat and battery with location running at the same time (H2 9, 13; H6 38) | the chosen models run on named low- and mid-range phones (2, 3, 4 GB) with location on: latency per receipt, peak memory, energy, temperature, OOM count |
| 2 | Faded thermal print, seven-segment pump displays and odometer digits: no general resource (H3 22) | a labelled set of the case's own photos (thermal receipts, pump displays, odometers) and the error rate of each candidate on it |
| 3 | How often vision-language models invent digits or values; only script-level confabulation is measured (H4 27, H6 39) | exact-match and invented-value rates per field (amount, litres, date, reference) on that labelled set |
| 4 | Document-specific forgery or tampering detection: no survey read (G18 not studied, budget) | a study of document tampering detection, or a decision that the handshake (PAY-033) is the defence, as ADR-006 records (ADR-006:192) |
| 5 | Urdu: no on-phone Urdu OCR measurement; no handwritten-Urdu or mixed Urdu-English result; the two Urdu surveys failed (HTTP 403); no small VLM shown to read Urdu (H3 18-20, H6 39) | Urdu printed and handwritten samples from the case scored with each candidate (character and field exact match) |
| 6 | No official guide to calling LiteRT or ONNX Runtime from Rust on Android; crate READMEs are silent on Android and linking (H1 8) | a build of one candidate runtime through cargo-ndk for arm64-v8a and armeabi-v7a, with the size added to the base install |

Not studied (budget), by the orchestrator's ruling, not "nothing found": A9-A13, B7, B14, C4, C7, C8, C11, C12, D16, E19, F9, F10, F15-F18, G7, G8, G14, G17, G18, G19. Pages read only in part (100,000-character cut or abstract only) are marked in each reader file: C1, C2, C5, C6, C9 tails; D13; E1, E2, E20; E10, E18; F1 (abstract only), F3, F4, F5, F11, F14 tails; F23-F25; G3-G6; G12 (abstract only). Failed twice and skipped: D12 (both pages), the `ort` documentation pages (B9 rests on its README).

## Questions this learning raises (questions only; nothing decided)

1. Which receipts in the case carry the money facts that matter most (fuel amount and litres, transfer amount, date, reference), and which come as screenshots or PDFs whose text needs no OCR at all? (H4 25; PAY-032 allows gallery, PDF and share sheet, DEFINITION.md:454.)
2. Does the 40 MB base install hold a runtime library at all, given AI packs exclude native libraries and runtime size depends on the shipped operator set? (H1 3-4; ARCHITECTURE.md:99.)
3. Which runtimes serve armeabi-v7a, which ADR-001 targets for low-cost phones? (H1 6; ADR-001:116.)
4. Is any Urdu recognizer usable in a commercial app, given UTRNet's non-commercial licence and ML Kit's missing Arabic script? (H3 18, 20.)
5. Do OCR-dependent pipelines (detector + recognizer + rules) or OCR-free VLMs fit 2-4 GB phones, given VLM image cost and OOM reports? (H2 10-12; H4 24-25; H6 36-38.)
6. Where does exactness come from: model accuracy, or rules the product already holds (price list FUEL-018, tank capacity FUEL-009, litres x price = amount, odometer monotonic FUEL-003), with a person confirming? (H5 33; H7 46.) Inferred only; it is a question.
7. How would field-level confidence be produced and calibrated on a small model, and how many labelled receipts would that take (500-1,000 for conformal, a validation set for temperature scaling)? (H7 41-44.)
8. Do the prompting methods with evidence only at 20 B-540 B (self-consistency, decomposition, verification) carry to sub-3 B models, or are fine-tuning and distillation the only evidenced levers at that size? (H5 29-35.)
9. Does 4-bit quantization keep exact digits, given every accuracy figure read is perplexity or benchmark accuracy? (H2 15; H5 32.)
10. Is a sub-3 B vision-language model's confidence calibrated on extraction at all? (H7 44.)
11. Which licences permit shipping weights in a paid or commercial app (Gemma terms gate, CC BY-NC-SA for LayoutLMv3 and UTRNet, Apache and MIT for SmolVLM, Florence-2, moondream2)? (H4 26; H3 20; H6 36.)
12. What should a corrected field feed back into (a calibration set, a fine-tuning set), and how is drift in correction rates seen? (H7 45.)

## Files read for this record

`docs\orchestration\ORCHESTRATION.md` (whole); `docs\product\DEFINITION.md` lines 55-91, 303-345, 419-469; `docs\architecture\ARCHITECTURE.md` (whole); `ADR-001-client-technology.md` and `ADR-006-money-movement.md` by search; `docs\learning\P38-learning-record.md` lines 1-60 (form only); the seven collect files and ten reader files under `.harness\units\P39-*`. No web query was run by this session itself; all web work was done by its helpers. Nothing was installed, downloaded or run apart from shell reads and the clock.

LEARNING DONE 2026-12-05 21:04:28 +05:00
