# P39 R8: distillation, PEFT, quantization, edge-model papers

Note: figures below come from WebFetch summaries of each page (a small model quoting the page), not my own full read; "paraphrase" marks non-verbatim lines. Read 2026-12-05.

### F1 Hinton et al., Distilling the knowledge in a NN — https://arxiv.org/abs/1503.02531 — fetched yes (abstract only; body failed twice: html absent, PDF unreadable)
1. Abstract: distill "the knowledge in an ensemble into a single model" because ensembles are "cumbersome" and too costly to deploy to many users.
2. Abstract: "surprising results on MNIST" and "significantly improve the acoustic model of a heavily used commercial system" (no numbers on the abstract page).
3. Paraphrase: PDF outline shows sections on MNIST, speech recognition, JFT specialists, soft targets as regularizers. Table values, labelled-data amounts, temperature and limitations were not obtained.

### F2 Distilling Step-by-Step — https://arxiv.org/html/2305.02301 — fetched yes
1. Teacher 540B PaLM supplies chain-of-thought rationales as extra supervision in a multi-task setup; students are T5 220M, 770M, 11B. Datasets in Sec. 4: e-SNLI, ANLI, CQA, SVAMP (abstract says 44 benchmarks; page does not reconcile).
2. "by using only 12.5% of the full e-SNLI dataset, Distilling step-by-step can outperform standard finetuning trained with 100%". Data cut needed to beat standard finetuning: 75% ANLI, 25% CQA, 20% SVAMP.
3. 770M T5 beats few-shot prompted 540B PaLM using 80% of the data on one benchmark; 220M beats it on e-SNLI (over 2000x smaller), 770M on ANLI/SVAMP (over 700x), 11B on CQA (over 45x).
4. Table 1 (220M T5, 100% data), standard finetune vs step-by-step PaLM: e-SNLI 88.38 vs 89.51; ANLI 43.58 vs 49.58; CQA 62.19 vs 63.29; SVAMP 62.63 vs 65.50. With 20B GPT-NeoX as teacher: 89.12 / 48.15 / 63.25 / 63.00.
5. Table 2: single-task rationale training can fall below standard finetuning (ANLI 43.50, CQA 61.37).
6. Limitations: needs about 10 few-shot demonstrations per task; "slight training-time computation overhead" (none at test time); students inherit teacher bias.

### F3 Survey on KD of LLMs — https://arxiv.org/html/2402.13116 — fetched yes (first 100k of 308k chars read)
1. Six teacher-knowledge types: "Labeling, Expansion, Data Curation, Feature, Feedback, and Self-Knowledge".
2. Phi-1 "outperforms nearly all open-source models on coding benchmarks like HumanEval and MBPP"; described as 10x smaller model, 100x smaller dataset. Self-Instruct: 175 seed tasks to 52K instructions.
3. Limits: Expansion "can lead to a dataset with inherent bias from LLMs" and homogeneity; conversation-derived data raises privacy concerns; feature-based distillation "is not suitable for black-box LLMs".
4. Forward KL: "mode-covering phenomenon can potentially lead to hallucinations and low-quality generations".

### F4 LoRA — https://arxiv.org/html/2106.09685 — fetched yes (last 13k chars unread)
1. "LoRA can reduce the number of trainable parameters by 10,000 times and the GPU memory requirement by 3 times" (vs GPT-3 175B full finetune); VRAM 1.2TB to 350GB.
2. GLUE, RoBERTa base: LoRA 87.2 avg with 0.3M trainable params vs full FT 86.4 with 125.0M. DeBERTa XXL: 91.3 (4.7M) vs 91.1 (1.5B). GPT-2 medium E2E BLEU 70.4 (0.35M) vs 68.2 (354.92M).
3. "LoRA matches or exceeds the fine-tuning baseline on all three datasets" (GPT-3 175B, Table 4).
4. "introducing no inference latency compared to a fully fine-tuned model, by construction".
5. Limits: "not straightforward to batch inputs to different tasks" when merged; small rank not expected to work "for every task or dataset".

