# P39 R3 measurements (read; web fetched this run; the last 8-35 K characters of C1, C2, C5, C6, C9 pages were not read)

### C1 MELTing Point â€” https://arxiv.org/html/2403.12844 â€” fetched yes
1. Devices (Table 1): Galaxy S23 Snapdragon 8 Gen 2 8GB (high); Pixel 6a Tensor 8GB (mid); iPhone 14 Pro 6GB; iPhone SE A15 4GB; Jetson Orin AGX 64GB, Orin Nano 8GB. Models 1.1B-13B (TinyLlama, Zephyr-3B, Mistral-7B, Gemma 2B/7B, Llama-2 7B/13B); runtimes MLC-LLM (Android GPU), llama.cpp (Android CPU, GPU). Pixel 6a and iPhone SE results are not discussed in the body.
2. Sec 5.1: "the gains from running on GPU were minimal" (llama.cpp, Android); footnote 8: TinyLlama-1.1B 4-bit on S23 about 13.61 tok/s CPU vs 13.22 tok/s GPU.
3. Sec 5.2.2: "MLC-LLM generally offered higher performance to llama.cpp, but at the cost of model portability"; "4-bit quantized models performed better than their 3-bit variants"; "much higher prefill vs. generation throughput".
4. Sec 5.2.3: "out-of-memory errors (OOM), which killed the application at arbitrary times"; Sec 5.2.2 "especially on phones with smaller RAM sizes"; model loading on Zephyr-3B: "the device often becomes unresponsive". Fig 5: missing bars = OOM or too long runtime.
5. Sec 5.2.2 energy (Zephyr-3B, S23 and iPhone 14 Pro, MLCChat/LLMFarm): "11.54, 10.43, 2.42 mWh (normalized per token: 0.21, 0.20, 0.16 mWh/token)"; "each device could run 542.78, 490.05 and 590.93 prompts until its battery is depleted"; "the CPU execution of llama.cpp offered overall lower energy efficiency".
6. Sec 5.2.3 thermal (iPhone 14 Pro, Zephyr-3B): temperature "reaching 47.9Â°C"; "performance dropping with two bumps happening on the 20th and 32nd prompts"; causes named: "DVFS, thermal throttling".
7. Sec 5.4: "lower bitwidth means higher error rate"; "no single quantization scheme that performed uniformly better across the board".

### C2 Small Language Models: Survey, Measurements, Insights â€” https://arxiv.org/html/2409.15790 â€” fetched yes
1. Table 3 devices: Jetson Orin NX 16GB; Xiaomi 12S (Snapdragon 8Gen1+, 12G); Pixel 7 Pro (Tensor G2, 12G); MEIZU 18 Pro (Snapdragon 888, 8G). Sec 4: "20 models"; "4-bit quantization to all models"; "smartphones were performed using its CPU".
2. Sec 4.2.2 (Qwen1.5-1.8B): "Xiaomi 12S performed the best ... lowest latency"; "MEIZU 18 Pro had the highest latency due to its older Snapdragon 888 chip and lower memory configuration." Bloom-1B1 prefill, single token: "Jetson is approximately 10 to 20 times faster than the Meizu 18 Pro."
3. Sec 4.2.1 quantization (Fig 9): short prompts "quantization can reduce latency by at least 25%"; near prompt length 50, "Q6_K and Q3_K ... nearly identical to, or even exceeds, that of the unquantized FP16"; "Q4_K_M ... reducing latency by an average of 50%"; decode "up to 75% and no less than 17%".
4. Sec 4.1.2: "memory footprint range from 275MB to 2456MB" for 0.1B-3B models; Sec 4.3.2: compute buffer Bloom-560M 492MB, Bloom-1B1 496MB.
5. Sec 4.4.1 (mllm-NPU, cited work): "up to 22.4x faster prefill speed, 30.7x energy savings".
6. Quantization accuracy loss: not reported in the pages read. Absolute latency values are in figures, not text.

