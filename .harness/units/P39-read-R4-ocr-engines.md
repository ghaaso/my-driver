# P39 R4 OCR engines (reader notes; no judgement)
Facts come from WebFetch summaries of each page (verbatim quotes as returned; the fetch model may have trimmed). Vendor figures marked self-reported.

### D1 PP-OCRv3 (2206.03001) — https://arxiv.org/html/2206.03001 — fetched yes
1. Pipeline: "consists of three parts: text detection, detected boxes rectification and text recognition" (Sec 1).
2. Detector, Table 2: DB-MV3-RSE-FPN-CML 85.4% Hmean, 3.6 MB, 124 ms; PP-OCRv2 detector 83.2%, 3 MB, 117 ms (device not stated). Self-reported.
3. Recognizer, Table 4: "Sentence Accuracy" metric; final 79.4%, 12 MB, 7.6 ms CPU; v2 baseline 74.8%, 8 MB, 8.5 ms. Self-reported.
4. Table 5: "CPU inference time is tested on a Intel(R) Xeon(R) Gold 6148"; v3 62.9% Hmean (end-to-end), 15.6 MB, 331 ms CPU, 87 ms T4; v2 57.6%, 11.6 MB, 330 ms CPU, 111 ms GPU.
5. Ablation gains (Table 4): GTC +1.82, TextConAug +0.5, TextRotNet +0.6, U-DML +1.5, UIM +1.0; GTC attention head removed at inference (paraphrase).
6. Paper reports sizes in MB only, no parameter counts; mentions a tiny variant with no figures (paraphrase).

### D1b PP-OCR (2009.09941) — https://arxiv.org/html/2009.09941 — fetched yes
1. "The overall model size of the PP-OCR is only 3.5M for recognizing 6622 Chinese characters," 2.8M for 63 alphanumeric symbols. Detector 1.4M, direction classifier 500KB, recognizer 1.6M (zh/en) / 900KB (alnum). Parameters not reported.
2. Speed: detector 173 ms CPU (Xeon Gold 6148); after FPGM pruning 133 ms on Snapdragon 855; classifier 2.38 ms and recognizer 11 ms on SD855 after PACT quantization; full system 421 ms CPU / 137 ms T4 (before slimming), 268 ms on SD855 after slimming.
3. Detection HMean 0.6239 (P 0.7349, R 0.5420) on 500 real-scene validation images; classifier accuracy 0.9456 on 310K validation images (3x48x192 input).
4. Recognition accuracy 0.6670 on 18.7K real-scene validation images (ablation setting, data subsets, not full benchmarks).
5. End-to-end F-score 0.5193 (0.5210 slimmed) on 300 collected real-application images. All self-reported.
6. Pipeline: DB detection, direction classifier rectification, CRNN recognition. Languages: Chinese/English main; also alnum, French, Japanese, Korean, German (charset sizes 6622, 63, 118, 4399, 3636, 131).

