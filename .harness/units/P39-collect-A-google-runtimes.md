# P39 collect A: Google on-device runtimes (LiteRT, MediaPipe, AI Edge)

## Tried

Searches (WebSearch, standard), all worked:
1. LiteRT CompiledModel API Android GPU NPU acceleration documentation - worked
2. LiteRT reduce binary size selective build Android - worked
3. LiteRT-LM on-device LLM Android Gemma - worked
4. Play for On-device AI AI packs deliver models after install - worked
5. LiteRT model optimization post-training quantization int8 float16 dynamic range - worked
6. MediaPipe Tasks vision text Android solutions guide - worked
7. LiteRT C++ API Android NDK CompiledModel native - worked
8. LiteRT NPU acceleration MediaTek Qualcomm engineering blog - worked

Fetches (WebFetch):
- https://developers.google.com/edge/litert/overview - worked
- https://developers.google.com/edge/litert/guide/reduce_binary_size - worked
- https://developer.android.com/google/play/on-device-ai - worked
- https://developers.google.com/edge/litert-lm/overview - worked
- https://developers.google.com/edge/litert/android/compiled_model_cpp - worked
- https://developers.google.com/edge/litert/models/post_training_quantization - worked
- https://developers.google.com/edge/litert/next/npu - worked
- https://developers.google.com/edge/mediapipe/solutions/tasks - worked
Not fetched (snippet only): the blog posts, MediaPipe setup guide, LiteRT Android page, MediaPipe LLM Inference page, MediaTek and Qualcomm pages.

## Resources

| # | Title (publisher) | URL | Kind | What it covers | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | LiteRT overview (Google AI Edge) | https://developers.google.com/edge/litert/overview | official docs | On-device inference engine; CompiledModel API recommended over Interpreter; XNNPACK CPU, GPU, NPU (Exynos, Tensor, MediaTek, Qualcomm); Android API 24+; C++ path | wider (general on-device ML on many platforms) | yes |
| 2 | Reduce LiteRT binary size (Google AI Edge) | https://developers.google.com/edge/litert/guide/reduce_binary_size | official docs | Selective build skipping unused ops; AAR size table; ABI subsetting | wider (general runtime size control) | yes |
| 3 | Play for On-device AI (beta) (Android developers) | https://developer.android.com/google/play/on-device-ai | official docs | AI packs: install-time, fast-follow, on-demand; device targeting by RAM/SoC; limits | wider (any model delivery) | yes |
| 4 | LiteRT-LM overview (Google AI Edge) | https://developers.google.com/edge/litert-lm/overview | official docs | LLM framework; C++ and Kotlin stable; model size table (Gemma 4 E2B 2583 MB etc.) | wider (general on-device LLMs) | yes |
| 5 | LiteRT CompiledModel C++ API in Google Play services | https://developers.google.com/edge/litert/android/compiled_model_cpp | official docs | Native C++ use via Prefab/CMake; runtime not bundled in APK; CPU/GPU | wider (NDK use of general runtime) | yes |
| 6 | Post-training quantization (Google AI Edge) | https://developers.google.com/edge/litert/models/post_training_quantization | official docs | Dynamic range, full integer, float16; QAT pointer | wider (general model optimization) | yes |
| 7 | LiteRT NPU acceleration (Google AI Edge) | https://developers.google.com/edge/litert/next/npu | official docs | NPU vendors, AOT vs on-device compile, Play delivery of NPU libs, fallback | wider | yes |
| 8 | MediaPipe Tasks (Google AI Edge) | https://developers.google.com/edge/mediapipe/solutions/tasks | official docs | Task domains (vision, text, audio...), Android/Kotlin; no OCR task mentioned | wider (general task library) | yes |
| 9 | LiteRT Android runtime APIs page | https://developers.google.com/edge/litert/android | official docs | Android APIs, Gradle deps (litert 2.3.0, litert-gpu), version table | wider | snippet only |
| 10 | Blazing fast on-device GenAI with LiteRT-LM (Google Developers Blog) | https://developers.googleblog.com/en/blazing-fast-on-device-genai-with-litert-lm/ | engineering write-up | LiteRT-LM speed (about 52 tok/s GPU Gemma 4 E2B per search summary) | wider | snippet only |
| 11 | Unlocking Peak Performance on Qualcomm NPU with LiteRT (Google Developers Blog, Nov 24 2025 per snippet) | https://developers.googleblog.com/unlocking-peak-performance-on-qualcomm-npu-with-litert/ | engineering write-up | Qualcomm QNN accelerator; speedups vs CPU/GPU | wider | snippet only |
| 12 | MediaTek NPU and LiteRT (Google Developers Blog, Dec 8 2025 per snippet) | https://developers.googleblog.com/mediatek-npu-and-litert-powering-the-next-generation-of-on-device-ai/ | engineering write-up | NeuroPilot accelerator via CompiledModel | wider | snippet only |
| 13 | MediaPipe Android setup guide | https://developers.google.com/edge/mediapipe/solutions/setup_android | official docs | tasks-vision/tasks-text Gradle deps, SDK 24+, assets dir, useGpu | wider | snippet only |

