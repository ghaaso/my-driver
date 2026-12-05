# P39 collect D: OCR foundations, Urdu/Arabic script, handwriting, degraded images

## Tried

Searches (WebSearch, standard; all worked):
1. PP-OCRv3 PP-OCRv4 practical ultra lightweight OCR system arXiv - worked
2. UTRNet high-resolution Urdu text recognition printed Nastaliq - worked
3. Google ML Kit text recognition v2 Android supported scripts - worked
4. Tesseract LSTM OCR engine documentation traineddata tessdata_fast languages - worked
5. PaddleOCR PP-OCRv5 technical report mobile detection recognition model size multilingual - worked
6. Real-time scene text detection with differentiable binarization DBNet arXiv - worked
7. end-to-end trainable neural network image-based sequence recognition CRNN arXiv - worked
8. Urdu OCR survey Nastaliq recognition deep learning review - worked
9. handwritten text recognition survey deep learning review arXiv - worked
10. document image binarization survey degraded documents deep learning - worked
11. document image dewarping rectification survey geometric distortion - worked
12. TrOCR transformer-based optical character recognition pre-trained models arXiv - worked
13. seven-segment display digit recognition deep learning dataset meter reading - worked
14. docTR EasyOCR comparison OCR benchmark character error rate scene text recognition benchmark - worked
15. PaddleOCR multi-language models Arabic Urdu recognition arabic_PP-OCRv3 supported languages list - worked
16. Tesseract 4 LSTM neural net OCR engine how it works documentation tessdoc - worked
17. UrduDoc OR UPTI Urdu printed text image dataset line detection recognition benchmark - worked

Fetches (WebFetch; all worked, none failed or refused):
- https://developers.google.com/ml-kit/vision/text-recognition/v2/languages
- https://arxiv.org/abs/2306.15782
- https://arxiv.org/abs/2206.03001
- https://tesseract-ocr.github.io/tessdoc/Data-Files-in-tessdata_fast
- https://arxiv.org/abs/2507.05595
- https://arxiv.org/abs/2502.08417
- https://arxiv.org/abs/2112.02719
- https://arxiv.org/abs/2505.13943
- https://arxiv.org/abs/1904.01906
- https://arxiv.org/abs/1507.05717
- https://arxiv.org/abs/1911.08947
- https://www.paddleocr.ai/v3.3.1/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html
- https://github.com/tesseract-ocr/tessdoc/blob/main/tess4/NeuralNetsInTesseract4.00.md

## Resources