### F5 QLoRA — https://arxiv.org/html/2305.14314 — fetched yes (last 14k chars unread)
1. "finetune a 65B parameter model on a single 48GB GPU"; NF4 data type, double quantization (about 0.37 bit/param, ~3 GB at 65B), paged optimizers.
2. "QLoRA with NF4 replicates both 16-bit full finetuning and 16-bit LoRA finetuning performance"; MMLU avg 53.1 (NF4+DQ) vs 53.0 (BFloat16).
3. Guanaco 65B reaches 99.3% of ChatGPT on Vicuna benchmark, 33B 97.8%.
4. "a 9k sample dataset (OASST1) outperformed a 450k sample dataset (FLAN v2, subsampled)" on chatbot performance.
5. Limits: "we did not establish that QLoRA can match full 16-bit finetuning performance at 33B and 65B scales"; MMLU does not reliably predict chatbot quality.

### F6 LoRA Land — https://arxiv.org/html/2405.00732 — fetched yes (vendor Predibase; self-reported)
1. 310 LoRA fine-tuned models, 10 base models (2B-7B class), 31 tasks; 4-bit, rank 8, 40,000 steps. Train sets 635 (glue_wnli) to 560,000 (dbpedia) examples; eval on first 1,000 examples.
2. Abstract: "4-bit LoRA fine-tuned models outperform base models by 34 points and GPT-4 by 10 points on average"; body reports +38.7 over base (figures differ).
3. 224 of 310 (72.3%) beat the GPT-4 benchmark; 301 of 310 beat own base model; exceptions mostly Gemma.
4. Wins: narrow, mostly classification tasks (GLUE, near 90%). GPT-4 still wins 6 of 31 tasks, "particularly in broader, more complex domains such as Python coding and MMLU" (magicoder, mmlu, glue_wnli, arc_combined, wikisql, boolq).
5. Limits stated: 1,000-example eval cap may bias; no advanced prompting; fixed hyperparameters; only 2B and 7B sizes.

### F7 GPTQ — https://arxiv.org/html/2210.17323 — fetched yes
1. Quantizes 175B models in "approximately four GPU hours" (4.2 h OPT-175B, 3.8 h BLOOM-176B, one A100); 3 or 4 bit.
2. WikiText2 perplexity, FP16 / RTN4 / GPTQ4 / RTN3 / GPTQ3: OPT-175B 8.34 / 10.54 / 8.37 / 7.3e3 / 8.68; BLOOM-176B 8.11 / 8.37 / 8.21 / 571 / 8.64.
3. Batch-1 latency: A100 230 ms to 71 ms (3-bit); A6000 589 ms to 130 ms.
4. Calibration: "128 random 2048 token segments from the C4 dataset" (generic text). Post-training, no retraining.
5. Limits: speedups from less memory movement; "lack of hardware support for mixed-precision operands"; no activation quantization; focus on generative tasks.

### F8 AWQ — https://arxiv.org/html/2306.00978 — fetched yes
1. "Protecting only 1% salient weights can greatly reduce quantization error" (salient chosen by activation magnitude); OPT-6.7B INT3-g128 perplexity 23.54 (RTN) to 11.39.
2. WikiText-2 INT3-g128: LLaMA-7B RTN 7.01, GPTQ 8.81, GPTQ-R 6.53, AWQ 6.35; OPT-13B RTN 46.04, AWQ 10.56 (FP16 10.13). INT4-g128 LLaMA-7B RTN 5.96, GPTQ 6.22, AWQ 5.78; Llama-2-70B 3.46 / 3.42 / 3.41.
3. Calibration: 16 sequences vs GPTQ 192; distribution shift raises AWQ perplexity 0.5-0.6 vs GPTQ 2.3-4.9.
4. TinyChat: about 3.2-3.3x faster than HF FP16 on desktop, laptop and mobile GPUs; 3.9x RTX 4090, 3.5x Jetson Orin. 13B at about 30 tok/s on RTX 4070 laptop (8GB); 7B on Raspberry Pi 4B about 0.7 tok/s.
5. VLMs: VILA INT4-g128 "consistently shows lossless performance on all benchmarks" (11 tasks).
6. Limit: FP16 salient weights make "mixed-precision data type ... implementation difficult", so per-channel scaling used.

