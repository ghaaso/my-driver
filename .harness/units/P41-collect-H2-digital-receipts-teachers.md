# P41-collect-H2: digital receipts, template parsing, open teacher models

Collected 2026-12-05 with WebSearch (standard) and WebFetch. Status tags: (fetched) read from the page in this run; (search) from a search-result summary only; (memory) not verified, from the collector's own knowledge. Figures marked "self-reported" are vendor or author own-system figures.

## Q1. Text from PDFs with a text layer

1. pdfium-render (https://github.com/ajrcarey/pdfium-render, fetched): "pdfium-render does not include Pdfium itself"; you bind a PDFium library at runtime, link it statically, or use a system one. Text and image extraction in examples; character-level APIs and `PdfPageText::chars_inside_rect()` (region-based lookup) exist, so positions are available. Latest version listed 0.9.7; 582 commits, 11 open issues. Release date not shown. Licence not shown on the page (check LICENSE.md).
2. Same page: Android ships a `libpdfium.so` but "recent versions of Android no longer permit user applications to access it", so you package your own library; prebuilt Android and iOS PDFium builds named there come from a third party (paulocoutinhox/pdfium-lib).
3. PDFium licence (https://pdfium.googlesource.com/pdfium/+/refs/heads/main/LICENSE, fetched): the file holds a BSD-style 3-clause licence ("Copyright 2014 The PDFium Authors") and the Apache 2.0 text. Permissive. Binary size: not found. pdfium-binaries (https://github.com/bblanchon/pdfium-binaries, fetched): repo is MIT; prebuilt Android arm/arm64/x64/x86 and iOS arm64 (device), arm64/x64 (simulator); no sizes stated.
4. pdf-extract (https://github.com/jrmuizel/pdf-extract, fetched): `extract_text_from_mem` returns text; page says nothing on positions or licence; 290 commits, no GitHub releases, 56 open issues, last-commit date not shown. Maintenance: not determined.
5. lopdf (https://github.com/J-F-Liu/lopdf, fetched): MIT "with the exception of the Montserrat font"; `doc.extract_text(&page_numbers)` returns a string; positions not described; 726 commits, 87 open issues, Rust 1.85+; last-commit date not shown.
6. mupdf Rust bindings (https://github.com/messense/mupdf-rs, fetched): AGPL-3.0; features listed: plain text, words with bounding boxes, structured text, images; 518 commits, 13 open issues; release dates not shown.
7. Android: `PdfRenderer.Page` (https://developer.android.com/reference/android/graphics/pdf/PdfRenderer.Page, fetched) has `getTextContents()` ("list of text content found on the page, ordered left to right and top to bottom"), `searchText(String)` (bounds of matches) and `selectContent(start, stop)`. The class doc (https://developer.android.com/reference/android/graphics/pdf/PdfRenderer, fetched) says it enables "rendering a PDF document and selecting, searching ... from Android V". A search summary (https://developer.android.com/develop/ui/views/layout/pdf/pdf-viewer) says `PdfRendererPreV` exposes the V APIs on Android R-U (API 30-34); not confirmed by fetch. So: renders, and since Android V also gives text and positions, not only render.
8. iOS PDFKit `PDFDocument.string`: the Apple page fetch returned only the title. From memory (unverified): read-only `String?`, whole-document text, per-page `PDFPage.string`, iOS 11+; empty for image-only PDFs.

## Q2. Pakistan payment receipts

1. Raast official receipt fields: not found. SBP Raast pages (https://www.sbp.org.pk/dfs/Raast.html, https://www.sbp.org.pk/raast) came up in search but no receipt layout was read.
2. Bank of Punjab Raast FAQ (https://bop.com.pk/Raast, search): "you will receive a confirmation receipt for successful Raast transfer"; Raast is free, IBFT is charged. Raast ID is a mobile number linked to an IBAN (Dawn https://www.dawn.com/news/1673190, search).
3. SadaPay help page (https://sadapay.freshdesk.com/support/solutions/articles/101000516666-raast-transaction-issues, search): for disputes it asks for amount, date and time, a screenshot, sender bank name, the user's mobile number registered as Raast ID, and the "Raast reference number". It also says the name can appear twice because Raast sends the full name in both first-name and last-name fields.
4. JazzCash FAQ (Scribd copy https://www.scribd.com/document/386515942/JazzCash-FAQs, search): transaction ID is sent to sender and receiver by SMS. An App Store review (https://apps.apple.com/pk/app/jazzcash/id1224617688, search) says the app gives the receipt as an image to save. Third-party statements show a 12-digit Transaction ID, date/time, channel, debit/credit (Scribd uploads; format example only).
5. Easypaisa (https://easypaisa.com.pk/?p=39350, search): after a QR send, "save the receipt"; site says users can review digital receipts in history and "share" them. Field list: not found.
6. Language of receipts (English, Urdu or both): not found. Fee, masked IBAN and receiver-name fields on receipts: not found.

## Q3. Templates versus learned models

1. Survey (https://arxiv.org/html/2510.15727v1, fetched) section 2.1: rule-based systems "are brittle and do not generalize to new or unseen invoice formats"; "a new template is required for each new invoice layout".
2. Same paper: Docling (layout plus OCR parser) 63% overall accuracy; LlamaExtractor (LLM, schema-guided) 94% (Table 1, author's own comparison, small invoice set). No pure-template baseline and no unseen-layout result in it.
3. One-shot template matching (https://arxiv.org/pdf/1910.10037, search): 86.4% on 595 real invoices; 90% on later documents of the same format after one annotated example (self-reported).
4. Electricity-invoice study (https://arxiv.org/pdf/2604.25927, search): a drop of 24+ percentage points for classical template-dependent ML on unseen layouts. Not a regex or invoice2data result.
5. SYPHT (https://aclanthology.org/U18-1006.pdf, search): 92% average field accuracy on unseen documents (self-reported).
6. invoice2data versus learned models head to head: not found. Tested against drift: not found.

## Q4. Open-weight VLM teachers

1. Qwen2.5-VL-7B (https://huggingface.co/Qwen/Qwen2.5-VL-7B-Instruct, fetched): metadata licence apache-2.0 (a discussion, https://huggingface.co/Qwen/Qwen2.5-VL-7B-Instruct/discussions/31, asks "Apache?" with no official answer). 8B params BF16 in safetensors; OCRBench 864, CC_OCR 77.8; no VRAM figure on the card. Third-party: about 18 GB FP16, about 6 GB Q4_K_M (https://bestllmfor.com/catalog/qwen25-vl-7b/, search, unverified). Arabic/Urdu: not stated.
2. Qwen2.5-VL-72B (https://huggingface.co/Qwen/Qwen2.5-VL-72B-Instruct, fetched): licence "qwen" (Qwen LICENSE AGREEMENT). Raw LICENSE (https://huggingface.co/Qwen/Qwen2.5-VL-72B-Instruct/raw/main/LICENSE, fetched): over 100 million monthly active users "you shall request a license from us"; section 5(b): if you use "the Materials or any outputs or results therefrom to create, train, fine-tune, or improve an AI model", you must display "Built with Qwen" or "Improved using Qwen" (attribution, no ban). 73B params BF16, so weights alone about 146 GB (card gives no figure; that is the page-fetcher's arithmetic). Third-party: about 144 GB FP16, about 42 GB Q4_K_M (https://bestllmfor.com/catalog/qwen25-vl-72b/, search, unverified). Card tags English only; OCR benchmarks listed are en/zh. Arabic/Urdu: not stated.
3. Qwen3-VL (released; https://huggingface.co/Qwen/Qwen3-VL-8B-Instruct, fetched): Apache-2.0 per metadata; 9B BF16; "Supports 32 languages (up from 19)" for OCR; list of languages not on the page, so Arabic/Urdu unconfirmed. Technical report https://arxiv.org/abs/2511.21631 could not be read (binary PDF).
4. Gemma 3 (terms https://gemma.ai/resources/terms/, fetched; redirected from ai.google.dev/gemma/terms): "Model Derivatives" include "any other machine learning model which is created by transfer of patterns of the weights, parameters" and distillation using "synthetic data Outputs by Gemma"; "Outputs are not deemed Model Derivatives"; "Google claims no rights in Outputs" (3.3); restrictions in the Prohibited Use Policy must be passed to downstream users of Gemma or Model Derivatives (3.1); Google may restrict usage (3.2). So a student trained on Gemma outputs is a Model Derivative and inherits the terms. VRAM and Arabic/Urdu: not fetched.
5. InternVL3-8B (https://huggingface.co/OpenGVLab/InternVL3-8B, fetched): body says MIT, metadata says apache-2.0 (mismatch); language model Qwen2.5-7B (Apache-2.0), vision InternViT-300M. No VRAM figure for bf16 (card's multi-GPU comments concern the larger models). No Arabic claim in text. No output-training restriction seen.
6. olmOCR (https://github.com/allenai/olmocr, fetched): Apache 2.0; needs at least 12 GB GPU RAM (tested RTX 4090, L40S, A100, H100) and 30 GB disk; "based on a 7B parameter VLM"; v0.4.0 olmOCR-Bench 82.4 plus or minus 1.1 (author's benchmark, self-reported); no multilingual claim, English filtering option.

## Q5. Seven-segment and odometer digits

1. DLSU 2025 paper (https://old.dlsu.edu.ph/wp-content/uploads/pdf/conferences/research-congress-proceedings/2025/SEE-61.pdf, search only; fetch 403): CNN about 99% across digit classes, 40,000-image dataset (conditions not read).
2. Patent US 10922572 (https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/10922572, search): LeNet-5-style CNN on 28x28 digit images, 99.63% on a 2,000-image test set, 10,000 training images (self-reported, isolated digits).
3. SAS paper 1132-2021 (search): odometer detection model 88.3% accuracy and 17.5% overall error for digit detection (conditions not read).
4. MathWorks example (https://github.com/matlab-deep-learning/seven-segment-digit-recognition, fetched): CRAFT text detector plus an OCR "seven-segment" model; no accuracy figures on the page.
5. TRODO odometer dataset (https://pmc.ncbi.nlm.nih.gov/articles/PMC8424208/): fetch blocked by a verification screen; only the search summary (bounding boxes, mileage, per-digit labels).
6. Classical segment-template matching with a figure: not found.

## Failed or unread
- PMC TRODO page (verification screen, twice); DLSU PDF (403); Qwen3-VL technical report (binary); Apple PDFKit page (title only); QwenLM/Qwen2.5 LICENSE URL (404); no Raast/Easypaisa receipt layout; no VRAM for Gemma 3 or InternVL.

DONE 2026-12-05