| # | Title (authors/publisher, year) | URL(s) | Kind | What it covers | Scope | Fetched |
|---|---|---|---|---|---|---|
| 1 | PP-OCRv3: More Attempts for the Improvement of Ultra Lightweight OCR System (Baidu PaddlePaddle, 2022) | https://arxiv.org/abs/2206.03001 | paper | Detector (PAN, residual-attention FPN, DML distillation) and recognizer (CRNN replaced by SVTR_LCNet) improved in nine aspects; hmean 5% above PP-OCRv2 at comparable speed. Predecessor: PP-OCR, https://arxiv.org/abs/2009.09941 | wider: general lightweight OCR, mostly Chinese/English | yes |
| 2 | PaddleOCR 3.0 Technical Report (Baidu, 2025) | https://arxiv.org/abs/2507.05595 | paper | PP-OCRv5 multilingual recognition, PP-StructureV3, PP-ChatOCRv4; models under 100M parameters. No PP-OCRv4 paper was found. | wider: general OCR and document parsing | yes |
| 3 | PP-OCRv5 multilingual recognition doc (PaddleOCR docs, v3.3.1) | https://www.paddleocr.ai/v3.3.1/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html | official doc | Per-script mobile recognition models; `arabic_PP-OCRv5_mobile_rec` lists Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English; accuracy table (Arabic 81.27%). No model sizes on page. | wider: 100+ languages, one script group covers Urdu | yes |
| 4 | Google ML Kit Text Recognition v2 languages (Google) | https://developers.google.com/ml-kit/vision/text-recognition/v2/languages | official doc | Scripts Latin, Chinese, Devanagari, Japanese, Korean; tiers supported/experimental/mapped; Urdu and Arabic not listed. | wider as an engine; but does not cover the case's Urdu (key negative finding) | yes |
| 5 | Tesseract 4.00 neural net overview (tessdoc, Tesseract OCR project) | https://github.com/tesseract-ocr/tessdoc/blob/main/tess4/NeuralNetsInTesseract4.00.md | official doc | LSTM textline recognizer built from VGSL specs, about 10x the CPU of base Tesseract, SIMD/OpenMP. | wider: general OCR engine | yes |
| 6 | Data Files in tessdata_fast (tessdoc) | https://tesseract-ocr.github.io/tessdoc/Data-Files-in-tessdata_fast | official doc | 125 languages and 37 scripts; `urd`, `ara` and an Arabic script model listed (synth20170629); 8-bit integer, not fine-tunable. | wider: all Tesseract languages | yes |
| 7 | Real-time Scene Text Detection with Differentiable Binarization (Liao et al., AAAI 2020) | https://arxiv.org/abs/1911.08947 | paper | DB module, binarization inside network, removable at inference; DBNet++ at https://arxiv.org/abs/2202.10304 | wider: general scene text detection | yes |
| 8 | CRNN: An End-to-End Trainable Neural Network for Image-based Sequence Recognition (Shi, Bai, Yao, 2015/TPAMI 2017) | https://arxiv.org/abs/1507.05717 | paper | CNN + RNN + CTC transcription, lexicon-free, claims much smaller model. | wider: foundational recognizer | yes |
| 9 | What Is Wrong with Scene Text Recognition Model Comparisons? (Baek et al., ICCV 2019) | https://arxiv.org/abs/1904.01906 ; code https://github.com/clovaai/deep-text-recognition-benchmark | paper + benchmark code | Four-stage STR framework, uniform train/eval data, module-wise accuracy/speed/memory. | wider: scene-text evaluation | yes |
| 10 | UTRNet: High-Resolution Urdu Text Recognition in Printed Documents (Rahman, Ghosh, Arora, ICDAR 2023) | https://arxiv.org/abs/2306.15782 ; code https://github.com/abdur75648/UTRNet-High-Resolution-Urdu-Text-Recognition | paper | Hybrid CNN-RNN for printed Urdu; UTRSet-Real (>11,000 lines), UTRSet-Synth (20,000 lines), corrected IIITH set, UrduDoc detection benchmark (access by licence agreement, snippet). | equal-to-slightly-above: all printed Urdu, not receipts; closest available | yes (abstract) |
| 11 | From Press to Pixels: Evolving Urdu Text Recognition (2025) | https://arxiv.org/abs/2505.13943 | paper | Urdu newspapers (Nastaliq): LLM vs CNN-RNN OCR; YOLOv11x layout, SwinIR super-resolution; Urdu Newspaper Benchmark, 829 paragraphs, 9,982 sentences. | slightly above: Urdu printed pages, cloud-scale LLMs | yes (abstract) |
| 12 | Urdu OCR systems survey, IEEE Access 2018 ("Urdu Optical Character Recognition Systems: Present Contributions and Future Directions") ; also Urdu handwriting survey, IET Image Processing 2020 | https://doaj.org/article/8724ac2b49a14881bcf76e99c5904203 ; https://doaj.org/article/5bef74dd6423405b8489cf6335ef4004 | survey | Full Urdu OCR pipeline review; offline/online Nastaliq handwriting 2004-2019. | slightly above: all Urdu OCR / handwriting | snippet only |
| 13 | Handwritten Text Recognition: A Survey (Garrido-Munoz, Rios-Vila, Calvo-Zaragoza, 2025) | https://arxiv.org/abs/2502.08417 | survey | HTR from heuristics to deep models; word/line to paragraph/document level; datasets, metrics, results. | wider: all handwriting | yes |
| 14 | A Survey on Deep Learning based Document Image Enhancement (Anvari, Athitsos, 2021) | https://arxiv.org/abs/2112.02719 | survey | Binarization, deblurring, denoising, defading, watermark and shadow removal; datasets and metrics. | wider: general document degradation | yes |
| 15 | TrOCR: Transformer-based OCR with Pre-trained Models (Li et al., Microsoft, AAAI 2023) | https://arxiv.org/abs/2109.10282 | paper | ViT encoder + text Transformer decoder; printed, handwritten, scene text. | wider: general OCR (not phone-sized as stated) | snippet only |
| 16 | Dewarping Document Image Techniques: Survey and Comparative Study (Wagdy, Amin, Ibrahim, IJIG 2021) | https://www.sciencegate.app/document/10.1142/s0219467821500315 | survey | Taxonomy of dewarping methods for curled lines/geometric distortion, datasets. | wider: all camera-captured documents | snippet only |
| 17 | Deep Learning for Image-based Automatic Dial Meter Reading: Dataset and Baselines (Salomon, Laroca, Menotti, 2020) ; Oxford seven-segment resource | https://arxiv.org/abs/2005.03106 ; https://eng.ox.ac.uk/lcmt/resources/resources-seven-segment | paper + dataset | UFPR-ADMR real dial-meter dataset (pointer type); Oxford synthetic seven-segment digit set with code. Only general seven-segment resource found is small. | narrower/equal: meters, not general; nothing wider found | snippet only |

