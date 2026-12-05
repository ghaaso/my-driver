# P39 collect E: document AI, KIE and small VLMs

## Tried

Searches (WebSearch, standard), all worked:
1. `document understanding key information extraction survey vision-language models` - worked
2. `SmolDocling ultra-compact vision-language model end-to-end document conversion` - worked
3. `OCRBench hidden mystery of OCR in large multimodal models` - worked
4. `vision-language models OCR hallucination digits numbers multilingual non-Latin scripts benchmark` - worked
5. `survey efficient small multimodal large language models on-device` - worked

Fetches (WebFetch), all worked unless noted:
- https://arxiv.org/abs/2111.15664 (Donut) - worked (no parameters/scores on the page)
- https://arxiv.org/abs/2408.01800 (MiniCPM-V) - worked
- https://arxiv.org/abs/2503.11576 (SmolDocling) - worked
- https://arxiv.org/abs/2311.06242 (Florence-2) - worked
- https://arxiv.org/abs/2305.07895 (OCRBench) - worked
- https://huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct - worked
- https://huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct - worked
- https://huggingface.co/google/gemma-3n-E2B-it - worked
- https://huggingface.co/microsoft/layoutlmv3-base - worked
- https://arxiv.org/abs/2202.13669 (LiLT) - worked
- https://arxiv.org/abs/2409.01704 (GOT-OCR 2.0) - worked
- https://arxiv.org/abs/2412.03555 (PaliGemma 2) - worked
- https://huggingface.co/vikhyatk/moondream2 - worked
- https://arxiv.org/abs/2507.09861 (MLLM VRDU survey) - worked
- https://huggingface.co/microsoft/Florence-2-base - worked
- https://arxiv.org/abs/2210.03347 (Pix2Struct) - worked
- https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct - worked
- https://huggingface.co/google/paligemma2-3b-pt-448 - worked
- https://arxiv.org/abs/2604.12978 (GlotOCR Bench) - worked
- https://arxiv.org/abs/2405.10739 (Efficient MLLM survey) - worked
- https://arxiv.org/abs/2408.01287 (VRD survey) - worked
No fetch failed or was refused. Note: WebFetch answers via a small model, so quotes below are its paraphrase of the page, not verbatim.

## Resources