### F11 Survey of Quantization Methods — https://arxiv.org/html/2103.13630 — fetched yes (last 69k chars unread)
1. "With current methods, it is straightforward to quantize and deploy different NN models to INT8, without losing accuracy" (general claim, not a measured table).
2. PTQ needs no retraining and can work with "limited or unlabeled" data, but "often comes at the cost of lower accuracy as compared to QAT, especially for low-precision quantization". QAT's drawback: "computational cost of re-training".
3. "it has proven very difficult to go below half-precision without significant tuning"; ultra-low uniform quantization "can cause significant accuracy degradation".
4. Edge: "the Edge TPU ... only supports 8-bit arithmetic"; many edge processors lack floating point support.
5. Abstract: 4-bit or less could cut memory and latency up to 16x; "4x to 8x are often realized in practice". "software for lower bit-precision quantization is not widely available". No numeric tables on the page.

### F12 Gemma 3 QAT blog — https://developers.googleblog.com/en/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/ — fetched yes (vendor, self-reported)
1. Weights-only int4 memory: 27B 54 GB to 14.1 GB; 12B 24 to 6.6; 4B 8 to 2.6; 1B 2 to 0.5. Excludes KV cache.
2. QAT: "~5,000 steps", non-quantized checkpoint probabilities as targets.
3. "reduces the perplexity drop by 54% when quantizing to Q4_0" (llama.cpp perplexity). No independent benchmark table.
4. 27B on RTX 3090 (24GB); 12B on RTX 4060 Laptop (8GB); 4B and 1B for constrained systems "including phones".

### F13 Gemma 3 Technical Report — https://arxiv.org/html/2503.19786 — fetched yes
1. Sizes 1B, 4B, 12B, 27B; 256k vocab. QAT: about 5,000 steps; formats per-channel int4, per-block int4, switched fp8. Table 3 (32,768 ctx), 27B: weights 54.0 GB bf16 to 14.1 GB int4; with KV cache 72.7 to 32.8 GB.
2. "Our post-training approach relies on an improved version of knowledge distillation" from a large instruction-tuned teacher plus RL.
3. Vision: "400M variant of the SigLIP encoder", 896x896 images; Pan & Scan raises 4B DocVQA 72.8 to 81.0 (Table 8).
4. Table 6 instruction-tuned 1B / 4B: MMLU-Pro 14.7 / 43.6; GPQA Diamond 19.2 / 30.8; SimpleQA 2.2 / 4.0.
5. No dedicated limitations section in the text received.

### F14 MobileLLM — https://arxiv.org/html/2402.14905 — fetched yes (last 15k chars unread)
1. "2.7%/4.3% accuracy boost over preceding 125M/350M state-of-the-art models" on zero-shot common-sense tasks; LS variant adds about 0.7 / 0.8 more.
2. Design: deep-and-thin beats shallow-wide; embedding sharing saves about 16M params for 0.2-point drop; GQA 16 query / 4 KV heads comparable at 125M; block-wise weight sharing adds depth without stored params.
3. "W8A8 PTQ results in a modest accuracy drop of within 0.5%" (simple per-token min-max PTQ).
4. iPhone 13 FP16: LS adds about 2.6% latency; 60-layer unshared model +86%.
5. MobileLLM-350M: MT-Bench 3.28, AlpacaEval win 47.08%; API calling intent EM 65.3 vs LLaMA-v2 7B 62.8, structure EM 48.8 vs 50.9 (synthetic dataset).
6. Knowledge distillation was "2.6-3.2x slower and gave no clear accuracy gain" (summary wording); latency on one device only.

## Questions raised
1. Do the step-by-step results (classification/QA on text) carry to a task whose output is exact structured fields read from an image?
2. What teacher outputs (labels, rationales, soft targets) exist for receipt photos, and is a rationale-style signal available?
3. LoRA Land wins were mostly classification; where do extraction-with-exact-match tasks sit between its wins and its 6 losses?
4. Do 4-bit perplexity losses (GPTQ, AWQ) translate to exact-match loss on number and date fields?
5. Does the 8-bit "within 0.5%" (MobileLLM, 125M-350M, common-sense) hold for vision-language models at similar size?
6. How does the Gemma 3 1B/4B int4 memory (0.5 / 2.6 GB, weights only) compare with RAM left on low-end phones once the KV cache and image tokens are added?
7. What labelled-example counts did the fine-tuned small models need for narrow tasks, outside the 635-560,000 range quoted?
8. Is QAT (about 5,000 steps) or post-training quantization the stated route for models under 4B, and what does each cost?

DONE 2026-12-05 21:02:19 +05:00