## Facts seen

- ML Kit v2 scripts: Latin, Chinese, Devanagari, Japanese, Korean; "Neither Urdu nor Arabic is listed" in supported, experimental or mapped tables (fetched fetch result, developers.google.com/ml-kit/vision/text-recognition/v2/languages).
- PP-OCRv5 `arabic_PP-OCRv5_mobile_rec` covers "Arabic, Persian, Uyghur, Urdu, Pashto, Kurdish, Sindhi, Balochi, English"; table value 81.27% for Arabic model on "the corresponding dataset" (self-reported; https://www.paddleocr.ai/v3.3.1/en/version3.x/algorithm/PP-OCRv5/PP-OCRv5_multi_languages.html). Model size not on page.
- PaddleOCR 3.0 report: models "with fewer than 100 million parameters" (abstract, self-reported; https://arxiv.org/abs/2507.05595). A 5M-parameter mobile figure and a 106-language count came via search snippets only (not fetched; unverified).
- PP-OCR original: total model 3.5M for 6622 Chinese characters, 2.8M for 63 alphanumeric symbols (snippet of arXiv 2009.09941, self-reported).
- PP-OCRv3: hmean 5% above PP-OCRv2 at comparable speed (self-reported; https://arxiv.org/abs/2206.03001).
- Tesseract tessdata_fast lists `urd` and `ara` and an Arabic script model, versions "4.00.00alpha:urd:synth20170629" (https://tesseract-ocr.github.io/tessdoc/Data-Files-in-tessdata_fast); page gives no file sizes. fast models are 8-bit integer, cannot be fine-tuned (snippet).
- Tesseract LSTM: "using the order of ten times the CPU resources of the base Tesseract" (tessdoc NeuralNetsInTesseract4.00.md).
- DBNet: ResNet-18 backbone, F-measure 82.8 at 62 FPS on MSRA-TD500 (https://arxiv.org/abs/1911.08947, self-reported, GPU not stated on page).
- UTRNet: UTRSet-Real >11,000 lines, UTRSet-Synth 20,000 lines; page gave no accuracy figures. A figure 92.97% reported by a 2025 secondary paper is snippet only.
- Urdu newspapers paper: Gemini-2.5-Pro WER 0.133 on its Urdu Newspaper Benchmark; super-resolution gave about 50% average accuracy improvement (https://arxiv.org/abs/2505.13943, self-reported).
- UrduDoc: access only after a no-cost licence agreement; Hugging Face copy empty (snippet).
- Seven-segment: one snippet (ITM conf 2024) says PaddleOCR DBNet detected best and PARSeq recognised best on a "7Seg" dataset (snippet only).
- Receipts: docTR beat EasyOCR on CER in two arXiv papers (2605.29476, 2409.04117) and a vendor benchmark (snippet only; vendor figure self-interested).
- Tesseract/PaddleOCR source docs say nothing seen about thermal-paper fading; no dedicated resource found for faded thermal print.
- Gaps: no PP-OCRv4 paper; no wider Urdu-specific resource for phones; seven-segment and thermal-print resources are narrow.

DONE 2026-12-05 20:54:04 +05:00
