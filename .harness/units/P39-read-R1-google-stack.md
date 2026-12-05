# P39-R1 Google on-device ML docs (read; quotes via WebFetch's small model, so wording is as returned, not re-verified)

### A1 LiteRT overview — https://developers.google.com/edge/litert/overview — fetched yes
1. "Min SDK 24+ (Android 7.0+)" (prerequisites table, Android Kotlin/C++). ABIs not listed; runtime/library sizes not given.
2. "the `CompiledModel` API handles delegate setup and falls back automatically when an op is unsupported." (accelerators)
3. Accelerator table CPU row: "CPU | XNNPACK ..." ; NPU row: "Samsung Exynos Google Tensor MediaTek Qualcomm".
4. C++: "CMake 3.19+ C++17 compiler (GCC 10+, Clang 12+, MSVC 2019+)"; "Link prebuilt LiteRT C++ SDK" (via `litert_cc_api`). (Contrast A5: C++20, CMake 3.20.)
5. Bundled vs Play services: page does not say.
6. "LiteRT Quantizer quantizes converted LiteRT models." Pre-trained catalog Vision row: "Segmentation, Classification, Detection". OCR/documents not mentioned. No beta/experimental labels (a "litert-cli-nightly" package is listed).

### A2 Reduce binary size — https://developers.google.com/edge/litert/guide/reduce_binary_size — fetched yes
1. "Selective builds skip unused operations in your model set and produce a compact library" (intro). Applies to three libs: built-in ops, custom ops, Select TensorFlow ops.
2. Size table (page gives no library versions): armeabi-v7a, Mobilenet_1.0_224: "tensorflow-lite.aar (296,635 bytes)"; arm64-v8a, same model: "tensorflow-lite.aar (382,892 bytes)".
3. arm64-v8a, SPICE: "tensorflow-lite-select-tf-ops.aar (2,298,630 bytes)"; armeabi-v7a, i3d-kinetics-400: tensorflow-lite.aar 240,085 bytes + select-tf-ops.aar 1,708,597 bytes. (These are selective-build sizes per model.)
4. "--target_archs=x86,x86_64,arm64-v8a,armeabi-v7a"; "this builds a "fat" AAR with several different architectures".
5. C/C++: "bazel build -c opt --cxxopt=--std=c++17"; C API shared library "as define in `c_api.h`". Min Android API not stated.
6. "This feature is currently experimental and available since version 2.4 and may change." and "This target is not yet finalized, and the exact set of exported (C/C++) APIs is subject to change."

### A3 Play for On-device AI — https://developer.android.com/google/play/on-device-ai — fetched yes
1. Modes: install-time ("installed as an APK"), fast-follow ("automatically in the background after your app has been installed"), on-demand ("request the model at runtime"); the latter two download to app internal storage.
2. "Individual AI packs can be up to 1.5GB, based on their compressed download sizes. The maximum cumulative app size of any version of your app generated from your app bundle is 4GB."
3. "AI packs only contain models. Java, Kotlin, and native libraries are not allowed." Code/native libs go in base or feature modules.
4. "If the download is larger than 200 MB and the user is not on Wi-Fi, the download does not start until the user explicitly gives their consent" (state WAITING_FOR_WIFI).
5. Device targeting: SoC, device model, RAM, system features; "A device group is composed of up to 5 device selectors"; max 10000 device_ids and 100 features per group; "It's not possible to prevent any variant of your AI pack being delivered to certain devices. Non-targeted devices will always receive the default variant." Requires AGP >= 8.8 (packs), >= 8.10.0 (targeting, flag `android.experimental.enableDeviceTargetingConfigApi=true`).
6. Status: Play AI Delivery Library dependency "com.google.android.play:ai-delivery:0.1.1-alpha01" (alpha). "You can use LiteRT and MediaPipe with AI packs." Local testing: fast-follow behaves as on-demand when sideloaded; bundletool 1.18.0+.

### A4 LiteRT-LM overview — https://developers.google.com/edge/litert-lm/overview — fetched yes
1. Platforms: "Run on Android, iOS, Web, Desktop, and IoT"; NPU listed for Android and Windows; GPU not on IoT. Min API and ABIs not stated; no minimum RAM stated.
2. Model sizes (MB, Supported Models table): Gemma4-E2B 2583, Gemma4-E4B 3654, Gemma-3n-E2B 2965, Gemma3-1B 1005, FunctionGemma 289, phi-4-mini 3906, Qwen2.5-1.5B 1598, Qwen3-0.6B 586, Qwen2.5-0.5B 521.
3. EmbeddingGemma 2 sizes: "485 MB (740M Omnimodal), 388 MB (440M Text-Vision), 165 MB (270M Text)".
4. Memory: "Peak CPU Memory (MB)" for Gemma-4-E2B on Android S26 Ultra: 1733 MB (CPU), 676 MB (GPU).
5. Gemma-4-E2B, Android S26 Ultra GPU: prefill 3808 tk/s, decode 52 tk/s, first token 0.3 s; Raspberry Pi 5 16GB CPU: prefill 133, decode 8 tk/s. EmbeddingGemma 2 on Pixel 11 Pro TPU: 8.3 ms text, 49 ms text+vision.
6. "Multi-Modality: Build with LLMs and embedding models that have vision and audio support." OCR not mentioned. C++ API: "Stable"; CLI/Python/Kotlin/C++ Stable; Swift and JS "Early Preview".