### C3 MobileAIBench â€” https://arxiv.org/html/2406.10290 â€” fetched yes
1. Sec 4.3: "All experiments are evaluated on the same iPhone 14 device"; the page text says "total RAM of 66 GiB" (looks a typo; iPhone 14 is about 6 GB). Sec 5: "we have not conducted a comprehensive comparison across different hardware". No Android device.
2. Sec 4.1.2 (VQA): "accuracy remains consistent across different quantization levels until 3-bit quantization", then "most models experience a significant performance drop". Table 2: Llava-v1.5-7B 4bit 4.14 GB; 3bit 3.33 GB, scores 0.148/0.050/0.016/0.083/0.360/0.131 (4bit: 0.750/0.590/0.536/0.414/0.622/0.583). Moondream2 (1B) 16bit 3.49 GB, 3bit 1.46 GB: "surprisingly robust to quantization, even at the 3-bit level."
3. Sec 4.3 (LMMs): "The average TTFT exceeds 60 seconds for both tasks, and the ITPS is lower than 5"; "current LMMs may not yet be suitable for mobile deployment"; "The RAM usage keeps nearly constant after loading the model".
4. Sec 4.3: "even running the 4-bit quantized TinyLlama model (1B) on-device takes more than" (about half of RAM per the paper; text cut off in extraction). "Battery Drain Rate (BDR) increases with both model size and the number of output tokens"; "CPU utilization is not related to model sizes".
5. Table 4 (HotpotQA) rows: Phi2 3B "2.32 94.04 1.78 13.21 5.02 63.89 4.33 9.33"; Gemma 2B "2.86 133.35 3.52 13.65 11.62 85.3 4.25 10.22" (column headers not captured by the fetch; CPU 63.89%, BDR 9.33% for Phi2 per fetch).
6. App. A.4.2: "3-bit quantization does not result in faster performance compared to the original model"; Table 9 Mobile-VLM-1.7B about 1.9-2.05 vs Llava-v1.5-7B about 11.3-12.7 (units not captured).

### C5 Fast On-device LLM Inference with NPUs (llm.npu) â€” https://arxiv.org/html/2407.05858 â€” fetched yes
1. Sec 4.1 devices: "Redmi K70 Pro (Snapdragon 8gen3, 24GB memory) and Redmi K60 Pro (Snapdragon 8gen2, 16GB memory)". Models Qwen1.5-1.8B, Gemma-2B, Phi2-2.7B, LLaMA2-Chat-7B, Mistral-7B. Flagship phones only.
2. Sec 4.2 (self-reported, 1024-token prompt, K70 Pro): "llm.npu can reduce prefill latency by 18.17-38.4x, 7.3x, 32.5-43.6x, and 1.27-2.34x" vs llama.cpp-CPU, MNN-CPU, MLC-GPU, TFLite-GPU.
3. Sec 4.2 (self-reported, K60 Pro): energy "35.63-59.52x, 35.21-59.25x, and 1.85-4.32x" lower vs llama.cpp-CPU, MLC-GPU, TFLite-GPU.
4. Table 3 (Sec 2.2): "INT8 MatMul on mobile NPUs achieved a 4.5-5.8x speedup compared to CPU INT8 and a 1.8-3.5x improvement over GPU FP16"; "FP16 MatMul on the mobile NPU resulted in performance up to 159x slower than CPU INT8."
5. Sec 4.5 (self-reported, K60 Pro, 512-token prompt): "llm.npu consumes up to 1.32x more memory than llama.cpp and TFLite."
6. Sec 4.4 (self-reported): "on average, only 1% less accurate than FP16"; Table 6 LAMBADA average degradation: SQ -14.9%, K-Quant -31.3%, Ours -1.2%.

