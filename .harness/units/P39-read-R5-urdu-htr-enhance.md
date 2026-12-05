# P39 R5 — Urdu text recognition, HTR, document enhancement, TrOCR (facts as the sources state them)

### D10 UTRNet — https://arxiv.org/html/2306.15782 (+ GitHub README) — fetched yes
1. Sec.1: "It is primarily cursive, with a wide range of variations in writing style and a high degree of overall complexity."; Fig.1: letter shape "relies on its position and context in the ligature", "very high degree of overlap", characters differing "merely by the arrangement of little dots" (Nuqta). Diagonality: not discussed.
2. Sec.4: UTRSet-Real 11,161 lines (Table 4: 9,065 train / 2,096 val); UTRSet-Synth 20,000 lines, 28,187 unique words. No licence for these in the paper; UrduDoc "subject to request and upon execution of a no-cost license agreement" (non-commercial, research).
3. Sec.3: UTRNet-Small 10.7M parameters; UTRNet-Large 47.3M. README: models are Google Drive links, no file sizes, no parameter count.
4. Table 3 (character-wise accuracy, not CER/WER; UTRSet-Real / IIITH / UPTI): UTRNet-Small 90.87 / 86.35 / 95.08; UTRNet 92.97 / 88.01 / 95.97; DenseNet-GRU-Attn 91.10 / 85.32 / 94.63; VGG-BiLSTM 83.11 / 81.45 / 91.49. Printed lines; UTRSet-Real is real scans.
5. Sec.1/4: 181 distinct glyphs "various special characters from Persian and Arabic, English alphabets, numerals, and punctuation marks"; Synth includes Arabic words, numerals, Urdu digits. Decoding CTC (Sec.3.2). No separate mixed-script mechanism described.
6. README licence: "Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International License"; datasets "for research purposes only and must not be used for any other purpose without the author's explicit permission."

### D11 From Press to Pixels — https://arxiv.org/html/2505.13943 — fetched yes
1. Sec.1: script "is inherently cursive, with context-sensitive letter forms, frequent ligatures, and baseline variations". Sec.4.4: Naskh-vs-Nastaliq gap due to "Nastaliq's complex ligatures and non-linear structure."
2. Table 1 test/train counts: UNB (Nastaliq) test 829; OpenITI Nastaliq test 250; OpenITI Naskh test 250; Article Segmentation 26,830 train/2,975 test; Super-Resolution 38,512/4,279. Licences not stated.
3. Table 3 TrOCR: OpenITI-Naskh WER 0.205 CER 0.128; OpenITI-Nastaliq WER 0.451 CER 0.177; UNB high-res WER 0.422 CER 0.159.
4. Table 4 Gemini-2.5-Pro (cloud LLM): Naskh WER 0.228 CER 0.066; Nastaliq 0.303 / 0.125; UNB low-res 0.177 / 0.046; UNB high-res 0.133 / 0.032.
5. Model parameter counts: not reported. Mixed Urdu-English: not discussed. Handwriting: not evaluated (printed/book/newspaper only).

### D12 Urdu OCR survey (IEEE Access 2018) and Urdu handwriting survey (IET IP 2020) — DOAJ links — fetched failed
HTTP 403 on both DOAJ pages, twice each. No content read.

### D13 HTR survey — https://arxiv.org/html/2502.08417 — fetched yes (first 100k of 145k chars, plus a read of the rest)
1. Sec.I-A: "this evolution analysis is framed within the transcription of Latin scripts"; Urdu not mentioned; Arabic only in bibliography.
2. Table II (IAM line-level CER): Transformer [21] 100M params 4.6%; TrOCR(L) 558M 2.9%; DTrOCR 105M 2.4%; Transformer-CTC [55] 8M 2.8%; Transformer [51] 5.6M 4.2%.
3. Sec.IV-C: "This has come at the cost of a considerable increase in model parameters"; early methods CER "up to 18.2 %", best "as low as 5.1 CER points" (as quoted; Table II shows lower later).
4. Table III beyond-line (IAM page level): VAN 4.6 / Origaminet 4.7; MsDocTr-Lite "6.4% CER".
5. Sec.V-C: "Many of the presented systems encounter difficulties when dealing with limited data"; V-D: low-resource languages "where traditional methods still play a dominant role"; self-supervised learning "could represent a breakthrough in HTR".
6. Handwritten-vs-printed gap: not covered in the text read.

### D14 Document image enhancement survey — https://arxiv.org/html/2112.02719 — fetched yes
1. Tasks (Sec.1/2.5): binarization "separating the background from the foreground (i.e., text)"; deblurring; denoising; defading "improving the faded document images"; watermark removal; shadow removal "estimating the shadow casted on the document image".
2. Metrics (Sec.4): PSNR (reference-based, higher = more similar); F-measure; DRD "visual distortion in binary document images"; also SSIM, and OCR CER for some.
3. Table 1 datasets: DIBCO'17 10 images; H-DIBCO'17 10; Bickley diary 7; Tobacco800 1,290; SmartDoc-QA 4,260 (deblurring); blurry documents 3M train/35K val (synthetic). All printed/historical documents; no receipts listed.
4. Table 3: DE-GAN best PSNR/F/DRD for binarization (also watermark, deblurring); BEDSR-Net best PSNR/SSIM for shadow removal vs four prior works; Hradiš et al. best PSNR and CER for deblurring vs four; Gangeh et al. best PSNR and OCR for denoising/defading vs three. Survey: each claim is from original authors' comparisons, no unified benchmark.
5. Sizes: Dey et al. "65-1030 and 3-27 times, respectively, smaller" in parameters and operations than SOTA enhancement models; no absolute parameter counts given.

### D15 TrOCR — https://arxiv.org/html/2109.10282 — fetched yes
1. Sec.4.4.1: TrOCR_SMALL 62M; BASE 334M; LARGE 558M parameters.
2. Table 3 (SROIE receipts, word-level F1): LARGE 96.58; BASE 96.34; SMALL 95.82.
3. Table 4 (IAM handwriting CER): LARGE 2.89; BASE 3.42; SMALL 4.22.
4. Sec.4.1: stage-1 pretraining 684M textlines from 2M PDF pages; stage 2 printed 3.3M, handwritten 17.9M textlines; scene text ~16M images. Scene text: SOTA on 5 of 8 benchmarks (Table 6).
5. Sec.1: multilingual use possible "with minimum efforts" via multilingual decoder and expanded dictionary; no multilingual experiments in the paper.

## Questions raised
1. UTRNet figures are on UTRSet-Real scans and printed UPTI lines; what are they on photographed thermal receipts?
2. UTRNet-Small is 10.7M parameters; what is its on-phone size and latency after export?
3. The UTRNet code is CC BY-NC-SA 4.0 and datasets research-only; what does this allow in an app?
4. TrOCR small is 62M; how does it behave on Urdu, given no multilingual experiments?
5. D11 shows TrOCR CER 0.177 on Nastaliq; what do small on-device models score on the same sets?
6. No source read gives Urdu handwriting accuracy; what is the printed-vs-handwritten gap for Urdu amounts and names?
7. Which enhancement models (DE-GAN, BEDSR-Net) are small enough for phones, and do they help OCR on receipts rather than on DIBCO-style documents?
8. Urdu surveys (D12) were not read; do they cover Urdu digits and mixed Urdu-English lines?

DONE 2026-12-05 21:02:03 +05:00
