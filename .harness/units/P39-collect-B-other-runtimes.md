# P39 collect B: other on-device runtimes and Rust bindings

## Tried
Searches (WebSearch standard), all worked:
1. ONNX Runtime mobile reduced operator build binary size Android execution providers
2. ExecuTorch Android backends XNNPACK Vulkan Qualcomm MediaTek runtime size
3. llama.cpp Android build ARM GGUF quantization Vulkan OpenCL
4. Android Neural Networks API NNAPI deprecated migrate LiteRT
5. Rust ort crate ONNX Runtime bindings Android
6. MLC LLM Android deployment documentation
7. tract candle burn Rust inference crate Android ONNX embedded
8. LiteRT Rust bindings crate tflite Android
9. llama-cpp-2 Rust bindings crate llama.cpp
10. ONNX Runtime QNN execution provider Qualcomm Android

Fetched, all worked: onnxruntime.ai/docs/tutorials/mobile/ ; developer.android.com/ndk/guides/neuralnetworks/migration-guide ; docs.pytorch.org/executorch/stable/using-executorch-android.html ; github.com/ggml-org/llama.cpp/blob/master/docs/android.md ; github.com/pykeio/ort ; llm.mlc.ai/docs/deploy/android.html ; onnxruntime.ai/docs/execution-providers/QNN-ExecutionProvider.html ; onnxruntime.ai/docs/build/custom.html ; docs.rs/crate/litert/latest ; docs.rs/crate/llama-cpp-2/latest ; github.com/sonos/tract ; github.com/huggingface/candle. Failed/refused: none.

## Resources
| # | Title (publisher) | URL | Kind | What it covers | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | ONNX Runtime: Mobile tutorial (Microsoft) | https://onnxruntime.ai/docs/tutorials/mobile/ | official doc | Android packages, EPs (CPU/XNNPACK/NNAPI), ORT format, custom-build size table (ORT 1.18.0) | wider: general mobile inference | yes |
| 2 | ONNX Runtime: Build custom package (Microsoft) | https://onnxruntime.ai/docs/build/custom.html | official doc | reduced-operator build, --include_ops_by_config, minimal build levels, MinSizeRel | wider | yes |
| 3 | ONNX Runtime: QNN Execution Provider (Microsoft) | https://onnxruntime.ai/docs/execution-providers/QNN-ExecutionProvider.html | official doc | Qualcomm NPU/GPU backends on Android, quantization requirements | wider | yes |
| 4 | NNAPI Migration Guide (Android Developers) | https://developer.android.com/ndk/guides/neuralnetworks/migration-guide | official doc | NNAPI deprecated in Android 15, migration path | wider | yes |
| 5 | Using ExecuTorch on Android (PyTorch) | https://docs.pytorch.org/executorch/stable/using-executorch-android.html | official doc | Android backends XNNPACK/MediaTek/Qualcomm/Vulkan, AAR flavors, LLaMa custom ops | wider | yes |
| 6 | llama.cpp docs/android.md (ggml-org) | https://github.com/ggml-org/llama.cpp/blob/master/docs/android.md | repo doc | Android Studio binding, Termux, NDK cross-build, SME2 | wider: LLM inference | yes |
| 7 | llama.cpp for OpenCL (mirror of docs/backend/OPENCL.md) | https://sources.debian.org/src/llama.cpp/8064%2Bdfsg-1/docs/backend/OPENCL.md | repo doc mirror | Adreno OpenCL backend, Q4_0 tuning | wider | snippet only |
| 8 | MLC LLM: Android SDK (MLC) | https://llm.mlc.ai/docs/deploy/android.html | official doc | build steps, NDK, MLCChat app, physical phone required | wider | yes |
| 9 | ort crate (pykeio) | https://github.com/pykeio/ort | repo README | Rust wrapper of ONNX Runtime; 2.0 rc | wider | yes |
| 10 | tract (Sonos) | https://github.com/sonos/tract | repo README | pure-Rust ONNX/NNEF inference, ARM CPU | wider | yes |
| 11 | candle (Hugging Face) | https://github.com/huggingface/candle | repo README | Rust ML framework, llama.cpp quantized types | wider | yes |
| 12 | litert crate (docs.rs) | https://docs.rs/crate/litert/latest | crate doc | Rust bindings to LiteRT, v0.2.1 | wider | yes |
| 13 | llama-cpp-2 crate (docs.rs) | https://docs.rs/crate/llama-cpp-2/latest | crate doc | Rust llama.cpp bindings, "not safe" | wider | yes |
| 14 | burn docs (docs.rs) | https://docs.rs/crate/burn | crate doc | burn-onnx import, limited ops, no_std NdArray | wider | snippet only |
| 15 | Codeberg Peanutt42/LiteRT | https://codeberg.org/Peanutt42/LiteRT | repo | LiteRT Rust crates with Android targets | wider | snippet only |