| # | Title (authors/publisher, year) | URL(s) | Kind | What it covers | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | Deep Learning based Visually Rich Document Content Understanding: A Survey (Ding, Han, Lee, Hovy; 2024, v2 2025) | https://arxiv.org/abs/2408.01287 | survey | Frameworks for text+layout+visual documents, grouped by modelling strategy and task (KIE, VRD-QA, entity linking); compares features, fusion, architectures, pretraining | wider (all document types) | yes |
| 2 | A Survey on MLLM-based Visually Rich Document Understanding (Ding et al.; 2025, ACL 2026 Findings) | https://arxiv.org/abs/2507.09861 | survey | OCR-based and OCR-free MLLM approaches; names data scarcity, multi-page and multilingual documents as challenges | wider | yes |
| 3 | OCRBench: On the Hidden Mystery of OCR in Large Multimodal Models (Liu et al.; 2023-24) | https://arxiv.org/abs/2305.07895 | benchmark paper | 29 datasets; text recognition, scene-text VQA, document VQA, KIE, handwritten maths; notes strengths/weaknesses on multilingual and handwritten text | wider | yes |
| 4 | OCR-free Document Understanding Transformer (Donut; Kim et al., NAVER; ECCV 2022) | https://arxiv.org/abs/2111.15664 | paper | OCR-free image-to-structure Transformer; synthetic data generator for pre-training across languages | wider (general VDU) | yes |
| 5 | Pix2Struct (Lee et al., Google; ICML 2023) | https://arxiv.org/abs/2210.03347 | paper | Screenshot-parsing pretraining; best on 6 of 9 tasks across documents, UI, illustrations, natural images | wider | yes |
| 6 | LayoutLMv3 base (Microsoft) | https://huggingface.co/microsoft/layoutlmv3-base | model card | ~0.1B parameters; English only; licence CC BY-NC-SA 4.0 (non-commercial); form, receipt and DocVQA tasks; no scores on card | wider (general documents), needs separate OCR (not stated on card) | yes |
| 7 | LiLT language-independent layout transformer (Wang, Jin, Ding; ACL 2022) | https://arxiv.org/abs/2202.13669 | paper | Layout transformer pre-trained on one language, fine-tuned on others; experiments on 8 languages | wider (structured documents, multilingual) | yes |
| 8 | General OCR Theory: GOT-OCR 2.0 (Wei et al., StepFun; 2024) | https://arxiv.org/abs/2409.01704 | paper | 580M-parameter end-to-end OCR model; text, formulas, tables, charts; page/slice input; languages not stated on page | wider | yes |
| 9 | SmolDocling (Nassar et al., IBM/Hugging Face; ICCV 2025) | https://arxiv.org/abs/2503.11576 | paper | 256M-parameter VLM, DocTags output; "competes with VLMs up to 27 times larger"; languages not stated | wider (page conversion) | yes |
| 10 | Florence-2 (Xiao et al., Microsoft; 2023) and base model card | https://arxiv.org/abs/2311.06242 ; https://huggingface.co/microsoft/Florence-2-base | paper + card | 0.23B base, MIT licence; `<OCR>` and `<OCR_WITH_REGION>` tasks; languages not stated | wider (vision foundation model) | yes |
| 11 | PaliGemma 2 (Steiner et al., Google; 2024) and 3B-448 card | https://arxiv.org/abs/2412.03555 ; https://huggingface.co/google/paligemma2-3b-pt-448 | paper + card | ~3B, gated Gemma licence; base model for fine-tuning; 34 translated caption languages; DocVQA/TextVQA figures | wider | yes |
| 12 | SmolVLM-256M and SmolVLM2-2.2B model cards (Hugging Face) | https://huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct ; https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct | model cards | 0.3B / 2.2B, Apache 2.0, English only; DocVQA and OCRBench figures; under 1 GB GPU RAM (256M) | wider | yes |
| 13 | Qwen2.5-VL-3B-Instruct card (Alibaba) | https://huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct | model card | 3B family member (4B in safetensors metadata); DocVQA 93.9; licence not stated on fetched page | wider | yes |
| 14 | MiniCPM-V: A GPT-4V Level MLLM on Your Phone (Yao et al.; 2024) | https://arxiv.org/abs/2408.01800 | paper | MiniCPM-Llama3-V 2.5; phone deployment claim; 30+ languages; OpenCompass over 11 benchmarks | wider | yes |
| 15 | Moondream2 card (vikhyatk) | https://huggingface.co/vikhyatk/moondream2 | model card | ~2B, Apache-2.0; DocVQA 79.3, OCRBench 61.2; languages not listed | wider | yes |
| 16 | Gemma 3n E2B-it card (Google) | https://huggingface.co/google/gemma-3n-E2B-it | model card | raw 6B / effective 2B; "designed for efficient execution on low-resource devices"; 140+ text languages; gated Gemma licence; no OCR benchmarks on card | wider | yes |
| 17 | GlotOCR Bench (Kargaran et al.; 2026) | https://arxiv.org/abs/2604.12978 | benchmark paper | 100+ scripts, LTR and RTL; models fail beyond a handful of scripts; hallucination on unfamiliar scripts | wider (failure mode, multilingual) | yes |
| 18 | Efficient Multimodal Large Language Models: A Survey (Jin et al.; 2024, rev. 2026) | https://arxiv.org/abs/2405.10739 | survey | Efficient MLLM architectures, strategies, applications; edge motivation | wider | yes |

Search results only (snippet, not fetched): Small Vision-Language Models survey https://arxiv.org/abs/2503.10665 ; Efficient Vision-Language Models survey https://arxiv.org/abs/2504.09724 ; Key information extraction from business documents, systematic review https://arxiv.org/abs/2408.06345 ; FUNSD, DocVQA, SROIE, CORD, Nougat, Qwen/Gemma licences not fetched.

