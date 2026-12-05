# P41 collect H1: on-device OCR runtimes (published sources, quoted as found)

Tools: WebSearch (standard) and WebFetch; the fetch tool summarises pages, so quotes are the tool's quotes of the page. All facts web (fetched in this run). Searches used generic terms only.

## Q1 PaddleOCR licence and sizes
- Code licence Apache-2.0. https://github.com/PaddlePaddle/PaddleOCR : "This project is released under the Apache 2.0 license." (the repo page itself gives no weights licence).
- Weights: Hugging Face model cards for PaddlePaddle/arabic_PP-OCRv5_mobile_rec and PaddlePaddle/PP-OCRv5_mobile_det list "License: apache-2.0" (https://huggingface.co/PaddlePaddle/arabic_PP-OCRv5_mobile_rec , https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det). PP-OCRv4 weights licence: not checked.
- PP-OCRv5 mobile det, official HF repo, Paddle format: inference.pdiparams 4.69 MB, repo total 4.94 MB (https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det/tree/main). Paddle format, not ONNX.
- Arabic rec mobile, official HF repo: inference.pdiparams 7.92 MB, repo total 8.17 MB (https://huggingface.co/PaddlePaddle/arabic_PP-OCRv5_mobile_rec/tree/main).
- Generic PP-OCRv5 mobile rec (Chinese/English) in official repo: about 17.2 MB listing (search-result snippet, https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_rec/tree/main); not fetched directly.
- Third-party ONNX conversions (search-snippet, community, unverified): det about 4.6 MB, generic rec about 15.8 MB, Arabic rec about 7.7 MB.
- Arabic recogniser coverage (search snippet, unverified on the card): "Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English". PaddleOCR README: PP-OCRv5 multilingual added "Cyrillic, Arabic, Devanagari, Telugu, Tamil"; Urdu not named there. No accuracy figures found for Arabic/Urdu.

## Q2 Conversion
- Paddle2ONNX: under PaddlePaddle org, Apache-2.0, "requires PaddlePaddle 3.0.0 and onnxruntime 1.10.0 or later", opset 7 to 19 (https://github.com/PaddlePaddle/Paddle2ONNX). 1,789 commits, no releases shown; last-commit date not seen. Page does not say "official" but is in the Paddle org.
- RapidOCR: Apache-2.0; bundled models derived from PaddleOCR; "Default support for Chinese and English recognition"; repo has an "android" folder, page does not describe it (https://github.com/RapidAI/RapidOCR). Model list lists `arabic_PP-OCRv5_rec_mobile` for ONNXRuntime, OpenVINO, MNN, Paddle (https://rapidai.github.io/RapidOCRDocs/main/model_list/). Model sizes not on that page (hosted on ModelScope). Model licence page ("MODEL_LICENSES.md") not read.
- onnx2tf: MIT, "A tool for converting ONNX files to LiteRT/TFLite/TensorFlow" (https://github.com/PINTO0309/onnx2tf). Page does not mention OCR or PaddleOCR. Whether PP-OCR models are known to convert: NOT FOUND.

## Q3 Rust crates
- ocrs: "currently recognizes the Latin alphabet only (eg. English)"; models are PyTorch exported to ONNX, run with the RTen engine; licence "Apache-2.0, MIT"; no speed claim; model size not stated; Android not mentioned; WebAssembly stated (https://github.com/robertknight/ocrs).
- oar-ocr (docs.rs 0.9.2): PP-OCR det/rec ONNX through `ort` (pinned "ort =2.0.0-rc.15"); recognition checkpoints "cover Chinese, Traditional Chinese, English, Arabic, Cyrillic" and others; no tract mention; Android not mentioned; crate licence not stated on the page (https://docs.rs/crate/oar-ocr/latest).
- paddle-ocr-rs 0.6.1: PaddleOCR via ONNX Runtime/`ort`, README uses OpenCV examples (search snippet; https://lib.rs/crates/paddle-ocr-rs). Licence/Android not checked.
- ocr-rs 2.3.4: PaddleOCR models on MNN, not ORT (search snippet; https://docs.rs/crate/ocr-rs/2.3.4/source/README.md).

## Q4 32-bit Android
- LiteRT: docs advise "omit the x86, x86_64, and arm32 ABIs in most cases" and show abiFilters of armeabi-v7a and arm64-v8a (https://developers.google.com/edge/litert/android/development). Build docs use `--target_archs=x86,x86_64,arm64-v8a,armeabi-v7a` (https://developers.google.com/edge/litert/build/android). A Google mirror page says the Maven AAR "includes binaries for all of the Android ABIs" (search snippet). So armeabi-v7a yes, by docs; no per-version manifest seen. Maven artifact com.google.ai.edge.litert:litert.
- onnxruntime-android: install page gives the Maven dependency and says the AAR holds libonnxruntime.so in jni, but does not list ABIs (https://onnxruntime.ai/docs/install/). NOT CONFIRMED for the official AAR. Third-party 1.22.0 libs for arm64-v8a, armeabi-v7a, x86, x86_64 exist (https://huggingface.co/csukuangfj/android-onnxruntime-libs) - community, not official. From-source build takes `--android_abi` (arm64-v8a default, armeabi-v7a alternative).
- Tesseract4Android: Apache-2.0, Tesseract 5.5.1, Android 5.0 (API 21)+; ABIs NOT stated on the page (https://github.com/adaptech-cz/Tesseract4Android). tess-two: not checked.

## Q5 iOS Vision
- RecognizeTextRequest.supportedRecognitionLanguages availability: iOS 18.0+ (https://developer.apple.com/documentation/vision/recognizetextrequest/supportedrecognitionlanguages.md). The language list is obtained at runtime by calling it; Apple page holds no static list. Arabic or Urdu support: NOT CONFIRMED from an Apple source (a forum reply says revision 3 on iOS 18 did not list Swedish, https://developer.apple.com/forums/thread/765905). The VNRecognizeTextRequest page failed to render (JS page, one fetch).
- On-device: a search summary says Apple states Vision APIs run on-device; exact Apple quote not retrieved.
- RecognizeDocumentsRequest: iOS 26.0+ ("iOS: 26.0.0 -"), returns DocumentObservation with text, tables, lists, barcodes; WWDC25 session 272 cites "26 languages" (search snippets; https://developer.apple.com/documentation/vision/recognizedocumentsrequest.md , https://developer.apple.com/videos/play/wwdc2025/272/). Whether Arabic/Urdu is in the 26: NOT FOUND.

## Q6 iOS runtimes
- ONNX Runtime: CocoaPods `onnxruntime-c` (C/C++) and `onnxruntime-objc` (Obj-C); custom build can shrink by opsets/operators (https://onnxruntime.ai/docs/install/). Size not found.
- coremltools: converts "from TensorFlow, PyTorch, and other libraries to Core ML"; ONNX not mentioned; licence not stated on page (https://apple.github.io/coremltools/docs-guides/index.html).
- LiteRT iOS: page fetch failed (404 at ai.google.dev redirect target on retry as developers.google.com/edge/litert/ios/overview); not collected.

## Failed
- developer.apple.com VNRecognizeTextRequest page (no content); LiteRT iOS overview (404); RapidOCR model sizes and model licence; PP-OCRv4 weight licence; onnx2tf-PP-OCR evidence; ORT iOS package size; official ORT AAR ABI list.

DONE 2026-12-05