### C6 AI Benchmark: Deep Neural Networks on Android Smartphones â€” https://arxiv.org/html/1810.01109 â€” fetched yes
1. Sec 4.2: image sizes chosen "so that all devices with at least 2GB of RAM and the majority of devices with 1GB of RAM should have enough memory"; Test 9 runs "images of increasing resolution ... until the device runs out of memory".
2. Sec 5.1: max processable resolution "growing linearly with the amount of total (free) RAM"; "due to a bug in NNAPI this does not hold true for devices with Android 8.1+". Sec 5.2: RAM use with NNAPI up to 2x higher in image-to-image tests. Table 2 Test 9 (100 px units): 1GB devices 2-3; 8GB OnePlus 6 scored 5 vs 6GB P20 Pro 6.
3. Sec 5.1: "the quantized MobileNet CNN ... requires about 3-4 times less RAM than the same float model". Sec 4.1: quantization "leads to an accuracy drop to 69.7%, the speed is simultaneously more than doubled".
4. Sec 5.2 (2018 hardware, Android 4.1-9.0): quantized MobileNet "under 25ms on the Hexagon DSP" vs CPU 60-65ms; Mali-G72 GPU "2-5 times acceleration compared to its CPU"; Samsung: "neither of Samsung's SoCs can provide any acceleration for third-party AI apps"; Huawei NPU "lack of acceleration support for quantized models".
5. Sec 2.7: "NNAPI is available on all devices running Android 8.1 (API level 27) or higher"; otherwise CPU; Sec 5.2: Android 8.1 default NNAPI drivers bug made convolutions "twice as slow".

### C9 Understanding LLMs in Your Pockets â€” https://arxiv.org/html/2410.03613v5 â€” fetched yes
1. Sec III-A Table I: Xiaomi 14 Pro Snapdragon 8 Gen3 12GB avail/16GB; Vivo Pad3 Pro Dimensity 9300 10/16GB; Huawei Matepad 12.6 Pro Kirin 9000E 8.5/12GB; Huawei Nova7 Kirin 985 4/8GB; iPad Pro M1 5.5/8GB. Text says "11B to 77B" (fetch rendering garble; probably 1.1B-7.7B). Default model Llama2-7B 4-bit.
2. Q1 response: "Apple M1 reaches about 10 tokens/s, non-iOS devices with Armv8-A CPUs (e.g., Cortex-A76 and A77) only achieve 2-4 tokens/s." Table V Vivo Pad3 Pro CPU 8 threads: prefill 9.80, decode 7.09 tok/s; Xiaomi Pad GPU 6 threads: prefill 46.03, decode 7.33 tok/s.
3. Sec IV-A1/A2: memory "around 3.8GB" (CPU) and "around 4.2GB" (GPU) for Llama2-7B 4-bit; Implication 1 "no more than 4GB". "iOS imposes strict per-app memory limits, lower-tier Apple devices cannot feasibly host our target LLM." "Huawei MatePad 11 Pro and Huawei Nova 7 exhibit frequent crashes when running MLC LLM."
4. Sec IV-A2: "For the two Mali GPUs, both prefill and decode speeds are slower than on the CPUs"; GPU "speedup is limited in the memory-bound decode stage". NPUs not measured.
5. Sec V-C: instruction acceleration "speeds up prefill by 2.19x while reducing energy consumption by 63.82%"; GPU "accelerating prefill by 7.81x and cutting energy consumption by 87.79%" (Xiaomi Pad 6 Pro, 6 threads). Q1: "approximately 20 mAh per round" (source digits garbled).
6. Sec IV-C thermal: "battery temperature rose from 28Â°C to 47Â°C over five inference runs ... severe thermal throttling, forcing the prime core to operate at an extremely low frequency."
7. Sec IV-D: "4-bit quantization strikes the optimal balance" for prefill and decode speed.