## Facts seen
- ORT 1.18.0 ResNet50: AAR 24,415,212 B prebuilt vs 7,532,309 B custom; arm64-v8a libonnxruntime.so 16,276,832 B vs 3,962,832 B; custom = --minimal_build=extended with NNAPI+XNNPACK (https://onnxruntime.ai/docs/tutorials/mobile/).
- Custom build "requires the use of ORT format models"; "If the model is quantized, start with the CPU EP. If not quantized start with XNNPACK"; NNAPI/CoreML results "device and model specific" (same page).
- Reduced build: "--include_ops_by_config"; build edits ORT source; MinSizeRel smallest; shared libc++ on Android smaller (https://onnxruntime.ai/docs/build/custom.html).
- QNN EP: Android and Windows on Snapdragon; HTP "only supports quantized models"; GPU backend can run fp16/fp32; fixed shapes only; quantization tools x86_64 only; no Android API level stated (QNN doc page).
- NNAPI "introduced in Android 8.1... deprecated in Android 15"; migrate to TFLite in Play Services (+ GPU delegate) (Android migration guide).
- ExecuTorch Android backends: XNNPACK, MediaTek NeuroPilot, Qualcomm AI Engine, Vulkan; separate AARs per backend since v1.0.0 (XNNPACK, Qualcomm, Vulkan); arm64-v8a/x86_64 only; page gives no sizes or min API level (ExecuTorch doc).
- ExecuTorch portable runtime ~20 KiB, selective build is main size lever: snippet (mlsys.org 2026 slides, https://mlsys.org/media/mlsys-2026/Slides/3768_4KzY8Rk.pdf), not fetched.
- llama.cpp Android: CMake+NDK, GGML_NATIVE=OFF for cross-build, Android Studio example examples/llama.android, hardware accel "up to SME2" for Arm (llama.cpp android.md).
- llama.cpp OpenCL backend targets Adreno; Q4_0 tuned, use --pure: snippet (OPENCL.md mirror).
- MLC LLM Android: needs Rust, NDK 27, JDK17+; "This app cannot be run in an emulator"; no app-size figures; Adreno prefill freeze known issue (MLC doc).
- ort crate: README shows docs.rs ort 2.0.0-rc.15 link and v1->v2 migration guide; README does not mention Android for ort itself; Xybrid listed as Android user (pykeio/ort README). Snippet: older ort had nnapi/xnnpack features and load-dynamic with ORT_DYLIB_PATH.
- tract: "used in production at Sonos"; ONNX load-only; ARM CPU SIMD kernels; Android not mentioned; snippet (third party) says typically 2-4x slower than ORT.
- candle: no Android mention; CPU/CUDA/WASM; "Quantization support using the llama.cpp quantized types"; no formal maturity statement.
- litert crate v0.2.1 (2026-04-18): "Safe, idiomatic Rust bindings to Google's LiteRT"; docs.rs build failed for that version; Android not mentioned on page; snippet (Codeberg) lists aarch64-linux-android target via Maven AAR.
- llama-cpp-2 v0.1.161: "This crate is not safe"; Android not mentioned on page; snippet: features CUDA/Metal/Vulkan, needs bindgen/clang.
- burn: snippet only: burn-onnx supports a limited set of ONNX operators; Candle backend "not fully completed".

DONE 2026-12-05 20:53:59 +05:00