### A5 CompiledModel C++ (Android) — https://developers.google.com/edge/litert/android/compiled_model_cpp — fetched yes
1. Runs via Play services: "without bundling the LiteRT runtime in your APK"; dependency `com.google.android.gms:play-services-litert:17.0.0`; links `litert_gms_cc_api`.
2. "The LiteRT C++ SDK requires C++20." CMake 3.20+; Prefab enabled; FlatBuffers and Abseil.
3. CPU "Supported by default"; GPU "Supported on devices with a compatible GPU" (ML Drift), enabled at init; NPU in Play services "coming soon" (available in standalone LiteRT).
4. Fallback: `kGpu | kCpu` to "automatically fall back to CPU if GPU acceleration is unavailable on the device".
5. "Model compilation is expensive"; create environment/compiled model/buffers once and reuse. No sizes, min API or ABIs stated; no beta label.

### A6 Post-training quantization — https://developers.google.com/edge/litert/models/post_training_quantization — fetched yes
1. "Dynamic range quantization | 4x smaller, 2x-3x speedup | CPU"; no calibration dataset needed.
2. "Full integer quantization | 4x smaller, 3x+ speedup | CPU, Edge TPU, Microcontrollers"; needs representative dataset, "around ~100-500 samples".
3. "Float16 quantization | 2x smaller, GPU acceleration | CPU, GPU"; "does not reduce latency as much as a quantization to fixed point math."
4. No models named for these figures; no numeric accuracy figures. Weight quantization may lose accuracy "particularly for smaller networks".

### A7 LiteRT NPU — https://developers.google.com/edge/litert/next/npu — fetched yes
1. Vendors: Google Tensor, Qualcomm AI Engine Direct, MediaTek NeuroPilot, Intel OpenVino, Samsung Exynos AI LiteCore. Tensor is AOT-only; others AOT and on-device compilation. Samsung has no prebuilt runtime module.
2. "API level 31+ is required for NPU support."
3. AOT "best suited for large, complex models where the target SoC is known"; on-device "ideal for platform-agnostic model distribution of small models."
4. Delivery: AOT-compiled models exported into an AI Pack on Play; runtime libraries via Play Feature Delivery; on-device path ships the .tflite in assets.
5. Fallback: "provides a robust, built-in fallback mechanism" to CPU/GPU; AOT unsupported subgraphs run on CPU or GPU.
6. Google Tensor labeled Beta; "Google Tensor SDK doesn't yet support on-device (JIT) compilation." Init table (sample devices unnamed): torchvision_resnet152 7465 ms -> 198 ms, 1525 MB -> 355 MB (compile -> cached) on sample device 1.

### A8 MediaPipe tasks — https://developers.google.com/edge/mediapipe/solutions/tasks — fetched yes
1. Five domains: Vision, Text, Audio, Retrieval, Decision; individual tasks not listed on the page.
2. "hardware-accelerated execution across Web, Android, iOS, Python, and Flutter"; Android packages e.g. `tasks-vision`.
3. No OCR/document statements; no LLM inference task named (mentions ".litertlm checkpoint"); no beta/deprecation labels.

## Questions raised
1. A1 says C++17/CMake 3.19 and A5 says C++20/CMake 3.20: which toolchain applies to a NDK-linked Rust core?
2. A1/A5 give no ABI list; which ABIs do the prebuilt C++ SDK and the Play-services runtime ship?
3. A5's Play-services runtime is not bundled: does it need Play services on every target phone, and what is the offline/first-use behaviour?
4. A3: AI packs cannot hold native libraries; where would a bundled LiteRT .so sit relative to a 40 MB base budget?
5. A2 sizes are for a selective build of listed models: what size does the full runtime have?
6. A3: non-targeted devices always get the default variant; can the default be empty for low-RAM phones?
7. A7: NPU needs API 31+ and SoC-specific AOT; what applies to low-end phones without those NPUs?
8. A4/A8: neither page names an OCR or document model; what do the model catalogs list for text recognition?

DONE 2026-12-05 21:01:41 +05:00
