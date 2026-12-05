# P39 R7 small vision-language models (read, fetched 2026-12-05)

Notes: PDF URLs failed (size/binary); arXiv abs/html used as the second try. Quotes are from WebFetch's small-model extraction (short quotes; tables partly paraphrased). Model-card benchmark figures are self-reported by the publisher; metric often unnamed on the card.

### E10 Florence-2 — arXiv 2311.06242 (pdf failed, abs yes) and HF microsoft/Florence-2-base (yes) — fetched partial
1. HF card: "License: mit." (self-reported by publisher).
2. HF card: "Model size 0.2B params"; table lists Florence-2-base "0.23B"; tensor type F16. No file size stated.
3. HF card: prompts `<OCR>` and `<OCR_WITH_REGION>` exist. Card has no language list and no limitations section.
4. HF card zero-shot row: "| Florence-2-base | 0.23B | 133.0 | 118.7 | 70.1 | 34.7 |" (column headers not captured; metrics unknown).
5. arXiv abstract: tasks "captioning, object detection, grounding or segmentation"; data "FLD-5B ... 5.4 billion comprehensive visual annotations on 126 million images". Paper body (OCR tables, resolution) not read: PDF too large.

### E11 PaliGemma 2 — arXiv 2412.03555 (pdf failed, html yes) and HF google/paligemma2-3b-pt-448 (yes) — fetched yes (html last 7 K chars unread)
1. Paper s1: "3 different sizes (3B, 10B, 28B)" and "3 different resolutions (224px2, 448px2, 896px2)"; Fig 1: "256/1024/ 4096 tokens" for 224/448/896.
2. Paper Table 13 (val, metric not named in the extract): DocVQA 3B 224px 139.9, 448px 173.6; TextVQA 3B 224px 159.6, 448px 175.2 (scale differs from the HF card's 73.6, so not comparable without the metric).
3. HF card (448-3B column, self-reported): DocVQA val 73.6; TextVQA val 75.2; OCR-VQA 75.7. Model size "3B params" BF16. No memory figure.
4. Licence: card "License: gemma", Terms of Use at ai.google.dev/gemma/terms; "you have to accept the conditions to access its files and content". Paper licence for weights not stated in extract.
5. Languages: card "multiple languages" unlisted; data translated "to translate into 34 additional languages"; paper mentions XM3600 (avg35). No Urdu statement seen.
6. Limitations: "not a multi-turn chatbot"; "they are not knowledge bases". Text detection Table 2 (HierText protocol, P/R/F1): ICDAR'15 3B-896px F1 75.9; Total-Text F1 74.2.

### E12 SmolVLM-256M and SmolVLM2-2.2B — HF cards — fetched yes
1. 256M: "0.3B params"; "under 1GB of GPU RAM" for one image; "64 visual tokens to encode image patches of size 512×512". Apache 2.0.
2. 256M benchmarks (metric unnamed, self-reported): DocVQA val 58.3; OCRBench 52.6; TextVQA val 49.9. Languages listed: English.
3. SmolVLM2-2.2B: "2B params" (title 2.2B); "requiring only 5.2GB of GPU RAM for video inference"; Apache 2.0; English only; tensor type F32.
4. SmolVLM2-2.2B vs SmolVLM-2.2B (metric unnamed): DocVQA val 79.98 vs 79.7; OCRBench 72.9 vs 65.5; TextVQA val 73.21 vs 72.1.
5. Limitations both: "The model may produce content that appears factual but may not be accurate"; "not intended for high-stakes scenarios or critical decision-making processes". No file sizes on page; no image-token count for 2.2B.

### E13 Qwen2.5-VL-3B-Instruct — HF — fetched yes (licence, OCRBench, KIE not in extract)
1. "We have three models with 3, 7 and 72 billion parameters"; metadata "4B params".
2. "The default range for the number of visual tokens per image in the model is 4-16384"; example range "256-1280" (min_pixels 256*28*28, max_pixels 1280*28*28); "By default, it uses the native resolution for input."
3. Benchmarks (metric unnamed): DocVQA test 93.9; TextVQA val 79.3 (3B). OCRBench, CC-OCR, KIE not captured.
4. Languages: only "English" captured; Arabic/Urdu not mentioned. Licence text not captured.
5. Memory: no figure; recommends FlashAttention-2; resolution settings "balance speed and memory usage".

### E14 MiniCPM-V — arXiv 2408.01800 (pdf failed, html yes) — fetched yes
1. Table 4: MiniCPM-V 1.0/2.0 = 2.8B; MiniCPM-Llama3-V 2.5 = 8.5B (Llama3-Instruct 8B base).
2. Visual tokens: slices "encoded into 1,024 tokens" then compressed to "64 queries for MiniCPM V1&2 and 96 tokens for MiniCPM-Llama3-V 2.5".
3. Table 5 (OCRBench / TextVQA val / DocVQA test): MiniCPM-V 2.0 2.8B 605 / 74.1 / 71.9; MiniCPM-Llama3-V 2.5 8.5B 725 / 76.6 / 84.8; GPT-4V 645 / 78.0 / 88.4.
4. Phone, Xiaomi 14 Pro (Snapdragon 8 Gen 3): fp16 "typically demands 16~17G memory"; Q4_K_M "around 5G"; baseline encode 64.2 s, decode 1.3 tok/s; after optimisation decode 8.2 tok/s; with NPU visual encode 3.7 s to 1.3 s. Device RAM "12GB to 16GB". (These figures are for the 8.5B model.)
5. Languages: "multilingual support for 30+ languages"; "90K multilingual data over 36 languages". Urdu not named in extract.
6. Hallucination (Object HalBench, response/mention rate, lower better): 10.3 / 5.0 vs GPT-4V 13.6 / 7.3. Limitation: "the model service can be limited by the battery capacity."

### E15 moondream2 — HF — fetched yes
1. "License: apache-2.0"; "2B params"; BF16; no file size.
2. Changelog 2025-04-15 (self-reported): "DocVQA up from 76.5 to 79.3, TextVQA up from 74.6 to 76.3".
3. No memory footprint, resolution or language list; quantised builds exist for llama.cpp, Ollama, LM Studio.
4. 2025-06-21 changelog: new tokenizer "eases future multilingual extensions". Card advises "specifying a revision" for production because the model is updated often. No limitations section.

### E16 gemma-3n-E2B-it — HF — fetched yes
1. "the raw parameter count of this model is 6B" (widget 5B); "an effective size of 2B and 4B parameters"; "memory footprint comparable to a traditional 2B model" (page claim).
2. "Images, normalized to 256x256, 512x512, or 768x768 resolution and encoded to 256 tokens each"; 32K input context.
3. Licence "gemma"; must "review and agree to Google's usage license"; terms ai.google.dev/gemma/terms.
4. "trained with data in over 140 spoken languages"; evaluation "included primarily English language prompts".
5. No OCR/DocVQA/ChartQA rows in extract (text benchmarks only, e.g. MGSM 53.1).
6. Limitations: "not knowledge bases"; "may generate incorrect or outdated factual statements".

### E17 GlotOCR Bench — arXiv 2604.12978 (pdf failed, html yes) — fetched yes
1. "a benchmark covering 158 Unicode scripts with clean and degraded image variants"; Latin the only High tier; nine Mid scripts including Arabic.
2. Arabic script is Mid-tier; "Arabic shows the most severe degradation" among four scripts analysed. Urdu is not evaluated (appears only in related work).
3. 14 models (12 open-weight incl. dots.ocr, olmOCR-2, PaddleOCR-VL-1.5, DeepSeek-OCR-2, HunyuanOCR, Qwen3-VL-8B; 2 proprietary: Gemini 3.1 Flash-Lite, GPT-4.1). Metric CER and Acc@5.
4. "Gemini 3.1 Flash-Lite ranks first with CER 27.7 and Acc@5 61.9%"; low-resource scripts: best three "reach only 7.7%" Acc@5.
5. Hallucination: "only 12.5% of predictions are on average assigned to the correct script"; "Cross-script hallucination accounts for 68.4% on average"; "models overwhelmingly prefer to confabulate in a wrong script rather than abstain."
6. Limitations: "Sentences with mixed bidirectional content are excluded"; "we do not investigate code-switching"; 68 scripts have under 100 sentences; cap 100 sentences per script.

### E18 Efficient MLLM survey — arXiv 2405.10739 (pdf failed, html yes) — fetched partial (first 100 K of 213 K chars)
1. Sec 2.3: "efficient MLLMs typically employ language models with less than 3 billion parameters" (general characterisation).
2. Sec 2.3: "Phi-3-mini can be easily deployed locally on a modern phone" (no device or latency figures).
3. Sec 2.4: raising resolution raises visual token count; "quadratic scaling of computational costs with the number of input tokens".
4. Sec 2.4: "TinyChart and TextHawk focus on document-oriented tasks" (no results in extract).
5. Sec 2.4: LLaVA-UHD "supporting 6 times larger resolution images using only 94% of the inference computation" (baseline unspecified). Intro: LLaVA-1.5 13B "requires 18.2T FLOPS and 41.6G of memory" for one 336x336 example.
6. Limitations section (8.1) not read. Counts inconsistent: Table 1 "17" models vs "22" in Table 4 text.

## Questions raised
1. Which of these models handle Urdu (Nastaliq) text at all, given cards list English only or unlisted languages?
2. What is the CER on Arabic-script text for the 0.2-3B models, given GlotOCR reports Arabic as the worst Mid script and Urdu unevaluated?
3. Do the models abstain or confabulate digits when a receipt is blurred (GlotOCR reports confabulation over abstention for scripts)?
4. What RAM and decode speed do the 0.3B-3B models need on a 2-4 GB phone, given the only phone figures are for an 8.5B model on a flagship?
5. How many visual tokens does a tall receipt image need at a resolution where small digits stay legible?
6. Do the Gemma-licence terms (acceptance gate, terms link) permit download-after-install redistribution in a commercial app?
7. How do DocVQA/OCRBench scores translate to exact-digit amount extraction, since the cards give metrics unnamed?
8. What are Qwen2.5-VL-3B licence terms (3B size) and its Arabic-script ability, not captured here?

DONE 2026-12-05 21:03:00 +05:00
