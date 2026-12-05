# P39 collect C: measurements of on-device model inference on phones

Collected 2026-12-05. Web tools (WebSearch, WebFetch) worked. Fetched-page summaries are produced by the tool's small model; figures are as returned from the page, not re-checked against the PDF.

## Tried

Searches (all mode standard, all worked):
1. MELTing point: Mobile Evaluation of Language Transformers
2. Small Language Models: Survey, Measurements, and Insights
3. MobileAIBench benchmarking LLMs and LMMs for on-device use cases
4. PowerInfer-2 fast large language model inference on a smartphone
5. Fast On-device LLM Inference with NPUs llm.npu prefill
6. AI Benchmark Ignatov deep learning in the wild Android smartphones
7. MLPerf Mobile inference benchmark paper
8. survey efficient vision-language models edge devices on-device measurements
9. Android Go edition low RAM device requirements 2 GB memory optimization
10. on-device LLM inference low-end smartphones 4GB RAM benchmark llama.cpp measurements
11. benchmarking vision-language models on mobile devices latency memory Android smartphones
12. large language models on mobile devices survey inference memory thermal energy measurement study

Fetches:
- https://arxiv.org/html/2403.12844v4 : worked (first 100,000 of 120,512 chars read)
- https://arxiv.org/html/2409.15790v3 : worked (first 100,000 of 108,448 chars)
- https://arxiv.org/html/2406.10290v1 : worked
- https://arxiv.org/html/2406.06282v3 : worked
- https://arxiv.org/html/2407.05858v2 : worked (first 100,000 of 115,681 chars)
- https://arxiv.org/abs/2012.02328 : worked (abstract only)
- https://arxiv.org/abs/1910.06663 : worked (abstract only)
- https://arxiv.org/html/2504.09724v2 : worked (first 100,000 of 192,349 chars)
- https://arxiv.org/html/2410.03613v5 : worked (first 100,000 of 135,856 chars)
- https://arxiv.org/html/2507.08505v2 : worked
- https://arxiv.org/pdf/2603.23640 : failed (PDF text unreadable; only headings seen)
- https://developer.android.com/guide/topics/androidgo : worked
- https://ar5iv.labs.arxiv.org/html/1810.01109 : worked
- No refusals. Not fetched: MLPerf Client (no search run), Android memory-limit guidance beyond the Go page.

## Resources

Scope is judged against the case "reading receipts on low/mid Android phones". None of these measures OCR or receipt reading. "wider" here means the resource reaches well beyond receipts (general LLM/ML inference on phones). Almost all measured flagship or high-RAM devices, so the low-end gap is real (see Facts).