### D2 PaddleOCR 3.0 report (2507.05595) — https://arxiv.org/html/2507.05595 — fetched yes
1. "the model maintains a compact size under 100 MB"; "our model has only 0.07 B parameters" (self-reported; refers to PP-OCRv5/the report's model as the page text states).
2. No CPU or mobile latency in the text; only GPU: on T4, high-performance inference "reduces the single-model inference latency of PP-OCRv5_mobile_rec by 73.1%".
3. Metric: OmniDocBench OCR text standard, "1-edit distance"; "reduces the recognition error rate by 26% on tasks involving non-standard handwriting forms" (self-reported); 17-scenario results only in a figure.
4. Single model languages: "Simplified Chinese, Traditional Chinese, Chinese Pinyin, English, and Japanese".
5. Pipeline: "image preprocessing, text detection, text line orientation classification, and text recognition".
6. "The mobile version is tailored for deployment in CPU-only environments."; Paddle-Lite integration tools and documentation for mobile platforms.

### D3 PP-OCRv5 multi-language — https://www.paddleocr.ai/v3.3.1/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html — fetched yes
1. Arabic-script model language list: "Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English". Family covers 106 languages.
2. arabic_PP-OCRv5_mobile_rec: 81.27 accuracy, improvement 22.83% over previous generation; column header "Accuracy on the corresponding dataset (%)". Self-reported.
3. "The latest PP-OCRv5 Arabic, Sanskrit, etc. recognition dataset contains a total of 2,676 text images" (denominator of the Arabic figure).
4. Comparison rows: en 85.25 (11.0), latin 84.7 (46.8), cyrillic 80.27 (21.2), devanagari 84.96 (68.26), korean 88.0 (65.0), ta 94.2, te 87.65.
5. Page states no model sizes and no note on right-to-left.

### D4 ML Kit text recognition v2 languages — https://developers.google.com/ml-kit/vision/text-recognition/v2/languages — fetched yes
1. "The ML Kit text recognition API is able to recognize text in a variety of scripts and languages."
2. "Support for Chinese, Devanagari, Japanese and Korean scripts is only available in Text Recognition v2."
3. Script tables list Latin, Chinese, Devanagari, Japanese, Korean, Cyrillic (mapped languages only).
4. Arabic and Urdu are not listed as supported, experimental or mapped. No model sizes or bundled/unbundled notes on this page.

### D5 Tesseract 4 neural nets — https://github.com/tesseract-ocr/tessdoc/blob/main/tess4/NeuralNetsInTesseract4.00.md — fetched yes
1. "It has its origins in OCRopus' Python-based LSTM implementation" (C++ redesign); CTC not mentioned in the fetched text.
2. "heavily compute-intensive, using the order of ten times the CPU resources of the base Tesseract"; "an easy English image may take twice as much real time, and use 7 times the CPU as base Tesseract"; "Hindi takes more CPU than base Tesseract, but actually runs faster in terms of real time."
3. Training uses "an image of a textline that has a UTF-8 string 'truth'" (LSTMTrainer).
4. Limitation: "could benefit from SIMD implementations for other hardware, such as ARM"; "Vertical text is now supported for Chinese, Japanese and Korean".
5. No accuracy statements, no model sizes on the page.

### D6 tessdata_fast — https://tesseract-ocr.github.io/tessdoc/Data-Files-in-tessdata_fast — fetched yes
1. "First, `fast` is trained with a spec that produces a smaller net than `best`."
2. "Then, the `float->int conversion` is done, which further reduces the size of the model"; faster prediction if CPU supports AVX2 (paraphrase).
3. Page claims it "will provide accurate and fast recognition" for most users; no sizes or accuracy figures given.
4. Arabic (`ara`) and Urdu (`urd`) entries each list null_char 2; Arabic script model listed separately with own network spec (paraphrase).

### D7 DBNet (1911.08947) — https://arxiv.org/html/1911.08947 — fetched yes
1. Speed on "a single 1080ti GPU in a single thread", includes post-processing, about 30% of inference time.
2. ICDAR2015 F: ResNet-50 (1152) 87.3 @12 FPS; ResNet-50 (736) 85.4 @26; ResNet-18 (736) 82.3 @48.
3. MSRA-TD500 F: ResNet-18 (736) 82.8 @62 FPS; ResNet-50 (736) 84.9 @32. Total-Text F: ResNet-18 (800) 82.8 @50; ResNet-50 (800) 84.7 @32.
4. Learned per-pixel threshold map with approximate step function; DB "can be removed in the inference stage without sacrificing the performance".
5. Limitation: "can not deal with cases" where one text instance sits inside another. Reports P/R/F, not "Hmean". Sizes not reported.

### D8 CRNN (1507.05717) — https://arxiv.org/html/1507.05717 — fetched yes
1. "consists of three components, including the convolutional layers, the recurrent layers, and a transcription layer"; jointly trained with one loss.
2. CTC transcription; trained with images and label sequences only, no character positions (paraphrase).
3. "Our model has 8.3 million parameters, taking only 33MB RAM (using 4-bytes single-precision float for each parameter)."
4. Table 2 CRNN: IIIT5k 97.6 (50 lex) / 94.4 (1k) / 78.2 (none); SVT 96.4 (50) / 80.8 (none); IC03 98.7 (50), 97.6 (Full), 95.5 (50k), 89.4 (none); IC13 86.7 (none).
5. Lexicon-free decoding: "no tractable algorithm to precisely find the solution", takes most probable label per time step; "still behind some approaches" on IC03/IC13.
6. The paper does not discuss CTC limitations.

### D9 Scene text recognition comparisons (1904.01906) — https://arxiv.org/html/1904.01906 — fetched yes
1. "the training datasets and 2) the evaluation datasets deviate amongst various methods"; differing IC03/IC13 subsets change scores substantially (paraphrase).
2. Four stages: Transformation (STN/TPS), Feature extraction, Sequence modeling, Prediction.
3. Table 2 averages (regular/irregular acc %, ms/image, params M): VGG 84.5/63.9, 1.0, 5.6; RCNN 86.2/67.3, 6.9, 1.8; ResNet 88.3/71.0, 4.1, 44.3.
4. TPS 86.7/69.1 vs none 85.6/65.7, 3.6 ms, 1.7M; BiLSTM 87.6/69.7 vs none 85.1/65.2, 3.1 ms, 2.7M.
5. CTC 85.5/66.1, 0.1 ms, 0.0M vs Attn 87.2/68.7, 17.1 ms, 0.9M: "the addition of Attn significantly slows the overall STR model".
6. Memory driven mostly by feature extractor (ResNet about 44M params) (paraphrase). Timing hardware not captured in the fetch.

## Questions raised
1. What are the PP-OCRv5 Arabic-script recognizer's file size and latency on a mid-range ARM phone (D3 gives accuracy only)?
2. Does the Arabic-script test set (2,676 images) include Nastaliq Urdu, or mostly Naskh Arabic?
3. ML Kit v2 lists no Arabic/Urdu: is there any Google on-device route for Urdu?
4. How does CTC handle Urdu's right-to-left joining and context-dependent glyph shapes, given D8 gives no limitations?
5. What do Tesseract `urd`/`ara` fast models weigh and how do they score on Nastaliq (D5/D6 give none)?
6. Do detector figures (ICDAR2015, T4/Xeon timings) transfer to receipts, odometers, screenshots?
7. Is the 1-edit-distance / sentence accuracy denominator comparable across D1, D2, D3?
8. Is there evidence for handwriting accuracy beyond D2's "26%" self-reported error reduction (language unspecified)?
DONE 2026-12-05 21:01:45 +05:00
