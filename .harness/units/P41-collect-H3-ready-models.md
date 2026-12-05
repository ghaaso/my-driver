# P41 collect H3: ready-made small models (web, fetched this run)

Status: partial, coverage thin (about 14 web calls). "Not found" means not found in this run, not absent.

## T1 OCR Latin/digits
- monkt/paddleocr-onnx, https://huggingface.co/monkt/paddleocr-onnx : PP-OCR det v3/v5, rec per script (arabic, chinese, english, eslav, greek, hindi, korean, latin, tamil, telugu, thai), doc orientation, UVDoc unwarp, textline orientation. ONNX. Licence Apache-2.0. Total repo 308.7 MB (46 files; per-file sizes not shown). Quantization not stated. Languages listed in card: 46 incl. ar, ur, fa, en. Distilled: not stated by this repo.
- PaddlePaddle/PP-OCRv5_mobile_det, https://huggingface.co/PaddlePaddle/PP-OCRv5_mobile_det : Paddle format (inference.pdiparams), 4,692,937 bytes storage, Apache-2.0. Not ONNX/TFLite.
- PaddlePaddle/PP-OCRv5_mobile_rec : Paddle format, 16,458,665 bytes, Apache-2.0, en+zh.
- SWHL/RapidOCR, https://huggingface.co/SWHL/RapidOCR : ONNX conversions of PP-OCR v1-v4, zh/en, Apache-2.0; file sizes not read (page lists none).
- Distillation: PP-OCRv3 paper (https://arxiv.org/pdf/2206.03001) via search summary: detection uses CML (teacher + two students), teacher DB-R50-LK-PAN 124M, student DB-MV3-RSE-FPN 3.6M, 85.4% Hmean (paper, self-reported); recognition uses U-DML. Docs: det 3.6M + cls 1.4M + rec 12M = 17.0M (PaddleOCR docs, via search summary; another summary said 15.6M). GTC: search gave nothing explicit (attention-guided CTC listed as a v3 rec improvement). PP-OCRv4/v5 distillation: not verified.
- TFLite: no Kaggle/TF Hub keras-ocr or text-detection TFLite page surfaced. Not found. Failed/not tried: RapidOCR GitHub docs/models.md (404), EasyOCR mobile ports, MMOCR small models (not searched).
- Side find: Turkish printed CTC line recogniser, int8 TFLite 598 KB (HF, via search snippet, URL not captured; not Latin-general).

## T2 Arabic/Urdu
- PaddlePaddle/arabic_PP-OCRv5_mobile_rec, https://huggingface.co/PaddlePaddle/arabic_PP-OCRv5_mobile_rec : Paddle format, 7,922,839 bytes, Apache-2.0; metadata tag says "en" only, no accuracy on card. ONNX version via monkt repo above (arabic rec.onnx; card lists ur). Urdu-specific small model: not found.

## T3 Seven-segment
- renjithsasidharan/seven-segment-ocr, https://github.com/renjithsasidharan/seven-segment-ocr : model_float16.tflite (keras-ocr trained on Colab), size not shown, accuracy no number (confusion matrix image only), NO licence file. Distilled: no statement.
- Others (not TFLite): matlab-deep-learning/seven-segment-digit-recognition (MATLAB), Tesseract tessdata_ssd (fabiocmazzo, Shreeshrii), Roboflow Universe seven-segment datasets (not fetched). Licences not checked.

## T4 Receipt KIE
- naver-clova-ix/donut-base-finetuned-cord-v2, https://huggingface.co/naver-clova-ix/donut-base-finetuned-cord-v2 : MIT; size not stated on page (Swin+BART base; well above 100 MB is my inference, unverified). jinhybr/OCR-Donut-CORD also. AdamCodd donut-receipts-extract: V2 cc-by-nc-4.0, V1 MIT. Nothing under 100 MB found; no TFLite receipt parser found. LayoutLM/LiLT not searched.

## T5 Document corner / quality
- No ready TFLite document-corner model with licence found. WPS dewarping/edge detection blog (https://blog.tensorflow.org/2019/12/kingsoft-wps-document-image-dewarping.html) describes SqueezeNet-based TFLite rectangle detector; model licence not stated. LDRNet (arXiv 2206.02136) corner regression, no code/licence seen. Flutter packages document_scan, doc_scan_lite (MIT) use classical CV, no model. Blur detection: not searched.
- UVDoc.onnx in monkt repo (unwarping), size not shown.

DONE 2026-12-05
