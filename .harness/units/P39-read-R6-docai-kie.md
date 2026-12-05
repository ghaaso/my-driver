# P39 R6 document understanding and KIE: read results

Note: pages were read through WebFetch (a small model answers per prompt); quotes are as returned, not re-checked against the PDFs. Pages of E1, E2, E20 were truncated (first 100000 chars only of ~170-257k).

### E4 Donut — https://arxiv.org/html/2111.15664 — fetched yes
1. S1: "Another problem is, OCR errors would propagate to the VDU system and negatively influence subsequent processes"; paraphrase: OCR pipelines cost compute and are inflexible across languages and document types.
2. Table 2 (CORD, field F1 / TED accuracy / time): Donut 143M params, 1.2 s, F1 84.1, Acc 90.9; LayoutLMv2 179M+OCR, 1.7 s, F1 78.9, Acc 82.4; LayoutLM 78.4/81.3; BROS 74.7/70.0; SPADE 74.0/75.8 at 4.0 s. Time measured "on a P40 GPU". SROIE: no result in page.
3. Table 1 (RVL-CDIP): Donut 143M, 752 ms, 95.30%; LayoutLMv2 200M+OCR, 1489 ms, 95.25%.
4. S2.3 SynthDoG: "0.5M samples per language" from Chinese, Japanese, Korean, English Wikipedia; backgrounds ImageNet; post-process blur/shadow/JPEG (App. A.2). S3.4: synthetic alone enough for IE, DocVQA needed real images. Decoder init "pre-trained multi-lingual BART".
5. Failure modes: malformed output sequence means "we simply treat the field is lost" (S2.2); misses tiny text at large images (Fig. 6); S3.4 higher resolution costs more compute.
6. Licence: page is arXiv licence; Donut code/model licence not stated (links GitHub clovaai/donut).

### E5 Pix2Struct — https://arxiv.org/html/2210.03347 — fetched yes
1. S1: "relying on external systems like OCR increases engineering complexity, limits adaptability"; pretraining objective: "predicting an HTML-based parse from a masked screenshot of a web page".
2. S3.2 sizes: base "282M parameters", large "1.3B parameters".
3. Table 1 (DocVQA ANLS; InfoVQA): Pix2Struct-Base 72.1 / 38.2; Large 76.6 / 40.0; Donut 67.5 / 11.6; SotA with pipelines 84.7 / 47.4. ChartQA Base 56.0, Large 58.6.
4. S2.2 variable resolution: "scale our input image up or down such that we extract the maximal number of fixed-size patches"; S5 keeps aspect ratio.
5. S6: "pretraining and finetuning performance are extremely sensitive to the input resolutions"; S1: "we lag behind the state of the art in high-resource domains such as documents and natural images". Language coverage: not in page. Licence of paper CC BY 4.0; code licence not stated.

### E6 LayoutLMv3 base card — https://huggingface.co/microsoft/layoutlmv3-base — fetched yes
1. "LayoutLMv3 is a pre-trained multimodal Transformer for Document AI with unified text and image masking."
2. Size "0.1B params"; language tag "English".
3. Licence: "Attribution-NonCommercial-ShareAlike 4.0 International (CC BY-NC-SA 4.0)".
4. "can be fine-tuned for both text-centric tasks, including form understanding, receipt understanding". No benchmark numbers or OCR statement on card.

### E7 LiLT — https://arxiv.org/html/2202.13669 — fetched yes
1. Abstract: LiLT "can be pre-trained on the structured documents of a single language and then directly fine-tuned on other languages with the corresponding off-the-shelf monolingual/multilingual pre-trained textual models"; pretrain data IIT-CDIP (English).
2. Table 2 FUNSD SER F1: LiLT[EN-R]BASE 0.8841; LiLT[InfoXLM]BASE 0.8586; LayoutLMv2BASE 0.8276.
3. Table 3 CORD SER F1: LiLT[EN-R] 0.9607; LiLT[InfoXLM] 0.9577; DocFormerBASE 0.9633 (higher).
4. Table 6 XFUND SER avg F1 (language-specific fine-tuning): LiLT[InfoXLM] 0.8251 vs LayoutXLM 0.8056; JA 0.7964, ZH 0.8938, EN 0.8415. No Urdu/Arabic-script language listed.
5. Size: layout stream 12 layers, hidden 192, "about 6.1M parameters" (layout part; text encoder separate). Needs OCR text and boxes (paraphrase). Code licence not stated in page.

### E8 GOT-OCR 2.0 — https://arxiv.org/html/2409.01704 — fetched yes
1. "The GOT, with 580M parameters"; encoder ~80M, decoder ~0.5B.
2. Table 1 document OCR: edit distance 0.035 (EN), 0.038 (ZH); F1 0.972, 0.980. Table 2 scene text edit distance 0.112 EN, 0.096 ZH.
3. "GOT mainly supports English and Chinese"; "we cannot guarantee the OCR quality of other languages."
4. "we do many data engines for synthetic data production, which is the key to the success of GOT" (about 1M formula pieces from LaTeX, about 2M charts via Matplotlib/Pyecharts).
5. Input 1024x1024; multi-crop up to 12 tiles for ultra-large images; decoder about 8K output tokens; Table 3: multi-crop helps small-text formula/table.
6. Licence of arXiv page: CC BY-SA 4.0 (paper; model licence not stated).

