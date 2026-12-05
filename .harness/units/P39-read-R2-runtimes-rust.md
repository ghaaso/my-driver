# P39 read R2: runtimes and Rust crates (fetched 2026-12-05)

Quotes come from WebFetch answers (small-model extraction of each page), not raw page text.

### B1 ONNX Runtime Mobile tutorial — https://onnxruntime.ai/docs/tutorials/mobile/ — fetched yes
1. "Applications that run on Android also have support for NNAPI and XNNPACK" (execution providers section). The Android version is not stated.
2. Size table, version 1.18.0: "AAR | 24415212 | 7532309" (pre-built package vs custom build, bytes).
3. Same table: "jni/arm64-v8a/libonnxruntime.so, uncompressed | 16276832 | 3962832" and "jni/x86_64/... | 18222208 | 4240864". The page lists no armeabi-v7a row.
4. Condition of the custom build: "This custom build supports the operators needed to run a ResNet50 model." and "It requires the use of ORT format models (as it was built with `--minimal_build=extended`)."
5. "All targets have support for CPU and this is the default"; "If the model is quantized, start with the CPU Execution Provider."; "If the model is not quantized start with XNNPACK."; "If CPU/XNNPACK do not meet the application's performance results, then try NNAPI/CoreML."
6. NNAPI deprecation is not covered on this page. QNN is not mentioned in the body.

### B2 ONNX Runtime custom build — https://onnxruntime.ai/docs/build/custom.html — fetched yes
1. "To reduce the compiled binary size of ONNX Runtime, the operator kernels included in the build can be reduced". "These reduced size builds are called minimal builds".
2. `--minimal_build` is the basic form: no ONNX-format model support and no runtime optimizations. `--minimal_build extended` is the other form (paraphrase).
3. "Add `--include_ops_by_config <config file produced during model conversion> --skip_tests` to the build parameters."
4. `--disable_ml_ops` removes ML-specific types such as the Map type (paraphrase).
5. The MinSizeRel configuration "will produce the smallest binary size." The page gives no numeric sizes.
6. `--android_cpp_shared` gives a smaller libonnxruntime.so with shared libc++ instead of the default static libc++ (paraphrase). Android ABIs and API levels are not on this page.

### B3 ONNX Runtime QNN EP — https://onnxruntime.ai/docs/execution-providers/QNN-ExecutionProvider.html — fetched yes
1. "OnnxRuntime QNN Execution Provider can be used on Android and Windows devices with Qualcomm Snapdragon SOC's."
2. Tested: "built and tested with QNN 2.22.x and Qualcomm SC8280, SM8350, Snapdragon X SOC's on Android and Windows."
3. "The QNN HTP backend only supports quantized models." HTP is the default backend and offloads to the NPU. "The CPU backend is a reference implementation of QNN operators."
4. The GPU backend can run float models (paraphrase).
5. "QNN EP does not support models with dynamic shapes (e.g., a dynamic batch size)."
6. Quantization tooling is "currently only supported on x86_64 due to issues installing the `onnx` package on ARM64." No size figures; the page has no Android-specific setup beyond a build-instructions link.

### B4 NNAPI migration guide — https://developer.android.com/ndk/guides/neuralnetworks/migration-guide — fetched yes
1. "The Neural Networks API (NNAPI) is deprecated. It was introduced in Android 8.1 ... and deprecated in Android 15."
2. Stated reason: developers needed tools that "update frequently" (transformer and diffusion models).
3. Google developed "TensorFlow Lite in Play Services" (an updatable runtime) and "AICore" (GenAI foundation models such as Gemini Nano on device).
4. "To migrate from NNAPI, see the instructions for TensorFlow Lite in Google Play Services and optionally TFLite GPU delegate for hardware acceleration."

### B5 ExecuTorch Android — https://docs.pytorch.org/executorch/stable/using-executorch-android.html — fetched yes
1. "Comes with two ABI variants, arm64-v8a and x86_64." There is no armeabi-v7a.
2. "The AAR artifact contains the Java library for users to integrate with their Java/Kotlin application code." The AAR also holds the JNI .so. No AAR size is given.
3. Backends: XNNPACK (CPU), MediaTek NeuroPilot (NPU), Qualcomm AI Engine (NPU), Vulkan (GPU). "Start with XNNPACK (CPU backend) for maximum compatibility."
4. The AAR targets "both generic (image/audio processing) and LLM (LLaMA) use case." The term "multimodal" is not used.
5. Build from source: `scripts/build_android_library.sh`; the page names NDK r28c as the CI version. No minimum Android API is stated.

### B6 llama.cpp Android — https://github.com/ggml-org/llama.cpp/blob/master/docs/android.md — fetched yes
1. Two routes: import `examples/llama.android` into Android Studio, or build in Termux (no root).
2. Cross-compile flags: `-DANDROID_ABI=arm64-v8a`, `-DANDROID_PLATFORM=android-28`. Only arm64-v8a is shown.
3. "`GGML_NATIVE=OFF` is required for cross-compilation because the host CPU is not the Android target CPU". Also `-DGGML_OPENMP=OFF`, `-DGGML_LLAMAFILE=OFF` ("does not appear to support Android devices"), `-DLLAMA_OPENSSL=OFF`.
4. "Do not add a global `-march` flag unless you intentionally want to raise the baseline instruction set".
5. "This Android binding supports hardware acceleration up to `SME2` for Arm and `AMX` for x86-64 CPUs".
6. "Be sure to set `context-size` to a reasonable number (say, 4096) to start with"; "memory could spike and kill your terminal". GPU, OpenCL and Hexagon are not mentioned on this page.

