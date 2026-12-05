# R9 decoding and prompting methods (read, no judgement)
Fetch method: WebFetch with a quote-verbatim prompt; the fetch tool summarises, so quotes are as the tool returned them. Pages cut at 100000 chars (F23, F24, F25) were read only to that point.

### F19 Outlines, efficient guided generation — https://arxiv.org/html/2307.09702 — fetched yes
1. Abstract: "guaranteeing the structure of the generated text." The paper does not claim content correctness; its example IP output "2.2.6.1" matches the pattern but is not a meaningful answer (paraphrase).
2. Sec 1: baseline "entails a fixed O(N) cost for each token generated"; the index method "costs O(1) on average" per step.
3. Sec 3: index is built outside sampling; memory "theoretically requires memory equal to the number of states in the FSM".
4. Sec 3.2: only comparison is against Guidance, GPT-2, vocabulary N=50,257, "only one sample is collected for each value of max_tokens"; timings only in a plot. Authors note possible "configuration oversights".
5. Sec 5: index about 50 MB for an augmented Python grammar; "masks at the lowest level" only; no accuracy experiments.

### F20 XGrammar — https://arxiv.org/html/2411.15100 — fetched yes
1. Table 3 (per-token mask latency, CFG JSON, Llama-3.1 8B, json-mode-eval): PDA baseline 65.776 ms; +node merging 38.280; +adaptive token mask cache 0.154 (248.6x); +rule inlining 0.035; +context expansion 0.018.
2. Fig 9 (RTX 4090, Llama-3.1-8B-Instruct, vs Outlines, llama.cpp, lm-format-enforcer): "under 40 microseconds per token for JSON Schema and CFG (JSON)"; under 200 us for XML and Python DSL; "up to 3x speedup on JSON Schema and over 100x on CFG". Claimed "up to 80x output token rate" end to end (H100).
3. Table 2 (MLC-LLM, Llama-3.1 8B, ms per output token): JSON Schema batch 1 6.2 without vs 6.3 with; batch 16 9.0 vs 9.2. Paper: "nearly zero overhead in TPOT".
4. Table 4 (Llama-3.1 8B): function calling accuracy 62% without, 100% with; XML code generation 80% without, 100% with. Without it outputs "often included extra explanations or unexpected JSON types".
5. Context-dependent tokens "less than 1% (1134 out of 128k)"; mask CPU-side. Results from one model and few tasks; some batch-32 results missing (600 s timeout).

### F21 llama.cpp grammars README — https://raw.githubusercontent.com/ggml-org/llama.cpp/HEAD/grammars/README.md — fetched yes
1. GBNF grammars "constrain model outputs"; JSON schema "is only used to constrain the model output"; "The model has no visibility into the schema" (prompt must describe it).
2. "Unsupported JSON schema features are skipped silently" (paraphrase); "Can't mix properties w/ anyOf / oneOf in the same type"; "prefixItems is broken"; "Nested $refs are broken"; pattern must be anchored ^...$.
3. "Grammars currently have performance gotchas": chained optional "x? x? x?" can give "extremely slow sampling"; use x{0,N}.
4. additionalProperties defaults false, which "produces faster grammars + reduces hallucinations"; true may allow keys with unescaped newlines.
5. No accuracy or timing figures in the README.

### F22 Let Me Speak Freely? — https://arxiv.org/html/2408.02442 — fetched yes
1. Abstract: "a significant decline in LLMs' reasoning abilities under format restrictions"; "stricter format constraints generally lead to greater performance degradation in reasoning tasks."
2. Sec 4.1: "JSON-mode performs significantly worse than FRI (JSON) on the Last Letter task"; "100% of GPT 3.5 Turbo JSON-mode responses placed the 'answer' key before the 'reason' key".
3. Table 2 gpt-4o-mini GSM8K: "94.57 | 87.17 | 86.95 | 91.71" (column order not given by the tool). "NL-to-Format" vs free text "nearly identical performance across most models".
4. Classification (Sec 4.1): "JSON-mode performs competitively, and in some cases, surpasses"; Gemini 1.5 Flash "significant performance boost" on DDXPlus.
5. Table 1 GSM8K claude-3-haiku: Text/JSON/XML/YAML 86.51/86.99/86.96/82.89; "+ schema constraint" 23.44 (JSON)/79.76/80.63. Setup: nine prompt combinations; appendix 300 and 1,200 sample checks.
6. Paper defines JSON-mode as API flag ensuring valid JSON; FRI "does not enforce a predefined token space".

