# P39 collect F: small models, distillation, quantization, constrained decoding

## Tried
Searches (WebSearch, mode standard), all worked:
- LoRA Land: 310 fine-tuned LLMs that rival GPT-4
- Gemma 3 QAT quantization-aware training models announcement
- llama.cpp GBNF grammars documentation constrained sampling

Fetches (WebFetch), all worked (abstract pages, https://arxiv.org/abs/<id>): 1503.02531, 2305.02301, 2402.13116, 2106.09685, 2305.14314, 2405.00732, 2210.17323, 2306.00978, 2208.07339, 2211.10438, 2103.13630, 2402.14905, 2502.02737, 2503.19786, 2404.14219, 2503.01743, 2412.15115, 2307.09702, 2411.15100, 2408.02442, 2005.14165, 2203.11171, 2205.10625, 2005.11401, 2309.11495.
Also fetched, worked: https://developers.googleblog.com/en/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/ and https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md.
Failed/refused: none. Note: WebFetch summarises the page with a small model, so wording is paraphrase unless quoted; no direct-quote verification against raw text was done.

## Resources
All scope = wider (general methods, none measured on receipts) unless noted. All Fetched = yes.

| # | Title (authors, venue/year) | URL | Kind | What it claims | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | Distilling the Knowledge in a Neural Network (Hinton, Vinyals, Dean; NIPS DL workshop 2014, arXiv 2015) | https://arxiv.org/abs/1503.02531 | paper | Compress an ensemble into one deployable model; MNIST and a commercial acoustic model | wider | yes |
| 2 | Distilling Step-by-Step (Hsieh et al.; Findings of ACL 2023) | https://arxiv.org/abs/2305.02301 | paper | Rationales from an LLM as extra supervision; fine-tuned 770M T5 beats few-shot 540B PaLM on one benchmark using 80% of data (4 NLP benchmarks) | wider; NLP benchmarks, not extraction from images | yes |
| 3 | A Survey on Knowledge Distillation of LLMs (Xu et al.; arXiv 2024, v4) | https://arxiv.org/abs/2402.13116 | survey | KD organised as algorithm / skill / verticalization; data augmentation central | wider | yes |
| 4 | LoRA (Hu et al.; 2021) | https://arxiv.org/abs/2106.09685 | paper | Matches/beats full fine-tuning on RoBERTa, DeBERTa, GPT-2, GPT-3; up to 10,000x fewer trainable params vs GPT-3 175B, ~3x less GPU memory | wider | yes |
| 5 | QLoRA (Dettmers et al.; 2023) | https://arxiv.org/abs/2305.14314 | paper | 65B fine-tuned on one 48GB GPU via 4-bit NF4; Guanaco reaches 99.3% of ChatGPT on Vicuna benchmark; 1,000+ models fine-tuned | wider | yes |
| 6 | LoRA Land: 310 Fine-tuned LLMs that Rival GPT-4 (Zhao et al., Predibase; 2024) | https://arxiv.org/abs/2405.00732 | paper (vendor report) | 10 base models x 31 tasks; 4-bit LoRA models beat base by 34 points and GPT-4 by 10 points on average | wider; closest evidence for "narrow task beats large general", self-reported by a vendor | yes |
| 7 | GPTQ (Frantar et al.; ICLR 2023) | https://arxiv.org/abs/2210.17323 | paper | One-shot 3-4 bit weight quantization of 175B in ~4 GPU hours, negligible accuracy loss; 3.25x (A100) / 4.5x (A6000) speedup | wider; GPU-centred | yes |
| 8 | AWQ (Lin et al.; MLSys 2024) | https://arxiv.org/abs/2306.00978 | paper | Protect ~1% salient weights via activation statistics; TinyChat >3x speedup over HF FP16 on desktop and mobile GPUs | wider | yes |
| 9 | LLM.int8() (Dettmers et al.; NeurIPS 2022) | https://arxiv.org/abs/2208.07339 | paper | Int8 matmul halves inference memory with no degradation, outliers kept in 16-bit (>99.9% in 8-bit); OPT-175B | wider | yes |
| 10 | SmoothQuant (Xiao et al.; ICML 2023) | https://arxiv.org/abs/2211.10438 | paper | W8A8 post-training quantization; up to 1.56x speedup, 2x memory reduction, negligible accuracy loss | wider | yes |
| 11 | A Survey of Quantization Methods for Efficient NN Inference (Gholami et al.; 2021) | https://arxiv.org/abs/2103.13630 | survey | Reductions of 4x to 8x often realised; up to 16x for <=4-bit | wider; pre-LLM, general NN | yes |
| 12 | Gemma 3 QAT Models (Google Developers Blog, 2025-04-18) | https://developers.googleblog.com/en/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/ | official docs/blog | QAT, ~5,000 steps, Q4_0; weights VRAM 4B: 8 GB -> 2.6 GB, 1B: 2 GB -> 0.5 GB; perplexity drop reduced by 54% | wider; vendor self-reported | yes |
| 13 | Gemma 3 Technical Report (Gemma Team; 2025) | https://arxiv.org/abs/2503.19786 | model report | 1B-27B; trained with distillation; Gemma3-4B-IT competitive with Gemma2-27B-IT | wider | yes |
| 14 | MobileLLM (Liu et al.; ICML 2024) | https://arxiv.org/abs/2402.14905 | paper | Sub-billion deep-thin models; +2.7%/4.3% over prior 125M/350M SOTA; API calling close to LLaMA-v2 7B | wider; closest to phone use | yes |
| 15 | SmolLM2 (Ben Allal et al.; 2025) | https://arxiv.org/abs/2502.02737 | model report | 1.7B trained on ~11T tokens; outperforms Qwen2.5-1.5B and Llama3.2-1B | wider | yes |
| 16 | Phi-3 Technical Report (Abdin et al.; 2024) | https://arxiv.org/abs/2404.14219 | model report | phi-3-mini 3.8B, 3.3T tokens, 69% MMLU, 8.38 MT-bench, deployable on a phone | wider | yes |
| 17 | Phi-4-Mini Technical Report (Microsoft; 2025) | https://arxiv.org/abs/2503.01743 | model report | 3.8B, matches models ~2x size on math/coding; 200K vocab, GQA | wider | yes |
| 18 | Qwen2.5 Technical Report (Qwen team; 2024) | https://arxiv.org/abs/2412.15115 | model report | 18T tokens; several open sizes plus quantized versions; abstract gives no small-size figures (only 72B claim) | wider; small sizes not detailed on abstract page | yes |
| 19 | Efficient Guided Generation for LLMs (Willard, Louf; 2023) | https://arxiv.org/abs/2307.09702 | paper | FSM-based guiding by regex/CFG, guarantees structure, little overhead (Outlines) | wider | yes |
| 20 | XGrammar (Dong et al.; MLSys 2025) | https://arxiv.org/abs/2411.15100 | paper | Grammar engine, up to 100x speedup, near-zero overhead (self-reported) | wider | yes |
| 21 | llama.cpp GBNF Guide (grammars/README.md) | https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md | official docs | GBNF constrains output; JSON Schema subset converted, unsupported features skipped silently; schema not added to prompt; slow optional chains | wider | yes |
| 22 | Let Me Speak Freely? (Tam et al.; arXiv 2024) | https://arxiv.org/abs/2408.02442 | paper | Significant decline in reasoning under format restrictions; stricter = worse (reasoning tasks) | wider; reasoning tasks, extraction not the focus | yes |
| 23 | Language Models are Few-Shot Learners (Brown et al.; 2020) | https://arxiv.org/abs/2005.14165 | paper | GPT-3 175B, few-shot without gradient updates, sometimes near fine-tuned SOTA | wider | yes |
| 24 | Self-Consistency (Wang et al.; ICLR 2023) | https://arxiv.org/abs/2203.11171 | paper | Sample many reasoning paths, majority answer; GSM8K +17.9%, SVAMP +11.0%, AQuA +12.2%, StrategyQA +6.4%, ARC-c +3.9% | wider | yes |
| 25 | Least-to-Most Prompting (Zhou et al.; ICLR 2023) | https://arxiv.org/abs/2205.10625 | paper | Decompose into subproblems; SCAN >=99% with 14 exemplars vs 16% CoT (code-davinci-002) | wider | yes |
| 26 | Retrieval-Augmented Generation (Lewis et al.; NeurIPS 2020) | https://arxiv.org/abs/2005.11401 | paper | Parametric + retrieved non-parametric memory; SOTA on three open-domain QA tasks | wider | yes |
| 27 | Chain-of-Verification (Dhuliawala et al.; arXiv 2023) | https://arxiv.org/abs/2309.11495 | paper | Draft, plan verification questions, answer independently, revise; fewer hallucinations on Wikidata list questions, MultiSpanQA, long-form | wider | yes |

## Facts seen
All from fetched pages (via WebFetch summary), denominator as stated.
- LoRA Land: 4-bit LoRA models beat base models by 34 points and GPT-4 by 10 points on average; 10 base models, 31 tasks, 310 models. https://arxiv.org/abs/2405.00732 (average, so not every model beat GPT-4; vendor-authored).
- Distilling Step-by-Step: fine-tuned 770M T5 beat few-shot 540B PaLM on one benchmark with 80% of data; standard fine-tuning failed even with 100%; 4 NLP benchmarks. https://arxiv.org/abs/2305.02301
- LoRA: up to 10,000x fewer trainable parameters, ~3x less GPU memory vs GPT-3 175B with Adam. https://arxiv.org/abs/2106.09685
- QLoRA: Guanaco reaches 99.3% of ChatGPT on Vicuna benchmark; 65B on one 48GB GPU. https://arxiv.org/abs/2305.14314
- GPTQ: 3-4 bit weights with "negligible accuracy loss" on 175B GPT models; 2-bit/ternary keeps only "reasonable" accuracy. https://arxiv.org/abs/2210.17323
- LLM.int8(): no performance degradation at 175B; >99.9% of values multiplied in 8-bit. https://arxiv.org/abs/2208.07339
- SmoothQuant: W8A8, up to 1.56x speedup, 2x memory reduction, negligible accuracy loss. https://arxiv.org/abs/2211.10438
- Gemma 3 QAT: weights-only VRAM 4B 8 GB -> 2.6 GB, 1B 2 GB -> 0.5 GB (excludes KV cache); QAT cuts perplexity drop by 54% (baseline and absolute values not given on page). https://developers.googleblog.com/en/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/
- Gemma 3 report: Gemma3-4B-IT claimed competitive with Gemma2-27B-IT (general benchmarks, self-reported). https://arxiv.org/abs/2503.19786
- MobileLLM: sub-billion models; API calling "close to LLaMA-v2 7B in correctness" (abstract wording, self-reported). https://arxiv.org/abs/2402.14905
- SmolLM2 1.7B beats Qwen2.5-1.5B and Llama3.2-1B (self-reported, general benchmarks). https://arxiv.org/abs/2502.02737
- phi-3-mini 3.8B: 69% MMLU, 8.38 MT-bench (self-reported). https://arxiv.org/abs/2404.14219
- Let Me Speak Freely: format restrictions cause a significant decline in reasoning; stricter is worse; abstract gives no models/effect sizes. https://arxiv.org/abs/2408.02442
- llama.cpp GBNF: schema constrains output only and is not added to the prompt; unsupported JSON Schema features skipped silently (so structure is guaranteed, values are not). https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md
- Self-consistency: +17.9% on GSM8K, +3.9% on ARC-c; costs multiple samples. https://arxiv.org/abs/2203.11171

DONE 2026-12-05 20:53:58 +05:00
