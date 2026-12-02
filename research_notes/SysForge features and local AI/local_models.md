# Local LLM for "Jarvis" (offline assistant in a Windows PC-maintenance app) — model choice, download details, Rust downloader

Research date: 2026-12-02. All file names, byte sizes, SHA256 values, licenses, parameter counts and GGUF metadata below were pulled live from the Hugging Face Hub API on this date (`/api/models/{repo}`, `/api/models/{repo}/tree/main`, `?expand[]=gguf`). Model-card claims (benchmarks, thinking modes) come from the official `README.md` of each model repo, downloaded the same day.

## Which small (1.5B–8B) permissively licensed instruct model is best for Jarvis as of Dec 2026?

### Takeaway
Ship **Qwen3.5-4B (Apache-2.0)** as the default with thinking disabled, keep **Qwen3-4B-Instruct-2507 (Apache-2.0, non-thinking only, plain `qwen3` arch)** as the safest/most-compatible fallback, and **IBM Granite-4.2-3B (Apache-2.0, official IBM GGUF)** as the smallest/fastest option. Offer Qwen3.5-9B or Granite-4.2-8B as an optional "quality" download for 32 GB machines, and Qwen3.5-2B as a low-RAM option. Gemma 4 has moved to Apache-2.0 but its E4B GGUF is ~5 GB (8B params with per-layer embeddings), so it loses on size/speed for a text-only assistant.

### Cited Findings