| # | Title (authors, venue/year) | URL(s) | Kind | What it measured | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | MELTing Point: Mobile Evaluation of Language Transformers (Laskaridis, Katevas, Minto, Haddadi; MobiCom 2024) | https://arxiv.org/abs/2403.12844 ; https://arxiv.org/html/2403.12844v4 | measurement paper | Galaxy S23 (8GB), Pixel 6a (8GB), iPhone 14 Pro (6GB), iPhone SE (4GB), Jetson Orin; TinyLlama 1.1B to Llama-2 13B, 3/4-bit; MLC-LLM, llama.cpp; throughput, energy per prompt, thermals, OOM | wider: all LLM sizes, energy, thermal, OOM across tiers | yes |
| 2 | Small Language Models: Survey, Measurements, and Insights (Lu, Li, Xu et al.; arXiv 2409.15790, v3 2025) | https://arxiv.org/abs/2409.15790 ; https://arxiv.org/html/2409.15790v3 | survey + measurement | 20 SLMs (0.1B-5B) on llama.cpp: prefill/decode latency and memory (weights, KV cache, compute buffer) on Pixel 7 Pro, Xiaomi 12S, MEIZU 18 Pro (CPU), Jetson Orin NX | wider: whole SLM field, phone latency and memory | yes |
| 3 | MobileAIBench: Benchmarking LLMs and LMMs for On-Device Use Cases (Salesforce AI Research; arXiv 2406.10290, 2024) | https://arxiv.org/abs/2406.10290 ; https://arxiv.org/html/2406.10290v1 | benchmark + measurement | iPhone 14 only on-device: 4-bit TinyLlama 1B, Phi-2 3B, Gemma 2B, Llava-Phi-2; TTFT, tokens/s, CPU, RAM, battery; task quality at 16/8/4/3-bit for LLMs and vision LMMs | wider for LLM/LMM tasks; narrower on devices (one iPhone, no Android) | yes |
| 4 | PowerInfer-2: Fast LLM Inference on a Smartphone (Xue et al.; arXiv 2406.06282, 2024) | https://arxiv.org/abs/2406.06282 ; https://arxiv.org/html/2406.06282v3 | systems paper (authors' own system) | OnePlus 12 (24GB), OnePlus Ace 2 (16GB); 7B-47B models; vs llama.cpp, QNN, MLC-LLM, LLMFlash; tokens/s, memory, J/token | wider on model size, but only 16-24GB flagships: a little above the case in method, far above in hardware | yes |
| 5 | Fast On-device LLM Inference with NPUs (llm.npu) (Xu et al.; ASPLOS 2025; arXiv 2407.05858) | https://arxiv.org/abs/2407.05858 ; https://arxiv.org/html/2407.05858v2 | systems paper (authors' own system) | Redmi K70 Pro (24GB), K60 Pro (16GB); Qwen1.5-1.8B, Gemma-2B, Phi-2, LLaMA-2-7B, Mistral-7B; prefill speed, energy, memory vs llama.cpp, TFLite, MNN, MLC | wider: NPU prefill, a stage a vision-language reader would depend on | yes |
| 6 | AI Benchmark: Running Deep Neural Networks on Android Smartphones (Ignatov et al.; ECCVW 2018, arXiv 1810.01109) | https://arxiv.org/abs/1810.01109 ; https://ar5iv.labs.arxiv.org/html/1810.01109 | benchmark + in-the-wild results | over 10,000 phones, 50+ SoCs; classification, segmentation, super-resolution tests; CPU vs NNAPI/GPU/DSP/NPU; RAM limits and driver bugs | wider: whole Android ML stack, includes low-RAM devices; old (2018, non-LLM) | yes |
| 7 | AI Benchmark: All About Deep Learning on Smartphones in 2019 (Ignatov et al.; arXiv 1910.06663) | https://arxiv.org/abs/1910.06663 | benchmark | 200+ devices, 100+ SoCs, 21 tests across chipset vendors | wider; old (2019, non-LLM) | abstract only |
| 8 | MLPerf Mobile Inference Benchmark (Reddi, Kanter, Mattson et al.; MLSys 2022, arXiv 2012.02328) | https://arxiv.org/abs/2012.02328 | industry benchmark paper | CV and NLP tasks on smartphones and PCs; offline throughput, latency, accuracy; first two rounds | wider: industry standard across vendors; pre-LLM; MLPerf Client not searched | abstract only |
| 9 | Understanding Large Language Models in Your Pockets: Performance Study on COTS Mobile Devices (arXiv 2410.03613, v5) | https://arxiv.org/html/2410.03613v5 | measurement paper | 7 devices (Snapdragon 8 Gen 3 down to Snapdragon 870 / Kirin 985, plus M1 iPad); 6 models 1B-7B; llama.cpp CPU/GPU, MLC LLM GPU; throughput, memory, thermal, DVFS, energy | wider; includes mid-tier devices and RAM guidance | yes |
| 10 | Efficient Deployment of Vision-Language Models on Mobile Devices: A Case Study on OnePlus 13R (arXiv 2507.08505) | https://arxiv.org/html/2507.08505v2 | measurement paper | one phone; LLaVA-1.5 7B, MobileVLM-3B, Imp-v1.5 3B on llama.cpp, mllm, MLC-Imp; stage latency, memory, power, die temperature | equal to slightly wider: VLM image-in on a phone, but one flagship; paper has internal inconsistencies (see Facts) | yes |
| 11 | A Survey on Efficient Vision-Language Models (Shinde et al.; arXiv 2504.09724) | https://arxiv.org/html/2504.09724v2 | survey | few edge figures: MobileVLM on SD888 CPU and Jetson; most latency tests on a data-center GPU | wider as a survey, but thin on phone measurements | yes (partly) |
| 12 | LLM Inference at the Edge: Mobile, NPU, and GPU Performance Efficiency Trade-offs Under Sustained Load (Tummalapalli et al.; arXiv 2603.23640) | https://arxiv.org/abs/2603.23640 | measurement paper | sustained-load thermal throttling on phones, NPU, desktop GPU (from search snippet and PDF headings only) | wider; unverified content | snippet only |
| 13 | Android (Go edition) (Google, developer.android.com) | https://developer.android.com/guide/topics/androidgo | official platform page | minimum RAM floor per Android version; features off by default | wider (platform rule for the low-RAM tier); no ML numbers | yes |