### F23 GPT-3 few-shot — https://arxiv.org/html/2005.14165 — fetched yes (first 100k chars)
1. Sec 1: "the gap between zero-, one-, and few-shot performance often grows with model capacity"; Fig 1.3: "few-shot performance increases more rapidly."
2. GPT-3 175B zero/one/few: LAMBADA acc 76.2/72.5/86.4; TriviaQA 64.3/68.0/71.2; WebQuestions 14.4/25.3/41.5; 3-digit addition 34.2/65.5/80.4; 5-digit addition 0.7/3.5/9.3; word-scramble random insertion 8.26/45.4/67.2; HellaSwag 78.9/78.1/79.3.
3. LAMBADA few-shot format "decreases the performance of the smallest model by almost 20%," "for GPT-3 it improves accuracy by 10%."
4. "even zero-shot performance of the full GPT-3 significantly outperforms few-shot learning for all smaller models" (arithmetic). Per-size numbers only in figures not read.

### F24 Self-Consistency — https://arxiv.org/html/2203.11171 — fetched yes (first 100k chars)
1. "we sampled 40 outputs independently from the decoder in each run"; averaged over 10 runs.
2. Greedy CoT to self-consistency: PaLM-540B GSM8K 56.5 to 74.4; SVAMP 79.0 to 86.6; AQuA 35.8 to 48.3; StrategyQA 75.3 to 81.6; ARC-c 85.2 to 88.7; code-davinci-002 GSM8K 60.1 to 78.0; LaMDA-137B GSM8K 17.1 to 27.7; UL2-20B GSM8K 4.1 to 7.3.
3. "the gains become more significant when the language model's scale increases"; 40 paths "consistently better".
4. "One limitation of self-consistency is that it incurs more computation cost"; "a small number of paths (e.g., 5 or 10) as a starting point". Failure: models "can sometimes generate incorrect or nonsensical reasoning paths".

### F25 Least-to-Most — https://arxiv.org/html/2205.10625 — fetched yes (first 100k chars)
1. Two few-shot stages: decompose into subproblems, then solve in sequence.
2. Last-letter concatenation, code-davinci-002, 500 lists per length, L=4/12: CoT 84.2/31.8; least-to-most 94.0/74.0; standard 0.0.
3. SCAN length split: code-davinci-002 standard 16.7, CoT 16.2, L2M 99.7; text-davinci-002 6.0/0.0/76.0 (100-command subset); code-davinci-001 0.4/0.0/60.7.
4. code-davinci-002 GSM8K: zero-shot 16.38, standard 17.06, CoT 60.87, L2M 62.39; DROP non-football CoT 74.77 vs L2M 82.45 (numerical subset, size not given).
5. "Decomposition prompts typically don't generalize well across different domains." Only large OpenAI models tested in the tables read.

### F26 RAG — https://arxiv.org/html/2005.11401 — fetched yes
1. Table 1 EM (NQ/WQ): T5-11B 34.5/37.4; DPR 41.5/41.1; RAG-Token 44.1/45.5; RAG-Sequence 44.5/45.2.
2. Table 2: FEVER-3 acc BART 64.0, RAG-Token 72.5; FEVER-2 81.1 vs 89.5.
3. Human eval Jeopardy: BART more factual 7.1%, RAG 42.7%. 11.8% NQ accuracy when no retrieved document contained the answer.
4. Cost: index about 21M 100-word chunks; about 100 GB CPU memory, 36 GB after FAISS compression; RAG about 626M trainable params vs 11B T5.
5. Limits: retriever "collapse" in story generation; index/question year mismatch gave 4% to 12%; "Wikipedia ... will probably never be entirely factual".

### F27 Chain-of-Verification — https://arxiv.org/html/2309.11495 — fetched yes
1. Steps: baseline response; plan verification questions; execute them; final verified response. Variants joint, 2-step, factored, factor+revise.
2. Llama 65B Wikidata precision: few-shot 0.17; CoVe joint 0.29; two-step 0.36; factored 0.32. Wiki-Category: 0.12; 0.15; 0.21; 0.22.
3. MultiSpanQA F1: few-shot 0.39; joint 0.46; factored 0.48. Biographies FactScore: few-shot 55.9; joint 60.8; factored 63.7; factor+revise 71.4 (avg facts 16.6 to 12.3).
4. CoVe "does not remove them completely"; addresses only directly stated factual errors; "upper bound ... limited by the model's overall capabilities".
5. Cost: factored "requiring the execution of many more LLM prompts" (parallel/batchable); more output tokens "increased computational expense". Tested on Llama 65B only (as tool reported).

## Questions raised
1. Does grammar-constrained output on a small model keep field values correct, or only the shape?
2. What per-token mask cost applies on a phone CPU with a small vocabulary?
3. Does a format restriction change accuracy for extraction as it does for reasoning, on models of a few billion parameters?
4. Does a few-shot example help or hurt at small model sizes (LAMBADA smallest model lost almost 20%)?
5. How many samples are needed for agreement voting on short exact fields, and what is the cost multiple?
6. Do the self-consistency gains hold for models far below 20B (UL2-20B gained 3.2 points)?
7. Can a verification pass be run with a cheaper check (rules) instead of a second model call?
8. Does retrieval of known values (station names, price lists) apply to receipt fields?
DONE 2026-12-05 21:01:44 +05:00