### B8 MLC LLM Android — https://llm.mlc.ai/docs/deploy/android.html — fetched yes
1. Requirements: Rust (to cross-compile HF tokenizers), Android Studio with NDK and CMake (demo built with "NDK 27.0.11718014"), JDK >= 17.
2. "This app cannot be run in an emulator and thus a physical phone is required."
3. The page names only "arm64-v8a" in its build tree. The compiler example "aarch64-linux-android24-clang" implies API 24; no minimum is stated.
4. Build: `mlc_llm package` builds model and runtime libraries into `./dist/`, then the MLCChat project is built in Android Studio.
5. The page does not state the GPU backend (OpenCL or Vulkan), APK size or vision support.

### B9 pykeio/ort — https://github.com/pykeio/ort — fetched yes (ort.pyke.io/setup/linking and /backends: failed, HTTP 403)
1. "`ort` is primarily a wrapper for Microsoft's ONNX Runtime library, but offers support for other pure-Rust runtimes."
2. "Based on the now-inactive `onnxruntime-rs` crate."
3. API reference link: "2.0.0-rc.15" (release candidate). The ONNX Runtime badge shows v1.31.0. A "Migrating from v1.x to v2.0" guide is linked.
4. Android support, linking mode and prebuilt-binary download are not stated on the README. Linked pages: ort.pyke.io/, /backends, /perf/execution-providers, /migrating/v2.

### B10 sonos/tract — https://github.com/sonos/tract — fetched yes
1. "Sonos' neural-network inference engine." The tagline says "Tiny, no-nonsense, self-contained, Tensorflow and ONNX inference."
2. Formats: ONNX load-only; NNEF load and save (with tract-OPL extensions). "TensorFlow 2 is not directly supported — convert to ONNX first."
3. CPU support "x86, ARMv6/7/8, ARM SVE"; "Hand-rolled SIMD micro-kernels". Benchmarks cover Cortex-A7 to A55 boards. Android is not mentioned.
4. "rustc >= 1.91.0". Dual-licensed Apache 2.0 or MIT. Serialised models: "tract `0.x.y` should work with tract `0.x.z` where `z >= y`".
5. The README has no statement about pure Rust or `unsafe`.

### B11 huggingface/candle — https://github.com/huggingface/candle — fetched yes
1. "a minimalist ML framework for Rust with a focus on performance (including GPU support) and ease of use." Core goal: "make serverless inference possible."
2. Backends: "Optimized CPU backend with optional MKL support for x86 and Accelerate for macs", a CUDA backend, and "WASM support".
3. No Android or mobile statement; ARM appears only in a linker-error example.
4. Models listed include OCR "TrOCR, a transformer OCR model" and vision models (ViT, ResNet, MobileNetv4, FastViT, yolo-v8, SAM).
5. "Quantization support using the llama.cpp quantized types."
6. No maturity statement; dual Apache-2.0 / MIT.

### B12 litert crate — https://docs.rs/crate/litert/latest — fetched yes
1. "Safe, idiomatic Rust bindings to Google's LiteRT (TFLite) on-device ML runtime."
2. Version 0.2.1 dated 2026-04-18. The install snippet says `litert = "0.1"`. "docs.rs failed to build litert-0.2.1."
3. Android is not mentioned; the page points to the workspace README for "platform support, GPU acceleration examples."
4. Dependencies: `libloading ^0.8` and `litert-sys ^0.2.1`. The link mode and any prebuilt download are not described.
5. Feature flags are linked but not listed.

### B13 llama-cpp-2 crate — https://docs.rs/crate/llama-cpp-2/latest — fetched yes
1. "A wrapper around the llama-cpp library for rust." Version 0.1.161.
2. "This uses bindgen to build the bindings to llama.cpp." Bindgen requires clang.
3. Safety: the crate is not safe; the llama.cpp API can be misused to cause undefined behaviour. "Do not use this code for tasks where UB is not acceptable."
4. Android support, linking, build.rs behaviour and feature flags (vulkan, mtmd) are not described on this page.

## Questions raised
1. Is a custom ONNX Runtime minimal build available for armeabi-v7a, given that only arm64-v8a and x86_64 rows are shown?
2. What does the 1.18.0 custom-build size (about 7.5 MB AAR) become when the operator set comes from OCR models instead of ResNet50?
3. Does a model in ORT format need the `--minimal_build=extended` form, and does a minimal build still run the operators of recognition models?
4. Which Rust crates ship or fetch a prebuilt native library at build time, and can that be turned off for a cargo-ndk build?
5. Does ort (2.0.0-rc.15) document Android targets and static linking? Its README is silent.
6. With NNAPI deprecated in Android 15, what is the fallback path on Android 8.1 to 14 phones that have no NPU?
7. ExecuTorch ships no armeabi-v7a and llama.cpp and MLC show only arm64-v8a. How are 32-bit phones served?
8. Do tract's ARMv7 kernels run on Android, and which ONNX operators does it lack for vision-language models?

DONE 2026-12-05 21:01:23 +05:00