All are wider than the case (general on-device ML on Android). None is receipt-specific; no Google page found describes an OCR task (MediaPipe tasks page does not mention OCR).

## Facts seen

- LiteRT CompiledModel is "the recommended choice"; Interpreter kept for backward compatibility; auto fallback when an op is unsupported. https://developers.google.com/edge/litert/overview
- CPU backend is XNNPACK; GPU via OpenGL/OpenCL on Android; NPU on Exynos, Tensor, MediaTek, Qualcomm. Same URL.
- Minimum Android API 24+; NDK r26a+ recommended for C++. Same URL.
- Selective build is "experimental and available since version 2.4"; example AARs: 296,635 B (armeabi-v7a) and 382,892 B (arm64-v8a) for MobileNet 1.0 224 float; with Select TF ops AAR adds 1.7-2.3 MB. https://developers.google.com/edge/litert/guide/reduce_binary_size
- Default selective-build AAR is fat (x86, x86_64, arm64-v8a, armeabi-v7a); subset the ABIs to cut size. Same URL.
- C++ route via Play services: needs C++20, CMake 3.20+; "without bundling the LiteRT runtime in your APK"; GPU needs init option; NPU in Play services "coming soon". https://developers.google.com/edge/litert/android/compiled_model_cpp
- Standalone C++ route: Maven com.google.ai.edge.litert:litert:2.3.0 (+ litert-gpu), CompiledModel::Create(env, model, HwAccelerators::kCpu) (snippet). Same page search result.
- NPU: API level 31+ required, arm64-v8a only; AOT models ship as Play AI packs; NPU runtime libs via Play Feature Delivery (Maven from 2.3.0); Tensor is AOT only; CPU/GPU fallback. https://developers.google.com/edge/litert/next/npu
- Quantization: dynamic range 4x smaller, 2x-3x speedup, CPU, no calibration data; full integer 4x smaller, needs ~100-500 calibration samples; float16 2x smaller, GPU; QAT needs training changes. https://developers.google.com/edge/litert/models/post_training_quantization
- Newer LiteRT Quantizer migration recipes dynamic_wi8_afp32 / static_wi8_ai8 (snippet): https://developers.google.com/edge/litert/quantization/tflq_to_litertq_migration
- AI packs: up to 1.5 GB each, 4 GB cumulative app size; AGP 8.8+; only models, no Java/Kotlin/native libs (those go in feature modules); fast-follow/on-demand stored in app internal storage; downloads over 200 MB wait for Wi-Fi or consent. https://developer.android.com/google/play/on-device-ai
- AI pack device targeting by SoC, device model, RAM, system features (AGP 8.10+); non-targeted devices always get the default variant. Same URL.
- Play AI Delivery Library version seen: ai-delivery:0.1.1-alpha01; page title says beta. Same URL.
- LiteRT-LM: C++ and Kotlin APIs Stable; chat models listed: Gemma4-E2B 2583 MB, Gemma3-1B 1005 MB, Qwen3-0.6B 586 MB, FunctionGemma 289 MB; page states no minimum hardware requirement; vision/audio support named only for embedding models. https://developers.google.com/edge/litert-lm/overview
- MediaPipe Tasks page lists no OCR/document task and no LiteRT deprecation notice; tasks-vision/tasks-text Gradle libs and GPU via useGpu are snippet only. https://developers.google.com/edge/mediapipe/solutions/tasks
- Version numbers differ across localized doc copies (LiteRT 2.3.0 vs 2.3.2 in snippets); verify before pinning (snippet).

DONE 2026-12-05 20:53:38 +05:00