**The 2026 landscape (what is actually on the Hub now)**
- Newer small models released in 2026 that are relevant: Qwen3.5-2B/4B/9B (Feb 2026), Gemma 4 E2B/E4B (Mar 2026), IBM Granite 4.1 3B/8B (Apr 2026) and Granite 4.2 3B/8B (Aug 2026), Microsoft Aion-1.0-Instruct-2.3B (Nov 2026), LiquidAI LFM3-1.7B (Oct 2026), NVIDIA Nemotron-3.5-Bolt-E4B (Oct 2026), Mistral Ministral-3 3B/8B-Instruct-2512 (created Oct 2025). Larger Qwen generations (Qwen3.6-35B-A3B, Qwen3.8-27B) exist but no new dense ≤8B Qwen beyond Qwen3.5 appeared in the Qwen org listing — [HF API, Qwen models](https://huggingface.co/api/models?author=Qwen&sort=createdAt&direction=-1&limit=40&filter=text-generation); [HF API, unsloth GGUF listing](https://huggingface.co/api/models?author=unsloth&search=GGUF&sort=downloads&limit=25); [HF API, ibm-granite](https://huggingface.co/api/models?author=ibm-granite&sort=createdAt&direction=-1&limit=40&filter=text-generation)
- Secondary roundups (marketing-style blogs, lower reliability) name Qwen3.5-4B as the top 4B pick, Gemma 4 E4B as the multimodal 4B choice, Phi-4-mini as the lightest MIT option, and Granite 4.2 8B / SmolLM3-3B as Apache tool-calling options — [PromptQuorum](https://www.promptquorum.com/local-llms/small-local-llm-models); [HF blog: open-source LLMs to run locally 2026](https://huggingface.co/blog/daya-shankar/open-source-llm-models-to-run-locally); [Layer3Labs](https://www.layer3labs.io/guides/best-local-llms)

**License + size facts (HF API tags, `safetensors.total` parameter counts)**
| Model | License | Params (API) | Notes |
|---|---|---|---|
| Qwen/Qwen3.5-4B | apache-2.0 | 4,659,865,088 (incl. vision; GGUF text weights 4,205,751,296) | pipeline image-text-to-text; not gated |
| Qwen/Qwen3.5-9B | apache-2.0 | 9,653,104,368 | slightly above the 8B ceiling |
| Qwen/Qwen3.5-2B | apache-2.0 | 2,274,069,824 | |
| Qwen/Qwen3-4B-Instruct-2507 | apache-2.0 | 4,022,468,096 | text-only |
| google/gemma-4-E4B-it | apache-2.0 | 7,996,156,490 | any-to-any |
| google/gemma-4-E2B-it | apache-2.0 | 5,123,178,051 | |
| ibm-granite/granite-4.2-3b | apache-2.0 | 3,659,737,600 | |
| ibm-granite/granite-4.2-8b | apache-2.0 | 8,791,592,960 | |
| microsoft/Phi-4-mini-instruct | mit | 3,836,021,760 | Feb 2025 |
| microsoft/Aion-1.0-Instruct-2.3B | mit | 2,288,831,488 | Nov 2026, 32K ctx |
| HuggingFaceTB/SmolLM3-3B | apache-2.0 | 3,075,098,624 | |
| mistralai/Ministral-3-3B-Instruct-2512 | apache-2.0 | 3,849,090,048 | |
| mistralai/Ministral-3-8B-Instruct-2512 | apache-2.0 | 8,918,026,240 | |
| LiquidAI/LFM3-1.7B | other (LFM Open License v1.0) | 1,728,801,536 | custom license |
| nvidia/NVIDIA-Nemotron-3.5-Bolt-E4B-4GB | other | n/a | custom license |
| meta-llama/Llama-3.2-3B-Instruct | llama3.2 | 3,212,749,824 | gated=manual |
— Source for every row: `https://huggingface.co/api/models/{repo}` e.g. [Qwen3.5-4B API](https://huggingface.co/api/models/Qwen/Qwen3.5-4B), [Gemma 4 E4B API](https://huggingface.co/api/models/google/gemma-4-E4B-it), [Granite 4.2 3B API](https://huggingface.co/api/models/ibm-granite/granite-4.2-3b), [Phi-4-mini API](https://huggingface.co/api/models/microsoft/Phi-4-mini-instruct), [Llama 3.2 3B API](https://huggingface.co/api/models/meta-llama/Llama-3.2-3B-Instruct)

**Gemma license change**
- Gemma 4 E4B model card states "License: Apache 2.0" (linked to ai.google.dev/gemma/docs/gemma_4_license), i.e. Gemma 4 is no longer under the custom Gemma Terms of Use that applied to Gemma 3 — [gemma-4-E4B-it card](https://huggingface.co/google/gemma-4-E4B-it)
- Gemma 4 E4B is "4.5B effective (8B with embeddings)", 42 layers, 128K context; the "E" means effective params using Per-Layer Embeddings — [gemma-4-E4B-it card](https://huggingface.co/google/gemma-4-E4B-it)

**Qwen3.5 small models (thinking by default)**
- Qwen3.5-4B: Apache-2.0, "Context Length: 262,144 natively and extensible up to 1,010,000 tokens" — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B)
- "Qwen3.5 models operate in thinking mode by default, generating thinking content signified by `<think>\n...</think>\n\n`"; disable via `chat_template_kwargs: {"enable_thinking": False}` (vLLM/SGLang OpenAI-compatible API) — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B)
- Recommended sampling for non-thinking ("Instruct") general tasks: `temperature=0.7, top_p=0.8, top_k=20, min_p=0.0, presence_penalty=1.5, repetition_penalty=1.0` — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B)
- Vendor-reported (thinking-mode table) scores for Qwen3.5-4B / 9B: IFEval 89.8 / 91.5; IFBench 59.2 / 64.5; BFCL-V4 50.3 / 66.1; MMLU-Pro 79.1 / 82.5 — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B) (vendor numbers, not independently verified)
- The card advises keeping ≥128K context "to preserve thinking capabilities" — irrelevant if thinking is disabled, but signals the model is tuned for long-reasoning use — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B)
- The GGUF architecture string is `qwen35` (new architecture, distinct from `qwen3`), so it needs a recent llama.cpp build — [unsloth/Qwen3.5-4B-GGUF API (gguf expand)](https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF?expand[]=gguf)
- Qwen did not publish an official `Qwen/Qwen3.5-4B-GGUF` repo (API returned 401 = repo does not exist/not public); community GGUFs from unsloth, bartowski, lmstudio-community exist — [HF API](https://huggingface.co/api/models?author=unsloth&search=GGUF&sort=downloads&limit=25)

**Qwen3-4B-Instruct-2507 (non-thinking only)**
- "This model supports only non-thinking mode and does not generate `<think></think>` blocks... specifying `enable_thinking=False` is no longer required." Context 262,144 natively — [Qwen3-4B-Instruct-2507 card](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507)
- IFEval 83.4 (vs GPT-4.1-nano 74.5), BFCL-v3 61.9 — [Qwen3-4B-Instruct-2507 card](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507)

**IBM Granite 4.2**
- Granite-4.2-3B: Apache-2.0, "Natively Supports 128K (Long-context extension to 512K)"; built-in `<think>` reasoning with three modes: Thinking (default, `enable_thinking=True`), Non-thinking (`enable_thinking=False`), Low-effort (`enable_thinking=True, low_effort=True`); recommended `max_new_tokens` 2048 in non-thinking mode — [granite-4.2-3b card](https://huggingface.co/ibm-granite/granite-4.2-3b)
- Benchmark table (same table on 3B and 8B cards; columns appear to be the Granite 4.2 family 3B / 8B / 30B, column headers not unambiguously parsed): IFBench (prompt) 74.33 / 79.33 / 77.17; BFCL v4 52.41 / 52.39 / 61.39; MMLU-Pro 67.84 / 74.04 / 77.60; Arena-Hard-V2 34.96 / 65.19 / 67.93 — [granite-4.2-3b card](https://huggingface.co/ibm-granite/granite-4.2-3b); [granite-4.2-8b card](https://huggingface.co/ibm-granite/granite-4.2-8b)
- IBM publishes official GGUFs (`ibm-granite/granite-4.2-3b-GGUF`, `-8b-GGUF`) — [HF API ibm-granite](https://huggingface.co/api/models?author=ibm-granite&search=GGUF&sort=downloads&limit=25)

**Other candidates**
- SmolLM3-3B: Apache-2.0; extended thinking on by default, disable with `/no_think` in the system prompt or `enable_thinking=False` ("the flag in the system prompt overwrites the setting in the kwarg"); config set to 65,536 tokens (128K/256K via YaRN); IFEval 76.7 in no-think mode; tool calls as JSON in `<tool_call>` XML tags — [SmolLM3-3B card](https://huggingface.co/HuggingFaceTB/SmolLM3-3B)
- Phi-4-mini-instruct: MIT, 3.8B, 128K context — [Phi-4-mini-instruct card](https://huggingface.co/microsoft/Phi-4-mini-instruct); its GGUF chat template is tiny (423 chars) — [bartowski Phi-4-mini GGUF API](https://huggingface.co/api/models/bartowski/microsoft_Phi-4-mini-instruct-GGUF?expand[]=gguf)
- Microsoft Aion-1.0-Instruct-2.3B: MIT, IFEval 83.90, IFBench 32.00, context 32,768 — [Aion card](https://huggingface.co/microsoft/Aion-1.0-Instruct-2.3B)
- LiquidAI LFM3-1.7B: "LFM Open License v1.0" (custom, not Apache); reasoning enabled by default and "`enable_thinking=False`... can be inconsistent" — [LFM3-1.7B card](https://huggingface.co/LiquidAI/LFM3-1.7B)
- Ministral-3-3B/8B-Instruct-2512 are Apache-2.0 with official Mistral GGUF repos — [HF API mistralai](https://huggingface.co/api/models?author=mistralai&search=GGUF&sort=downloads&limit=25)
- Llama 3.2 3B Instruct is under `llama3.2` license and gated (manual approval) — [Llama-3.2-3B-Instruct API](https://huggingface.co/api/models/meta-llama/Llama-3.2-3B-Instruct)

### Inferences
- **Ranking for Jarvis** (instruction following, concise answers, tag/JSON output, CPU speed, license):
  1. **Qwen3.5-4B, non-thinking** — strongest vendor-reported IF scores in the 4B class, Apache-2.0, 2.74 GB Q4_K_M. Risk: new `qwen35` arch (needs current llama.cpp; Vulkan kernels for it may be less mature) and thinking-by-default must be reliably switched off.
  2. **Qwen3-4B-Instruct-2507** — no thinking at all (zero risk of `<think>` leakage), mature `qwen3` arch supported everywhere, 2.50 GB Q4_K_M, IFEval 83.4. Best "it just works" pick; arguably the safest default if you can't regression-test Qwen3.5 on your llama.cpp build.
  3. **Granite-4.2-3B, non-thinking** — official maker GGUF (best provenance), Apache-2.0, smallest (2.24 GB Q4_K_M) so fastest on CPU, good IFBench. Must pass `enable_thinking=false` since thinking is default.
  - Honorable mentions: Phi-4-mini (MIT, older), SmolLM3-3B (Apache, fully open data), Ministral-3-3B (Apache, official GGUF 2.15 GB), Gemma 4 E4B (Apache but 4.98 GB Q4_K_M → ~2x slower than 4B models for text).
- Avoid for a commercial redistributable app unless you accept extra terms: Llama 3.2 (Llama Community License), LFM3 (LFM Open License), Nemotron (NVIDIA "other"), Qwen2.5-3B (Qwen Research license, per the task brief — not re-verified here).
- Downloading the model from Hugging Face at runtime (rather than bundling it in the installer) means you are not redistributing the weights yourself; for Apache-2.0/MIT models, still ship the LICENSE text and an attribution notice in the app's "Third-party notices".

### Gaps
- No independent (non-vendor) head-to-head eval of Qwen3.5-4B vs Qwen3-4B-Instruct-2507 vs Granite-4.2-3B in **non-thinking** mode was found; Qwen3.5 numbers above are thinking-mode vendor numbers.
- Granite 4.2 benchmark table column headers could not be unambiguously confirmed from the stripped HTML (assumed 3B / 8B / 30B).
- Exact Llama 3.2 Community License requirements (e.g. "Built with Llama" display, license copy, 700M MAU clause, Acceptable Use Policy) and the Qwen2.5-3B "Qwen Research" license text were not re-fetched this session; treat these from the brief/general knowledge and verify before relying on them.
- Inkling-2-Mini (thinkingmachines, Apache-2.0, Nov 2026) is popular but 26.4B params — out of scope.

## Exact download details for the top picks (GGUF repo, filenames, sizes, SHA256, chat template, context)

### Takeaway
All values below were fetched from `https://huggingface.co/api/models/{repo}/tree/main` (size + `lfs.oid` = SHA256) and `?expand[]=gguf` (architecture, context length, embedded chat template). Every listed GGUF embeds a chat template. URL format: `https://huggingface.co/{repo}/resolve/main/{file}` (pin to the commit SHA instead of `main` for reproducibility: `.../resolve/{sha}/{file}`).

### Cited Findings

**#1 Qwen3.5-4B — repo `unsloth/Qwen3.5-4B-GGUF`** (commit `e87f176479d0855a907a41277aca2f8ee7a09523`, lastModified 2026-03-02; arch `qwen35`; GGUF context_length 262144; chat template embedded, 7,816 chars; eos `<|im_end|>`) — [tree API](https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF/tree/main); [gguf API](https://huggingface.co/api/models/unsloth/Qwen3.5-4B-GGUF?expand[]=gguf)
| File | Bytes | SHA256 |
|---|---|---|
| Qwen3.5-4B-Q4_K_M.gguf | 2,740,937,888 (2.55 GiB) | 00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4 |
| Qwen3.5-4B-Q5_K_M.gguf | 3,143,656,608 | 8814232b85594dcd46c50e5b8b29324a7efe9e746edbe8a3d1df3d3fce7aad39 |
| Qwen3.5-4B-Q8_0.gguf | 4,482,403,488 | 10cc391b403021dd11c614679d2fd92f611c3681d29e29651b717316965d61e1 |
| Qwen3.5-4B-Q4_0.gguf | 2,583,221,408 | 298fcb5fe7a77ccc79745ae24751560c5ac56874caff4bb39b1f2055bd72b8bb |
- URL: `https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf`
- Alternative `bartowski/Qwen_Qwen3.5-4B-GGUF`: `Qwen_Qwen3.5-4B-Q4_K_M.gguf` 3,013,027,808 bytes, SHA256 13c16f426047e2de38cd075bdade4a7bcbc8c774384876f677740cda65f8a983; Q5_K_M 3,443,763,168 (21c4643259ce62ffd979848e5819ce03823fd9e9902279ab54cc0d572d83d33e); Q8_0 4,622,131,168 (5c74c0ede371924357dff0cb6ba145bd67208b9b2389ded681adfff3f7608db7) — [bartowski tree API](https://huggingface.co/api/models/bartowski/Qwen_Qwen3.5-4B-GGUF/tree/main)

**#2 Qwen3-4B-Instruct-2507 — repo `unsloth/Qwen3-4B-Instruct-2507-GGUF`** (commit `a06e946bb6b655725eafa393f4a9745d460374c9`; arch `qwen3`; context 262144; chat template embedded, 4,051 chars; eos `<|im_end|>`) — [tree API](https://huggingface.co/api/models/unsloth/Qwen3-4B-Instruct-2507-GGUF/tree/main); [gguf API](https://huggingface.co/api/models/unsloth/Qwen3-4B-Instruct-2507-GGUF?expand[]=gguf)
| File | Bytes | SHA256 |
|---|---|---|
| Qwen3-4B-Instruct-2507-Q4_K_M.gguf | 2,497,281,120 (2.33 GiB) | 3605803b982cb64aead44f6c1b2ae36e3acdb41d8e46c8a94c6533bc4c67e597 |
| Qwen3-4B-Instruct-2507-Q5_K_M.gguf | 2,889,514,080 | 5bde5e9d883622acb02bf77fe7dcbc56a8b9a9ad4be78a72ca23a532658b4ecb |
| Qwen3-4B-Instruct-2507-Q8_0.gguf | 4,280,405,600 | 391c1e410fd9f4cf2de2b510273b56a84c19ce18f4fa3bfb3774031dac4ef068 |
- URL: `https://huggingface.co/unsloth/Qwen3-4B-Instruct-2507-GGUF/resolve/main/Qwen3-4B-Instruct-2507-Q4_K_M.gguf`
- Alternative `bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF`: Q4_K_M `Qwen_Qwen3-4B-Instruct-2507-Q4_K_M.gguf` 2,497,280,736 bytes, 2fde00ce69dd4899c70d020845e2638353015bba0fdf161b3eb965f2bca4464e; Q5_K_M 2,889,513,696 (66713ce35a58a82fe87642d4ec13425bf9b9a46800fff5c49a665ef5701439dc); Q8_0 4,280,405,216 (260b5b5b6ad73e44df81a43ea1f5c11c37007b6bac18eb3cd2016e8667c19662) — [bartowski tree API](https://huggingface.co/api/models/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF/tree/main)

**#3 Granite-4.2-3B — official repo `ibm-granite/granite-4.2-3b-GGUF`** (commit `c40945d71cd90f249a56985e8155551a9188dc30`, lastModified 2026-09-02; arch `granite`; context 131072; chat template embedded, 9,013 chars; bos `<s>`, eos `<|im_end|>`) — [tree API](https://huggingface.co/api/models/ibm-granite/granite-4.2-3b-GGUF/tree/main); [gguf API](https://huggingface.co/api/models/ibm-granite/granite-4.2-3b-GGUF?expand[]=gguf)
| File | Bytes | SHA256 |
|---|---|---|
| granite-4.2-3b-Q4_K_M.gguf | 2,244,011,552 (2.09 GiB) | e0406663965846ae22a403456eb826ccce5f450840491f71952f18a7cb78e7d5 |
| granite-4.2-3b-Q5_K_M.gguf | 2,613,634,592 | 982e797413f842329266a00c2a85ce540bb5c1b65ac4646276bfb9d2886c5efe |
| granite-4.2-3b-Q8_0.gguf | 3,892,651,552 | fbe986738041418e26de9e123ba740cb654931f85bf572a71bd01f9e6b85e53d |
- URL: `https://huggingface.co/ibm-granite/granite-4.2-3b-GGUF/resolve/main/granite-4.2-3b-Q4_K_M.gguf`

**Optional "quality" / "low-RAM" tiers**
- `unsloth/Qwen3.5-9B-GGUF` (commit 3885219b6810b007914f3a7950a8d1b469d598a5, ctx 262144, template embedded): Q4_K_M `Qwen3.5-9B-Q4_K_M.gguf` 5,680,522,464 bytes, 03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8; Q5_K_M 6,577,841,376 (dc2a39aef291f91a9116ad214058da0d86eb648743a124bd8c333787c4b9c91c); Q8_0 9,527,502,048 (809626574d0cb43d4becfa56169980da2bb448f2299270f7be443cb89d0a6ae4) — [tree API](https://huggingface.co/api/models/unsloth/Qwen3.5-9B-GGUF/tree/main)
- `ibm-granite/granite-4.2-8b-GGUF` (commit 40810e10af3567962da08f06a982d795f4238bd5, ctx 131072, template embedded): Q4_K_M `granite-4.2-8b-Q4_K_M.gguf` 5,347,917,952 bytes, 16a9369d0805f80b7377d25d87f937a90c05dc04ad79173a52001e42c9aab311; Q5_K_M 6,253,887,616 (074ac7ee98b1703674657a65051caebe188d543656e0ad71eb1f6bb3ae063407); Q8_0 9,345,613,952 (fb66ad5750680c77c76b9dc095961375f14fc88ba15fd5fc084ef6e6701bad77) — [tree API](https://huggingface.co/api/models/ibm-granite/granite-4.2-8b-GGUF/tree/main)
- `unsloth/Qwen3.5-2B-GGUF`: Q4_K_M `Qwen3.5-2B-Q4_K_M.gguf` 1,280,835,840 bytes, aaf42c8b7c3cab2bf3d69c355048d4a0ee9973d48f16c731c0520ee914699223; Q5_K_M 1,435,238,656 (1885b3a9195f8cc09da9a7a7a75afdc1e8d5cbf9fc4a499c3961dddea37098ac); Q8_0 2,012,012,800 (1b04acba824817554f4ce23639bc8495ff70453b8fcb047900c731521021f2c1) — [tree API](https://huggingface.co/api/models/unsloth/Qwen3.5-2B-GGUF/tree/main)
- Others for reference: `unsloth/gemma-4-E4B-it-GGUF` Q4_K_M 4,977,171,584 bytes (85a896a047553e842f25297ee5b031d64ff30147d9c4af17b1e4b394cd1fab87), ctx 131072; `google/gemma-4-E4B-it-qat-q4_0-gguf` `gemma-4-E4B_q4_0-it.gguf` 5,154,941,280 bytes (676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee); `bartowski/microsoft_Phi-4-mini-instruct-GGUF` Q4_K_M 2,491,874,688 bytes (01999f17c39cc3074afae5e9c539bc82d45f2dd7faa3917c66cbef76fce8c0c2); `mistralai/Ministral-3-3B-Instruct-2512-GGUF` Q4_K_M 2,147,023,008 bytes (9ed150d4367e68df0ac8e1540f6ddc65b42d0ee26378329d1ecbca60f93fc5f8) — [unsloth gemma tree](https://huggingface.co/api/models/unsloth/gemma-4-E4B-it-GGUF/tree/main); [google QAT tree](https://huggingface.co/api/models/google/gemma-4-E4B-it-qat-q4_0-gguf/tree/main); [bartowski Phi tree](https://huggingface.co/api/models/bartowski/microsoft_Phi-4-mini-instruct-GGUF/tree/main); [Mistral tree](https://huggingface.co/api/models/mistralai/Ministral-3-3B-Instruct-2512-GGUF/tree/main)

**SHA256 is also available from the resolve endpoint itself**
- A HEAD to `https://huggingface.co/{repo}/resolve/main/{file}` returned `302` with `X-Linked-Size: 2740937888` and `X-Linked-ETag: "00fe7986…d61e1"` (identical to the tree API `lfs.oid`), plus `X-Repo-Commit` — observed directly against unsloth/Qwen3.5-4B-GGUF and ibm-granite/granite-4.2-3b-GGUF on 2026-12-02 — [resolve URL](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf)

### Inferences
- Hard-code `(repo, commit, file, size, sha256)` in the app's model manifest; use the commit-pinned URL so a repo re-upload can never silently change the bytes you verify against.
- Thinking control in llama.cpp: because the chat templates are embedded Jinja templates that read `enable_thinking`, pass `chat_template_kwargs: {"enable_thinking": false}` per request to llama-server (or the server's `--chat-template-kwargs` / `--reasoning-budget 0` options) — option names are from general llama.cpp knowledge and were not re-verified this session. If you drive llama.cpp directly (e.g. via Rust bindings) and render the prompt yourself, the non-thinking Qwen render is the assistant turn prefixed with an empty `<think>\n\n</think>\n\n` block. Always strip any `<think>…</think>` that leaks anyway.
- Qwen3-4B-Instruct-2507 removes this whole class of bugs, which is why it is a strong default if testing time is short.

### Gaps
- The bytes-to-GB conversions are computed (÷1024³); everything else is as returned by the API.
- I did not open the embedded Jinja chat templates to confirm the exact empty-think prefix string for `qwen35`.

## Expected speed on Core Ultra 9 185H (CPU and Arc iGPU via llama.cpp Vulkan) and RAM needs

### Takeaway
No published llama.cpp **Vulkan** benchmark for the 185H's Arc iGPU was found. Measured Ollama numbers on a 185H show ~11 tok/s generation for 4–5 GB (7–8B Q4) models on CPU and ~12.6–14.8 tok/s on the iGPU (IPEX-LLM/SYCL), and ~25 tok/s for a 1.6 GB model on CPU. Since decode speed scales roughly inversely with file size (memory-bandwidth bound), expect roughly 15–22 tok/s for the 2.2–2.7 GB 3–4B Q4_K_M picks on CPU, with the iGPU only modestly faster.

### Cited Findings
- Core Ultra 9 185H, Ollama **CPU** eval (generation) tok/s: dolphin-phi 2.7B (1.6 GB) ≈25.5; openchat 7B (4.1 GB) ≈11.1; dolphin3 8B (4.9 GB) ≈10.8; phi3 14B (7.9 GB) ≈6.1. Prompt eval (warm runs) ≈745–785 tok/s for 2.7B, ≈275–325 tok/s for 7–8B. Machine had ~128 GB RAM. Quantization not stated (Ollama defaults are typically Q4) — [liutyi wiki, 185H CPU vs GPU](https://wiki.liutyi.info/x/ZwA7Cw)
- Same 185H, **iGPU via Ollama + Intel IPEX-LLM (SYCL)**: openchat 7B ≈14.8 tok/s, dolphin3 8B ≈12.6 tok/s, dolphin-phi 2.7B ≈21.7 tok/s (slower than CPU for the small model), prompt eval ≈361–373 tok/s for 7–8B — [liutyi wiki](https://wiki.liutyi.info/x/ZwA7Cw)
- Core Ultra 5 125H (same Meteor Lake family, Arc 112EU, 64 GB DDR5-5600 dual-channel), Ollama Q4_K_M 8K ctx: llama3.1:8b 9.76 tok/s CPU vs 12.69 iGPU; qwen2.5:7b 10.26 CPU vs 13.06 iGPU; full iGPU performance needs ≥16 GB dual-channel memory — [nikolasent iGPU benchmark](https://nikolasent.github.io/hardware/deeplearning/2025/02/09/iGPU-Benchmark-VLM.html)
- A Lunar Lake (Core Ultra 7 258V / Arc 140V) user reported instability, performance regressions and memory corruption with llama.cpp's Vulkan backend (search-result summary of the issue; not opened in full) — [llama.cpp issue #18946](https://github.com/ggml-org/llama.cpp/issues/18946)
- The community Vulkan performance thread for llama.cpp exists but no 185H entry was surfaced — [llama.cpp discussion #10879](https://github.com/ggml-org/llama.cpp/discussions/10879)

### Inferences
- Rough decode estimates on the 185H CPU (scaling the measured ~11 tok/s @ ~4.5 GB and ~25 tok/s @ 1.6 GB by file size):
  - Granite-4.2-3B Q4_K_M (2.24 GB): ~18–22 tok/s
  - Qwen3-4B-Instruct-2507 Q4_K_M (2.50 GB): ~16–20 tok/s
  - Qwen3.5-4B Q4_K_M (2.74 GB): ~15–19 tok/s (hybrid architecture may change this either way)
  - Qwen3.5-2B Q4_K_M (1.28 GB): ~28–35 tok/s
  - 8–9B Q4_K_M (5.3–5.7 GB): ~8–10 tok/s
  - Prompt processing on CPU for 3–4B: very roughly 400–600 tok/s — so a 1,500-token system+context prompt costs ~3 s; cache the system prompt (llama.cpp prompt cache / `cache_prompt`) to avoid paying it per turn.
- Arc iGPU (Vulkan): expect the main benefit in prompt processing and lower CPU load rather than large decode gains (both share the same LPDDR5x bandwidth). Treat Vulkan as opt-in with CPU fallback, and benchmark with `llama-bench -ngl 99` on the target machine.
- Threads: for decode, use the 6 P-cores (≈6–8 threads); using all 22 threads including E/LP-E cores usually doesn't help bandwidth-bound decode.
- RAM: model file size + KV cache + ~0.3–0.5 GB runtime. For a standard-attention 4B (e.g. Qwen3-4B: 36 layers × 8 KV heads × 128 dim, f16) KV ≈ 144 KiB/token → ~0.6 GB at 4K ctx, ~1.2 GB at 8K (architecture numbers from general knowledge, not re-fetched). So plan ~3.5–4.5 GB RAM for the 4B picks at 4–8K context, ~3–3.5 GB for Granite-3B, ~7–8 GB for 8–9B. Don't use the models' 128K–262K default context; set `n_ctx` 4096–8192 explicitly or llama.cpp will try to allocate a huge KV cache.

### Gaps
- No llama.cpp Vulkan tok/s numbers for Meteor Lake Arc (185H/155H) were found; the iGPU figures above are Ollama/IPEX-LLM (SYCL), not Vulkan.
- No measured numbers for the specific `qwen35` architecture on CPU.

## Robust large-file download in Rust (ureq 2.x): .part file, progress, Range resume, HF redirects, SHA256, atomic rename

### Takeaway
`huggingface.co/{repo}/resolve/...` answers with a **302** to a **signed, ~1-hour CDN URL** (`us.aws.cdn.hf.co/xet-bridge-us/...`) that supports plain HTTP `Range` (verified `206 Partial Content` with `Content-Range`). No auth, no Xet client and no special headers are required for public repos. Resolve the redirect yourself on every (re)attempt, resume with `Range: bytes={len}-`, stream into a `.part` file, verify SHA256, `sync_all`, then rename.

### Cited Findings
- Live behaviour on 2026-12-02 (unauthenticated HEAD/GET with a generic User-Agent):
  - `HEAD https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf` → `302`, `Location: https://us.aws.cdn.hf.co/xet-bridge-us/...`, `X-Linked-Size`, `X-Linked-ETag` (= SHA256), `X-Xet-Hash`, `X-Repo-Commit`, `Accept-Ranges: bytes`, and header `X-HF-Warning: unauthenticated; ... Please set a HF_TOKEN to enable higher rate limits and faster downloads.`
  - Rate-limit headers: `RateLimit-Policy: "fixed window";"resolvers";q=3000;w=300` and `RateLimit: "resolvers";r=2987;t=115` (i.e. 3,000 resolve requests per 300 s window for this client).
  - The signed CDN URL carries `Expires`, `Policy`, `Signature`, `Key-Pair-Id` query params; `Expires` was ≈1 hour after the request time.
  - `GET <cdn url>` with `Range: bytes=1000-1099` → `206`, `Content-Range: bytes 1000-1099/2740937888`, `Content-Length: 100`, `Accept-Ranges: bytes`, `ETag` = xet hash (not the SHA256).
  - Source: direct requests to [the resolve URL](https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf) and [granite resolve URL](https://huggingface.co/ibm-granite/granite-4.2-3b-GGUF/resolve/main/granite-4.2-3b-Q4_K_M.gguf)
- ureq 2.x `AgentBuilder`: redirects default `5`; "Set to `0` to avoid redirects and instead get a response object with the 3xx status code"; `redirect_auth_headers` defaults to `Never`; `timeout_connect` default 30 s; `timeout_read` default "no timeout... requests may block forever"; overall `timeout()` covers "DNS resolution, connection time, redirects, and reading the response body" (so it must NOT be used for multi-GB bodies); default User-Agent `ureq/[VERSION]` — [ureq 2.12.1 AgentBuilder docs](https://docs.rs/ureq/2.12.1/ureq/struct.AgentBuilder.html)
- ureq 2.x `Response`: `into_reader()` has no built-in cap (stops at Content-Length); `into_string()` errors above 10 MB; `header()` returns `None` if missing; `get_url()` gives the final URL after redirects — [ureq 2.12.1 Response docs](https://docs.rs/ureq/2.12.1/ureq/struct.Response.html)

### Inferences (implementation guidance)
- **Why resolve manually** (`redirects(0)`): you get `X-Linked-Size`/`X-Linked-ETag` from the hub response for a free size/hash cross-check, you control which headers go to the CDN, and you re-resolve on each retry because the signed URL expires after ~1 h (a resume after a long sleep/hibernate would otherwise get 403).
- ureq 2.x returns 4xx/5xx as `Err(ureq::Error::Status(code, response))` (general ureq 2 behaviour; the Error page wasn't fetched). Treat `416 Range Not Satisfiable` as "the .part is already complete → go verify".
- If you send `Range` and get `200` instead of `206`, the server ignored the range: truncate the `.part` and restart from 0. If `206`, check that `Content-Range` starts with `bytes {offset}-`.
- Total size for progress = `offset + Content-Length` of the 206 response (Content-Length is the *remaining* bytes), or just use the manifest size.
- Hashing: simplest robust approach is to hash the whole `.part` after download (2–4.5 GB with `sha2` typically takes a few seconds; enable `sha2`'s `asm` feature or rely on SHA-NI detection where available). Alternative: re-hash existing bytes at resume and continue the same `Sha256` state while streaming.
- On mismatch, delete the `.part` (don't resume a corrupt file) and retry once from 0.
- Atomic finish: `file.sync_all()` → drop handle → `std::fs::rename(part, final)`. On Windows, Rust's `rename` replaces an existing destination (uses `MoveFileExW` with replace-existing; stated from Rust std docs knowledge, not re-fetched). Keep `.part` in the same directory as the final file so the rename stays on one volume.
- Set a descriptive `User-Agent` (e.g. `SysForge/1.2 (model-downloader)`) — HF does not require one for public repos, but it avoids looking like a generic bot. No `Authorization` header needed; an optional user-provided HF token would raise rate limits.
- Check free disk space ≥ size + margin before starting; hold the model in `%LOCALAPPDATA%\SysForge\models\`.

**Reference implementation sketch (ureq 2.x, sha2 0.10, hex)**
```rust
// Cargo.toml: ureq = "2", sha2 = "0.10", hex = "0.4"
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub struct ModelSpec<'a> {
    pub repo: &'a str,      // "unsloth/Qwen3-4B-Instruct-2507-GGUF"
    pub revision: &'a str,  // commit sha, e.g. "a06e946bb6b655725eafa393f4a9745d460374c9"
    pub file: &'a str,      // "Qwen3-4B-Instruct-2507-Q4_K_M.gguf"
    pub size: u64,          // 2_497_281_120
    pub sha256: &'a str,    // "3605803b...e597" (lowercase hex)
}

#[derive(Debug)]
pub enum DlError { Http(String), Io(io::Error), Hash { expected: String, got: String }, Cancelled }
impl From<io::Error> for DlError { fn from(e: io::Error) -> Self { DlError::Io(e) } }

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)                                // resolve HF -> CDN ourselves
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(60))       // per-read stall timeout; NO overall .timeout()
        .user_agent("SysForge/1.0 (model-downloader)")
        .build()
}

/// HEAD the hub URL; returns (signed CDN url, linked size, linked sha256).
fn resolve(agent: &ureq::Agent, spec: &ModelSpec) -> Result<(String, Option<u64>, Option<String>), DlError> {
    let url = format!("https://huggingface.co/{}/resolve/{}/{}", spec.repo, spec.revision, spec.file);
    let resp = agent.head(&url).call().map_err(|e| DlError::Http(e.to_string()))?;
    let size = resp.header("X-Linked-Size").and_then(|s| s.parse().ok());
    let etag = resp.header("X-Linked-ETag").map(|s| s.trim_matches('"').to_ascii_lowercase());
    match resp.status() {
        301 | 302 | 303 | 307 | 308 => {
            let loc = resp.header("Location").ok_or_else(|| DlError::Http("redirect without Location".into()))?;
            // Location may be relative for small non-LFS files; join if needed.
            let loc = if loc.starts_with("http") { loc.to_string() } else { format!("https://huggingface.co{loc}") };
            Ok((loc, size, etag))
        }
        200 => Ok((url, size, etag)), // served directly (non-LFS)
        s => Err(DlError::Http(format!("unexpected status {s}"))),
    }
}

pub fn download(spec: &ModelSpec, dest: &Path, cancel: &AtomicBool,
                mut progress: impl FnMut(u64, u64)) -> Result<(), DlError> {
    if dest.exists() && verify(dest, spec.sha256).is_ok() { return Ok(()); }
    let part = dest.with_extension("gguf.part");
    let agent = agent();
    let mut attempt = 0u32;
    loop {
        attempt += 1;
        match try_once(&agent, spec, &part, cancel, &mut progress) {
            Ok(()) => break,
            Err(DlError::Cancelled) => return Err(DlError::Cancelled),
            Err(e) if attempt < 8 => {
                eprintln!("download attempt {attempt} failed: {e:?}; retrying");
                std::thread::sleep(Duration::from_secs((1u64 << attempt.min(5)).min(30)));
            }
            Err(e) => return Err(e),
        }
    }
    // Verify, then atomic rename.
    if let Err(e) = verify(&part, spec.sha256) { let _ = fs::remove_file(&part); return Err(e); }
    File::open(&part)?.sync_all()?;
    fs::rename(&part, dest)?;
    Ok(())
}

fn try_once(agent: &ureq::Agent, spec: &ModelSpec, part: &Path, cancel: &AtomicBool,
            progress: &mut impl FnMut(u64, u64)) -> Result<(), DlError> {
    let (cdn_url, linked_size, linked_sha) = resolve(agent, spec)?;     // re-resolve every attempt (URL expires ~1h)
    if let Some(s) = linked_size { if s != spec.size { return Err(DlError::Http(format!("size changed upstream: {s}"))); } }
    if let Some(h) = &linked_sha { if h != spec.sha256 { return Err(DlError::Http("sha256 changed upstream".into())); } }

    let mut offset = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if offset > spec.size { fs::remove_file(part)?; offset = 0; }
    if offset == spec.size { return Ok(()); }

    let mut req = agent.get(&cdn_url);
    if offset > 0 { req = req.set("Range", &format!("bytes={offset}-")); }
    let resp = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(416, _)) => return Ok(()),          // already complete; verify will decide
        Err(e) => return Err(DlError::Http(e.to_string())),
    };
    let mut file = OpenOptions::new().create(true).write(true).open(part)?;
    match resp.status() {
        206 => {
            let cr = resp.header("Content-Range").unwrap_or("");
            if !cr.starts_with(&format!("bytes {offset}-")) {
                return Err(DlError::Http(format!("bad Content-Range: {cr}")));
            }
        }
        200 => { offset = 0; file.set_len(0)?; }                    // server ignored Range: restart
        s => return Err(DlError::Http(format!("unexpected status {s}"))),
    }
    use std::io::Seek;
    file.seek(io::SeekFrom::Start(offset))?;
    let mut w = BufWriter::with_capacity(1 << 20, file);
    let mut r = resp.into_reader().take(spec.size - offset);          // never write past expected size
    let mut buf = vec![0u8; 256 * 1024];
    let mut done = offset;
    let mut last = Instant::now();
    loop {
        if cancel.load(Ordering::Relaxed) { w.flush()?; return Err(DlError::Cancelled); }
        let n = r.read(&mut buf)?;
        if n == 0 { break; }
        w.write_all(&buf[..n])?;
        done += n as u64;
        if last.elapsed() >= Duration::from_millis(200) { progress(done, spec.size); last = Instant::now(); }
    }
    w.flush()?;
    w.get_ref().sync_data()?;
    progress(done, spec.size);
    if done != spec.size { return Err(DlError::Http(format!("short read: {done}/{}", spec.size))); }
    Ok(())
}

fn verify(path: &Path, expected_hex: &str) -> Result<(), DlError> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop { let n = f.read(&mut buf)?; if n == 0 { break; } h.update(&buf[..n]); }
    let got = hex::encode(h.finalize());
    if got.eq_ignore_ascii_case(expected_hex) { Ok(()) }
    else { Err(DlError::Hash { expected: expected_hex.into(), got }) }
}
```
- Notes on the sketch: `take()` bounds the body per ureq's own advice about untrusted lengths; flushing on cancel keeps the `.part` resumable; run `download` on a worker thread and marshal `progress` to the UI; consider a single-instance lock file so two app instances don't write the same `.part`.

### Gaps
- I did not fetch ureq's `Error` enum page or its redirect implementation to confirm which request headers (e.g. `Range`) ureq 2.x forwards when it follows redirects itself — the manual-redirect design above sidesteps this.
- HF's documented download rate limits for unauthenticated users beyond the observed `RateLimit-Policy` header were not looked up; the observed values were q=3000 per 300 s for "resolvers".
- Whether HF might in future require the Xet protocol for some files was not investigated; on 2026-12-02 the xet-bridge CDN served plain HTTP with Range support.

## Prompting small models to stay grounded (short system prompt, few-shot, explicit action format)

### Takeaway
Use non-thinking mode, the vendor's non-thinking sampling settings (lower temperature for tag output), a short system prompt that injects only the relevant diagnostics + the whitelist of tweak IDs, one or two few-shot examples showing the exact `[[tweak:id]]` format, and validate/strip anything outside the whitelist in Rust. Where possible, constrain the action part with a llama.cpp grammar.

### Cited Findings
- Qwen's recommended non-thinking sampling: `temperature=0.7, top_p=0.8, top_k=20, min_p=0.0, presence_penalty=1.5` — [Qwen3.5-4B card](https://huggingface.co/Qwen/Qwen3.5-4B)
- Qwen recommends standardizing output format via prompt instructions for structured answers (e.g. telling the model to put the choice in a JSON `answer` field) — [Qwen3-4B-Instruct-2507 card](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507)
- Granite 4.2 recommends `max_new_tokens` 2048 in non-thinking mode (vs 8192 thinking) and supports a "low-effort" reasoning mode — [granite-4.2-3b card](https://huggingface.co/ibm-granite/granite-4.2-3b)
- SmolLM3: a `/no_think` flag in the system prompt overrides the `enable_thinking` kwarg; tool calls are emitted as JSON inside `<tool_call>` tags — [SmolLM3-3B card](https://huggingface.co/HuggingFaceTB/SmolLM3-3B)
- LFM3-1.7B's own card says it is "not recommended for agentic coding or complex multi-step reasoning" and advises retrieval for knowledge-heavy tasks — illustrating that ≤2B models need grounding context — [LFM3-1.7B card](https://huggingface.co/LiquidAI/LFM3-1.7B)

### Inferences (recommended pattern)
- **System prompt (~150–250 tokens)**: role ("You are Jarvis, the assistant inside SysForge, a Windows maintenance app"), hard rules ("Answer in ≤5 short sentences or bullet points. Only use facts in SYSTEM STATE. If unsure, say so. Never invent commands, registry paths or tweak IDs."), and the action protocol ("To recommend an action, write `[[tweak:ID]]` on its own line, using only IDs from AVAILABLE TWEAKS.").
- **Inject context, don't rely on model knowledge**: a compact `SYSTEM STATE` block (OS build, free disk, top startup items, recent errors) and an `AVAILABLE TWEAKS` list of `id — one-line description` filtered to the ~10–20 most relevant (small models degrade with long lists).
- **Few-shot**: 1–2 short user/assistant pairs demonstrating a concise answer ending in `[[tweak:disable_startup_app]]`, and one example where the right answer is "I don't have data on that" with no tag.
- **Sampling for this use**: temperature ~0.3–0.5 (lower than Qwen's general 0.7) for consistent tags; keep top_p 0.8/top_k 20; cap `n_predict` ~300–400 tokens.
- **Validation in Rust**: regex `\[\[tweak:([a-z0-9_]+)\]\]`, drop IDs not in the whitelist, strip any `<think>…</think>`, and render tags as buttons that still require user confirmation before running a tweak.
- **Constrained decoding**: llama.cpp supports GBNF grammars / JSON-schema constraints; a JSON shape like `{"answer": "...", "actions": ["id", ...]}` with an enum of allowed IDs makes invalid IDs impossible (llama.cpp grammar support stated from general knowledge, not re-fetched this session).
- Keep multi-turn history short (last 4–6 turns) and re-inject the system state each turn; with n_ctx 4096–8192 this keeps prompt-processing time low on CPU.

### Gaps
- No controlled study was found comparing tag-format adherence of these specific small models; recommend an internal eval set of ~50 Windows-troubleshooting prompts with expected tweak IDs to choose between the top 3.