### E9 SmolDocling — https://arxiv.org/html/2503.11576 — fetched yes
1. "a 256M parameters vision-language model", on SmolVLM-256M.
2. Speed: on A100 with vLLM "page conversion time of 0.35 seconds while occupying only 0.489 GB of VRAM"; no other hardware reported.
3. Table 2 full-page text: SmolDocling edit dist 0.48, F1 0.80, BLEU 0.58; Qwen2.5-VL 7B 0.56, 0.72, 0.46.
4. Tables TEDS: FinTabNet 0.52 (0.81 structure-only); PubTables-1M 0.65 (0.88). Charts 0.75 vs Granite Vision 0.95.
5. Languages: natural languages not specified. Synthetic: 2.5M charts, 9.3M code snippets, 5.5M formulas.
6. Failure modes: "endless repetition of tokens from some point in a page", missing/malformed tags, fabricated text cells in repetition loops. Model licence not stated in page; datasets "will be publicly available soon".

### E3 OCRBench — https://arxiv.org/html/2305.07895 — fetched yes
1. "five components: text recognition, Scene Text-Centric VQA, Document-Oriented VQA, KIE, and HMER"; "1000 question-answer pairs"; KIE uses SROIE, FUNSD, POIE.
2. Table 3 final score (of 1000): Gemini 659, GPT4V 645, Monkey 514, LLaVA1.5-13B 331, BLIP2 235. Table 4 newer: MiniCPM-V2.6 852, InternVL2-Llama3-76B 842.
3. "The LMMs achieve limited proficiency in the Chinese language."; handwriting: LMMs 51.9% lower than supervised SOTA (average).
4. Non-semantic text (numbers/scrambled): accuracy drops "by an average of 57.0%" vs semantic; scene-text SOTA drops about 4.6%. Gemini reads "02/02/2018" as "2 February 2018" despite instruction.
5. "the resolution of most LMMs is limited to 224 x 224"; higher-resolution models (Monkey) do better on KIE.

### E20 KIE systematic review — https://arxiv.org/html/2408.06345 — fetched yes (first 100k of 257k chars)
1. "OCR-dependent systems still achieve superior performance in benchmarks."; generative methods "not necessarily influenced by faulty OCR extractions"; "More than half of the approaches use an external OCR engine".
2. F1 averages across reviewed papers: CORD about 0.94, SROIE about 0.95, FUNSD 0.83 (FUNSD "significantly worse"; fields span lines). Metric is mostly F1, micro/macro not distinguished.
3. Datasets: FUNSD 199 docs/4 fields; CORD 1,000/30; SROIE 973/4.
4. "no significant correlation between model size and performance"; "LLM-based approaches often do not achieve competitive results".
5. "all three analyzed datasets are in English"; XFUND multilingual; Chinese: EPHOIE, Ticket. "the performance on the Unknown class" almost never presented; metrics "mostly custom-defined".

### E1 Visually rich doc content survey — https://arxiv.org/html/2408.01287 — fetched yes (first 100k of 244k chars; no results tables or synthetic-data text seen)
1. S4: "OCR-dependent models, which require external text input, and OCR-free models that operate directly on document images."
2. OCR-free motivated by "accumulated OCR errors and incorrect reading orders".
3. TILT (OCR-dependent encoder-decoder) needs off-the-shelf OCR for its token sequence. LayoutXLM extends LayoutLMv2 to multilingual.
4. S7.4 heading only: "Challenges in Data Efficiency: Synthetic, Few/Zero-shot Learning" (content not seen).

### E2 MLLM VRDU survey — https://arxiv.org/html/2507.09861 — fetched yes (first 100k of 169k chars; no metric tables seen)
1. "reliance on OCR or parsing tools can introduce cumulative errors, especially in handwritten or low-quality scanned documents."
2. OCR-free "requires high-resolution images, which, in turn, lead to lengthy visual sequences"; low resolution "may reduce the expressiveness of document representations".
3. Limits listed: "weak layout inductive bias, sensitivity to OCR noise, and hallucination on these knowledge-intensive tasks."
4. "Most existing models and benchmarks remain heavily English-centric".
5. Synthetic instruction data "often lack validation, resulting in noise"; may "yield low-quality QA pairs". OCR-free paradigm "demands substantial dataset construction and considerable computational resources".

## Questions raised
1. Which of these models' reported timings (P40 GPU, A100) have any phone measurement, and where?
2. Does any source report KIE accuracy on Arabic-script or Urdu text, or on bilingual receipts?
3. How does exact-match accuracy on money digits compare with field F1 or edit distance in these papers?
4. What does the 224x224 limit (OCRBench) mean for dense receipt photos taken on low-end cameras?
5. Does LiLT's language-independent layout approach work with an Urdu text encoder and OCR boxes, and is there a result for it?
6. How often do repetition loops and malformed-tag outputs (SmolDocling, Donut) occur on short receipts, and are they detectable?
7. What are the licences of the Donut, Pix2Struct, LiLT, GOT and SmolDocling weights (not stated on the pages read)?
8. How well do synthetic-only training sets (SynthDoG-style) transfer to real photographed receipts per the papers?

DONE 2026-12-05 21:01:26 +05:00