Scope note: every resource is wider than the case. None addresses Urdu or handwriting on phones directly; the nearest are #3 (multilingual and handwritten findings), #17 (script coverage) and #7 (language-independent layout).

## Facts seen

- Donut is OCR-free; the authors say OCR engines are "costly, inflexible across languages and document types, and prone to propagating errors" (paraphrase, https://arxiv.org/abs/2111.15664). Self-reported. No parameter count or scores on the page.
- SmolDocling: 256M parameters; "competes with VLMs up to 27 times larger" (self-reported). https://arxiv.org/abs/2503.11576. Page gives no language list; a Product Hunt comment (snippet only) calls it primarily English.
- SmolVLM-256M-Instruct: ~0.3B, Apache 2.0, English only, DocVQA val 58.3, OCRBench 52.6, "under 1GB of GPU RAM" for single-image inference; card warns output "may appear factual but may not be accurate". https://huggingface.co/HuggingFaceTB/SmolVLM-256M-Instruct (self-reported).
- SmolVLM2-2.2B: DocVQA val 79.98, OCRBench 72.9, English, Apache 2.0, 5.2 GB GPU RAM for video inference. https://huggingface.co/HuggingFaceTB/SmolVLM2-2.2B-Instruct (self-reported).
- Qwen2.5-VL-3B-Instruct: DocVQA test 93.9, InfoVQA 77.1, TextVQA 79.3; card language tag is English; licence not stated on the fetched page; community llama.cpp/Ollama quantisations listed. https://huggingface.co/Qwen/Qwen2.5-VL-3B-Instruct (self-reported).
- PaliGemma 2 3B-448 (fine-tuned): DocVQA 73.6, TextVQA 75.2; the 224 variant scores DocVQA 39.9, so resolution matters strongly; base model meant for fine-tuning; gated licence. https://huggingface.co/google/paligemma2-3b-pt-448 (self-reported).
- Moondream2: ~2B, Apache-2.0, DocVQA 79.3, OCRBench 61.2; no language list; card points to Moondream 3 Preview as the newer version. https://huggingface.co/vikhyatk/moondream2 (self-reported).
- Gemma 3n E2B-it: raw 6B, effective 2B, 140+ languages, "efficient execution on low-resource devices"; images encoded at 256 tokens each; no image/OCR benchmarks on the card; gated licence. https://huggingface.co/google/gemma-3n-E2B-it
- Florence-2-base: 0.23B, MIT licence, `<OCR>` and `<OCR_WITH_REGION>` tasks, languages not stated. https://huggingface.co/microsoft/Florence-2-base
- LayoutLMv3-base: ~0.1B, English only, CC BY-NC-SA 4.0 (non-commercial), no scores on the card. https://huggingface.co/microsoft/layoutlmv3-base
- LiLT: tested on eight languages (not named on page); layout learned in one language can transfer. https://arxiv.org/abs/2202.13669
- MiniCPM-V (Llama3-V 2.5): claims GPT-4V-level on OpenCompass (11 benchmarks), 30+ languages, phone deployment, "low hallucination rates" (all self-reported; model size not on the page). https://arxiv.org/abs/2408.01800
- OCRBench: 1000 QA pairs, 29 datasets; models show weaknesses on multilingual text, handwritten text and non-semantic text. https://arxiv.org/abs/2305.07895 (snippet from search plus abstract).
- GlotOCR Bench: models "hallucinate characters from similar scripts they already know" or output noise on unfamiliar scripts; performance tracks script-level pretraining coverage; the page does not confirm whether Urdu or Arabic script is included. https://arxiv.org/abs/2604.12978. A search snippet (not fetched) says Arabic, Cyrillic, Devanagari drop on mid-resource scripts.
- No fetched page isolates digit or numeral hallucination; a search snippet says no digit-specific benchmark was found by the search. Exact-figure reliability for money values is therefore not evidenced by these sources.
- MLLM VRDU survey lists multilingual documents and data scarcity as open challenges. https://arxiv.org/abs/2507.09861

DONE 2026-12-05 20:55:40 +05:00