### C10 Efficient Deployment of VLMs on Mobile Devices: OnePlus 13R â€” https://arxiv.org/html/2507.08505v2 â€” fetched yes
1. Sec 3.3: OnePlus 13R, Android 15, "Snapdragon 8 Gen 2", "12 GB of LPDDR5X". No quantization level reported on the page. Frameworks llama.cpp, mllm, MLC-Imp. All self-reported.
2. Table 2 (ms; one run each): LLaVA-1.5 7B llama.cpp: load 3209.1, image encoding 2399.0, image decoding 63724.0, prompt eval 70391.4, token gen 11085.8, total 82194.9. mllm: image encoding 38.5, prompt eval 78901.5, token gen 90249.0, total 173668.7. MobileVLM-3B llama.cpp: image enc 3053.0, image decoding 9989.0, prompt eval 15300.2, total 22799.1. Imp-v1.5-3B MLC-Imp: image enc 18000.0, prompt eval 2000.0, total 25000.0.
3. Decode: llama.cpp "11.8 seconds for 69 tokens (171.7 ms/token)"; mllm "94 seconds for 51 tokens", 1,860 ms/token. TTFT not reported.
4. "both llama.cpp and mllm demonstrated fully CPU-bound workloads without GPU/NPU use"; MLC-Imp used the GPU; NPU unused in all runs.
5. Energy/thermal: "CPU-only LLaVA stacks were notably hotter and more power-intensive (10-12 W, 90-95Â°C)"; MLC-Imp about 1.3 W, 60Â°C. Memory: about 55% of a "16 GB pool" (llama.cpp LLaVA), 40% (mllm), 32% (about 5.1 GB, MobileVLM).
6. Internal inconsistencies found by the fetch (verify before use): chipset Gen 2 (3.3) vs Gen 3 (5.3, conclusion); RAM 12 GB vs 16 GB pool; "four" frameworks but three named; llama.cpp LLaVA total 82.2 s (table) vs "over 101 seconds" (4.2) vs components summing about 150.8 s; image encoding 2.4 s (table) vs 3.1 s (4.2) vs "~200 ms" (4.3); prompt eval 70.4 s vs 89 s vs 80 s; mllm "roughly 2x slower" vs table 1.1x; mllm uses less memory but text blames "larger in-memory KV cache"; MobileVLM CPU-only (4.3) vs "GPU-offloaded" (4.4); MobileVLM total 22.8 s vs 21 s vs about 35 s; MLC-Imp 25 s "higher" than MobileVLM 21 s (4.2) vs "matched" (conclusion); battery "eight hours" vs "almost two days" not derived.

### C13 Android (Go edition) â€” https://developer.android.com/guide/topics/androidgo â€” fetched yes
1. "Min RAM": Android 8.1, 9, 10: "512MB"; Android 11, 12: "1GB"; Android 13: "2GB".
2. "Any app built for the main Android platform can technically run on Go. However, be mindful that there are significant built-in performance, network, and battery limitations."
3. "a kernel that understands app priority, Android (Go edition) reclaims program memory without impacting the end-user experience" (documentation claim, no figure).
4. Disabled by default: picture-in-picture, system alert window permission, split-screen, live wallpapers, multi-display, launcher shortcuts, reduced max image size in remote views, VR mode; "not a comprehensive list". No app-size or storage figure on this page.

## Questions raised
1. C1 and C9 show 8 GB phones OOM-killing or crashing on 3B-7B models; what is the largest model that fits in 2 GB or 4 GB devices with a safe margin?
2. Which of these papers measured any device in the 2-4 GB tier (only C1 iPhone SE 4GB and C6 1GB devices on 2018 CNNs)?
3. C3 and C10 show image-encoding and prompt stages dominating VLM time; what is the cost per receipt-size image on a mid-range CPU?
4. C1 found GPU gains minimal on Android llama.cpp and C9 found Mali GPUs slower than CPU; is GPU worth using on low-end SoCs?
5. C5 NPU results are flagship-only (8 Gen 2/3); does any NPU path exist on low-tier Android?
6. How long can a phone run inference before thermal throttling (C1 47.9Â°C, C9 47Â°C after five runs) when location services also run?
7. Does 4-bit quantization harm OCR or exact-digit extraction, given C3 reports accuracy drops only at 3-bit on VQA and C2 reports no quantization accuracy?
8. What does the 2 GB Android 13 Go floor leave free for an app after the OS and location service?

DONE 2026-12-05 21:02:18 +05:00