Gap: no resource found measures a 2-4GB Android phone running a small LLM/VLM. Closest are #1 (iPhone SE 4GB, Pixel 6a 8GB), #9 (mid-tier Snapdragon 870 / Kirin 985) and #2 (8-12GB phones). No resource measures OCR or receipt reading.

## Facts seen

All from fetched pages unless marked snippet. Denominators as stated.
- MELT, Zephyr-3B 4-bit, 40 input and 135 generated tokens per prompt: 11.54 mWh on S23 (MLC-LLM), 10.43 mWh on iPhone 14 Pro (MLC-LLM), about 543/490 prompts per battery estimate. https://arxiv.org/html/2403.12844v4
- MELT: for models of 3B parameters or fewer, 3-bit was often unusable (hallucinating or repeating the prompt). Same URL.
- MELT: iPhone 14 Pro Zephyr-3B throughput dropped steadily during continuous inference; model load 2.41 s +/- 0.09 s with the device often unresponsive; OOM app crashes and device restarts reported on phones with less RAM. Same URL.
- MELT: dequantize+matmul fused ops took about 97% of prefill and 95.7% of decode runtime for Llama-7B 3-bit on S23 (memory-bound). Same URL.
- SLM survey, llama.cpp, 4-bit, 2048-token context: runtime memory 275MB to 2456MB for 0.1B-3B models. https://arxiv.org/html/2409.15790v3
- SLM survey: Xiaomi 12S fastest, then Pixel 7 Pro, then MEIZU 18 Pro; MEIZU decode latency rose sharply over the first 10 tokens, attributed to thermal throttling. Same URL.
- SLM survey, Phi-1.5 on phones: Q4_K_M cut prefill latency about 50% on average and decode latency 17% to 75% versus other formats. Same URL.
- MobileAIBench, iPhone 14, 4-bit, HotpotQA: Phi-2 3B TTFT 2.32 s, 13.21 output tokens/s, RAM 4.33 GiB, battery drain 9.33%; TinyLlama 1B TTFT 1.60 s, 28.14 tokens/s, RAM 3.34 GiB. https://arxiv.org/html/2406.10290v1
- MobileAIBench, Llava-Phi-2 on iPhone 14: TTFT 66.47 s (VQA-v2, 10 samples), RAM 4.63 GiB; authors conclude LMMs "may not yet be suitable for mobile deployment". Same URL. (Paper also states "66 GiB" total RAM, likely a typo.)
- PowerInfer-2 (self-reported by the system's authors), OnePlus 12: TurboSparse-Mixtral-47B 11.68 tokens/s with 19GB, 2.13 tokens/s with 7GB; 0.257 J/token vs 0.672 for llama.cpp. https://arxiv.org/html/2406.06282v3
- llm.npu (self-reported), Redmi K70 Pro: over 1,000 tokens/s prefill on a billion-parameter model; 22.4x average prefill speedup, 30.7x average energy saving; up to 1.32x more memory than llama.cpp/TFLite (K60 Pro, 512-token prompt). https://arxiv.org/html/2407.05858v2
- Pocket LLM study, Llama 2 7B 4-bit: CPU memory about 3.8GB, GPU about 4.2GB; "more than about 4 GB of available RAM" suggested as the floor; Cortex-A76/A77 CPUs reach only 2-4 tokens/s decode. https://arxiv.org/html/2410.03613v5
- Pocket LLM study: Snapdragon 8 Gen 3 prime core frequency fell to nearly half by round 99 of sustained inference; a background app cut available RAM by several hundred MB and decode throughput by more than 10% at 8 threads; Mali-G78 and Kirin 985 devices frequently crashed under MLC LLM. Same URL.
- OnePlus 13R VLM study (single device, paper's figures conflict internally): LLaVA-1.5 7B on llama.cpp total 82.2 s per request in Table 2, die temperature 88-90 C, GPU 0% and NPU unused; MobileVLM-3B 22.8 s total, about 5.1GB. https://arxiv.org/html/2507.08505v2
- AI Benchmark 2018: test inputs sized so devices with at least 2GB RAM run every test; 1GB devices ran all models after a fresh restart; Android 8.1 NNAPI driver bug made convolutions about 2x slower. https://ar5iv.labs.arxiv.org/html/1810.01109
- Android Go minimum RAM: 512MB (Android 8.1-10), 1GB (11, 12), 2GB (13). https://developer.android.com/guide/topics/androidgo
- MLPerf Mobile: offline throughput up about 3x and latency down by as much as 12x within six months across the first two rounds. https://arxiv.org/abs/2012.02328 (abstract only)

DONE 2026-12-05 20:55:20 +05:00
