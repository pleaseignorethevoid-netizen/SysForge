# Local LLM runtimes for a Rust egui/eframe Windows app (MSVC, Core Ultra 9 185H / Arc iGPU / NPU), as of 2026-12-02

Method note: versions, activity dates and licenses were pulled live from the crates.io API and GitHub API on 2026-12-02. llama-cpp-2 API details were checked against the extracted source of the published 0.1.161 crate and against `main` (0.1.162, not yet published). Claims marked "(background knowledge, not re-verified)" come from prior knowledge rather than a source fetched in this session. The report writer should keep that caveat.

## Q1. Comparison of Rust options (version, maintenance, license, build requirements, Intel GPU/NPU, features)

### Takeaway
**llama-cpp-2 (utilityai/llama-cpp-rs) is the clear in-process choice.** It is current (0.1.161, published 2026-11-03), pinned to the newest llama.cpp, and dual-licensed MIT/Apache-2.0. It loads GGUF directly, applies the model's chat template, supports grammar/JSON-schema output, and has a `vulkan` feature for the Arc iGPU. A bundled `llama-server.exe` sidecar is the low-build-risk fallback.

Ruled out:
- **edgenai `llama_cpp`:** abandoned since 2024.
- **candle and mistral.rs:** no Intel GPU path; their GPU backends are CUDA and Metal.
- **kalosm:** its crates.io release is stale.
- **ort / onnxruntime-genai:** no first-party Rust GenAI crate.

**NPU use is realistic only through OpenVINO.** Two routes: the `openvino-genai` crate, or llama.cpp's new OpenVINO backend. Both were validated on Lunar Lake/Panther Lake, not on Meteor Lake.

### Comparison table (facts sourced in Cited Findings below)

| Option | Latest (2026-12-02) | Activity | License | Windows/MSVC build needs | Intel Arc iGPU | NPU | GGUF + chat template | Grammar/JSON | Notes |
|---|---|---|---|---|---|---|---|---|---|
| **llama-cpp-2** (utilityai) | 0.1.161 (2026-11-03); main = 0.1.162 | Releases every 1–3 weeks; repo pushed 2026-12-01 | MIT OR Apache-2.0 | CMake + MSVC (via `cmake` crate). 0.1.161 also needs libclang (bindgen ^0.72.1). Main drops bindgen. `vulkan` needs `VULKAN_SDK` set. | `vulkan` feature (also `opencl`, `cuda`, `rocm`) | No direct feature. Could use llama.cpp's OpenVINO backend via `system-ggml`/`GGML_*` env passthrough (unverified). | Yes: `model.chat_template(None)` + `apply_chat_template` | Yes: `LlamaSampler::grammar`, `json_schema_to_grammar` (`common` feature), `llguidance` feature | Not semver; API breaks often |
| **llama_cpp** (edgenai) | 0.3.2 (2024-04-29) | Repo last pushed 2024-06-05; stale | MIT OR Apache-2.0 (crate) | CMake/bindgen era | Old Vulkan | No | Old llama.cpp; lacks new architectures | — | **Do not use** |
| **candle** (HF) | candle-core / candle-transformers 0.11.1 (2026-10-31) | Very active (21.5k stars, pushed 2026-12-01) | MIT OR Apache-2.0 | Pure Rust, no CMake | No Intel GPU backend (CUDA/Metal in README) | No | Quantized GGUF examples exist; no automatic template | Manual | CPU-only on this box |
| **mistral.rs** | crates.io `mistralrs` 0.8.1 (2026-04-02); GitHub release v0.9.5 (2026-10-19) | Active | MIT | Pure Rust plus optional CUDA/MKL | No Intel GPU path (README lists CUDA, Metal, MKL, Accelerate) | No | GGUF; auto-detects chat template | Yes: grammar-enforced tool calling | crates.io lags GitHub by about 6 months |
| **kalosm** (floneum) | 0.4.0 (2025-02-09) | GitHub active (pushed 2026-11-24) but no crates release in about 22 months | MIT/Apache-2.0 | candle-based | No Intel GPU | No | — | Structured generation | crates.io release stale |
| **ort + onnxruntime-genai** | `ort` 2.0.0-rc.15 (2026-10-19), still RC | ort active | MIT OR Apache-2.0 | Downloads ORT binaries | DirectML EP (background knowledge) | — | No ORT-GenAI Rust crate on crates.io | — | Would need hand-written FFI to GenAI |
| **openvino / openvino-genai** (intel/openvino-rs) | 0.11.2 (2026-11-24) for both | Active | Apache-2.0 | Needs the OpenVINO runtime DLLs (about 100 MB+) | Yes (GPU plugin) | **Yes** (NPU plugin; static-shape LLM pipeline) | Uses OpenVINO IR models (optimum-cli export), not GGUF | — | "High-level bindings for OpenVINO GenAI" (LLM, VLM, Whisper) |
| **llama.cpp OpenVINO backend** (`GGML_OPENVINO`) | In llama.cpp b12921; prebuilt `win-openvino-2026.4.1-x64.zip` | Active | MIT | OpenVINO runtime + VS Build Tools + Ninja | Yes | **Yes**, with Q4_K_M GGUF | GGUF | Same as llama.cpp | Validated on Lunar/Panther Lake only |
| **llama-server sidecar** (prebuilt) | b12921 (2026-12-02); tagged releases e.g. v1.1.0 (2026-11-26) | Several builds per day | MIT | **None**: download the zip | `win-vulkan-x64.zip` (36.3 MB) | `win-openvino` zip | Full Jinja templates (background knowledge) | `json_schema` / `response_format` (background knowledge) | OpenAI-compatible HTTP |
| **llamafile** | 0.10.6 (2026-09-15) | Pushed 2026-12-01 | GitHub reports NOASSERTION (mixed license) | None | Vulkan support status not verified | No | GGUF | — | Single-file server alternative |

### Cited Findings

**llama-cpp-2 (utilityai)**
- The newest version is 0.1.161, published 2026-11-03T16:26. Earlier releases were 0.1.160 (2026-10-15), 0.1.159 (2026-10-07), 0.1.158 (2026-09-30) and 0.1.157 (2026-09-22), so a new version ships every 1–3 weeks. License: MIT OR Apache-2.0. — [crates.io API llama-cpp-2](https://crates.io/crates/llama-cpp-2)
- Features in 0.1.161:
  - `android-shared-stdcxx`, `android-static-stdcxx`, `common`, `cuda`, `cuda-no-vmm`
  - `default` = [`openmp`, `android-shared-stdcxx`, `common`]
  - `dynamic-backends`, `dynamic-link`, `llguidance`, `metal`, `mkl`, `mtmd`, `opencl`, `openmp`, `rocm`, `sampler`
  - `static-openmp`, `static-stdcxx`, `system-ggml`, `system-ggml-static`, `vulkan`, `webgpu`
  - Source: [crates.io llama-cpp-2](https://crates.io/crates/llama-cpp-2)
- **There is no feature named `static`.** Static linking is the default: `BUILD_SHARED_LIBS` is OFF unless the `dynamic-link` feature is on or `LLAMA_BUILD_SHARED_LIBS=1` is set.
  - A static MSVC CRT is opt-in through `LLAMA_STATIC_CRT=1`, which calls `config.static_crt(...)`. The default is false.
  - Source: [llama-cpp-sys-2 build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)
- The `common` feature is on by default. It enables the JSON-schema-to-grammar API, which is backed by llama.cpp's `common/` static library. A Cargo.toml comment says turning it off "drops `libcommon.a` (~14 MB)" from the link line. — [llama-cpp-2 Cargo.toml (main)](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-2/Cargo.toml)
- Build dependencies of the published llama-cpp-sys-2 0.1.161: **bindgen ^0.72.1**, cc ^1.2.61, **cmake ^0.1**, find_cuda_helper, glob, walkdir. — [crates.io llama-cpp-sys-2 0.1.161 dependencies](https://crates.io/api/v1/crates/llama-cpp-sys-2/0.1.161/dependencies)
- On `main` (0.1.162, unpublished), the build-dependencies no longer include bindgen: only cc, cmake, find_cuda_helper, glob, walkdir.
  - Pre-generated bindings now ship in `llama-cpp-sys-2/src/` (`llama.rs`, `ggml.rs`, …).
  - A `generate-bindings` workspace member was added.
  - Sources: [llama-cpp-sys-2 Cargo.toml (main)](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/Cargo.toml); [repo root Cargo.toml](https://github.com/utilityai/llama-cpp-rs/blob/main/Cargo.toml)
- MSVC handling in build.rs:
  - Adds `/EHsc`.
  - In Release, RelWithDebInfo and MinSizeRel, it re-injects `/O2 /DNDEBUG /Ob2`. This works around cmake-rs issue #240, where debug Rust builds compiled llama.cpp unoptimized ("This fixes CPU inference performance when part of a Rust debug build").
  - Forwards any `CMAKE_*` and `GGML_*` environment variables into CMake.
  - Sets `GGML_NATIVE` OFF unless `target-cpu=native` is used.
  - Source: [build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)
- Vulkan on Windows in build.rs:
  - With the `vulkan` feature, it defines `GGML_VULKAN=ON`. It then does `env::var("VULKAN_SDK").expect("Please install Vulkan SDK and ensure that VULKAN_SDK env variable is set")` and links `vulkan-1` from `%VULKAN_SDK%\Lib`.
  - On MSVC it also sets `TrackFileAccess=false` and adds `/FS`. This works around "FileTracker : error FTK1011" because Vulkan builds "easily exceed the default PATH_MAX on windows".
  - Source: [build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)
- The README describes the crate as aiming to stay current with llama.cpp. It is intentionally thin and close to raw bindings, and **does not meaningfully follow semver**. The repo has about 682 stars and was last pushed 2026-12-01. — [utilityai/llama-cpp-rs](https://github.com/utilityai/llama-cpp-rs); [GitHub API](https://api.github.com/repos/utilityai/llama-cpp-rs)

**edgenai `llama_cpp`**
- Newest version 0.3.2, last updated 2024-04-29. The repo was last pushed 2024-06-05. — [crates.io llama_cpp](https://crates.io/crates/llama_cpp); [edgenai/llama_cpp-rs](https://github.com/edgenai/llama_cpp-rs)

**candle**
- candle-core and candle-transformers are at 0.11.1 (2026-10-31), license MIT OR Apache-2.0. The repo has 21.5k stars and was pushed 2026-12-01. — [crates.io candle-core](https://crates.io/crates/candle-core); [huggingface/candle](https://github.com/huggingface/candle)
- The README documents CUDA (`Device::new_cuda(0)`, `--features cuda`), WASM, and quantized examples ("Quantized LLaMA", "Quantized Qwen3 MoE" loading GGUF). It mentions no Vulkan, wgpu or Intel GPU backend. — [candle README](https://github.com/huggingface/candle/blob/main/README.md)

**mistral.rs**
- The crates.io `mistralrs` crate is at 0.8.1 (2026-04-02); earlier versions were 0.8.0 (2026-04-02) and 0.7.0 (2026-01-28). — [crates.io mistralrs](https://crates.io/crates/mistralrs)
- GitHub's latest release is v0.9.5 (2026-10-19), so the crates.io crate lags GitHub. — [mistral.rs releases](https://github.com/EricLBuehler/mistral.rs/releases)
- The README lists:
  - Accelerators: CUDA with FlashAttention, Metal, multi-GPU; Python wheels for CUDA, Metal, MKL and Accelerate.
  - Formats: GGUF (2–8 bit), GPTQ, AWQ, HQQ, FP8, BNB.
  - Automatic chat-template detection for GGUF.
  - "Integrated tool calling with grammar enforcement and strict schema mode".
  - It mentions no Vulkan or Intel GPU support.
  - Source: [mistral.rs README](https://github.com/EricLBuehler/mistral.rs/blob/master/README.md)

**kalosm**
- `kalosm` 0.4.0 was released 2025-02-09 and is the newest on crates.io. The floneum repo was still pushed 2026-11-24. — [crates.io kalosm](https://crates.io/crates/kalosm); [floneum/floneum](https://github.com/floneum/floneum)

**ort / onnxruntime-genai**
- `ort` newest is 2.0.0-rc.15 (2026-10-19). There is no stable 2.x yet. — [crates.io ort](https://crates.io/crates/ort)
- No crate named `onnxruntime-genai` exists on crates.io; the API returned not found. The GitHub API returned 404 for `microsoft/onnxruntime-genai`, and a repository search turned up only forks and third-party wrappers. — [crates.io API](https://crates.io/api/v1/crates/onnxruntime-genai); [GitHub search](https://api.github.com/search/repositories?q=onnxruntime-genai+in:name)

**OpenVINO**
- The `openvino` and `openvino-genai` crates are both at 0.11.2 (2026-11-24), license Apache-2.0, repo intel/openvino-rs. The `openvino-genai` description reads "Safe, idiomatic Rust bindings for the OpenVINO GenAI API, providing access to LLM, VLM, and Whisper pipelines". — [crates.io openvino-genai](https://crates.io/crates/openvino-genai); [openvino-genai README](https://github.com/intel/openvino-rs/tree/main/crates/openvino-genai)
- The latest OpenVINO GenAI release is 2026.5.0.0 (2026-11-30). — [openvino.genai releases](https://github.com/openvinotoolkit/openvino.genai/releases)

**llamafile**
- Latest release 0.10.6 (2026-09-15); repo pushed 2026-12-01. The GitHub license field is NOASSERTION. — [Mozilla-Ocho/llamafile](https://github.com/Mozilla-Ocho/llamafile)

### Inferences
- MSVC + VS Build Tools alone is not enough for llama-cpp-2. It also needs CMake: the `cmake` crate shells out to it, and VS Build Tools' "C++ CMake tools for Windows" component bundles one. Published 0.1.161 additionally needs libclang because of bindgen.
- If 0.1.162+ is published without bindgen, the libclang requirement disappears. Check the sys crate's dependency list when upgrading.
- Since the crate doesn't follow semver, pin an exact version (`=0.1.161`) and wrap it behind a small internal trait so upgrades are contained.
- candle, mistral.rs and kalosm would all run CPU-only on this machine because none has an Intel GPU path. That makes them strictly worse than llama.cpp's hand-tuned x86 kernels plus a Vulkan option.

### Gaps
- No libclang or LLVM install docs were fetched this session. The usual setup is `winget install LLVM.LLVM` and then `LIBCLANG_PATH=C:\Program Files\LLVM\bin` (bindgen looks for `libclang.dll` there). This is background knowledge, not re-verified.
- No reproduction of the exact commit that removed `str_to_token` / `AddBos` / `token_to_str` / `is_eog_token`. Only their absence from 0.1.161 was verified.
- Whether candle or kalosm has gained an experimental wgpu/Vulkan backend on GitHub `main` (unreleased) was not checked.
- The current status and location of ONNX Runtime GenAI (repo move or rename) and DirectML's maintenance status were not verified.
- llamafile's Windows Vulkan/GPU support status in 0.10.x was not verified.

## Q2. llama-cpp-2 exact current API (0.1.161) and a complete minimal example

### Takeaway
**The API names in the brief are partly outdated.** In 0.1.161, tokenization, end-of-generation checks and detokenization moved to `model.vocab()`:
- `vocab().tokenize(bytes, add_special, parse_special)`
- `vocab().is_eog(tok)`
- `vocab().token_to_piece(tok, special, lstrip) -> Vec<u8>`

`str_to_token`, `AddBos`, `token_to_str` and `is_eog_token` no longer exist in the 0.1.161 source.

**`apply_chat_template` is not a full Jinja engine.** `model.chat_template(None)` plus `model.apply_chat_template(&tmpl, &msgs, true)` still works, but it calls `llama_chat_apply_template`, which pattern-matches known templates.

### Cited Findings (all verified against the extracted 0.1.161 crate source; mirrors [docs.rs llama-cpp-2 0.1.161](https://docs.rs/llama-cpp-2/0.1.161/llama_cpp_2/) and [crate file](https://static.crates.io/crates/llama-cpp-2/llama-cpp-2-0.1.161.crate))

**Backend, model and context**
- `LlamaBackend::init() -> Result<LlamaBackend, _>`
- `LlamaModel::load_from_file(_: &LlamaBackend, path: impl AsRef<Path>, params: &LlamaModelParams) -> Result<Self, LlamaModelLoadError>`
- `LlamaModelParams` builder methods:
  - `with_n_gpu_layers(u32)`, `with_main_gpu(i32)`, `with_split_mode(LlamaSplitMode)`, `with_devices(&[usize]) -> Result`
  - `with_use_mmap(bool)`, `with_use_mlock(bool)`, `with_vocab_only(bool)`
  - `with_progress_callback(FnMut(f32)->bool + 'static)`. Useful for an egui load progress bar.
- `LlamaContextParams` builder methods:
  - `with_n_ctx(Option<NonZeroU32>)`. It takes an Option of NonZeroU32, not a plain u32.
  - `with_n_batch(u32)`, `with_n_ubatch(u32)`, `with_n_threads(i32)`, `with_n_threads_batch(i32)`
  - `with_flash_attention_policy(..)`, `with_type_k/with_type_v(KvCacheType)`, `with_offload_kqv(bool)`
- `model.new_context(&backend, ctx_params) -> Result<LlamaContext<'_>, _>`

**Chat templates**
- `model.chat_template(name: Option<&str>) -> Result<LlamaChatTemplate, ChatTemplateError>`. Returns `MissingTemplate` if the GGUF has no template.
- `LlamaChatTemplate::new(&str)` accepts "a name like `chatml` or `llama3` or an actual Jinja template for llama.cpp to interpret".
- `LlamaChatMessage::new(role: String, content: String) -> Result<Self, NewLlamaChatMessageError>`
- `model.apply_chat_template(&self, tmpl: &LlamaChatTemplate, chat: &[LlamaChatMessage], add_ass: bool) -> Result<String, ApplyChatTemplateError>`
  - The doc says "You probably want to set `add_ass` to true".
  - Internally it calls `llama_cpp_sys_2::llama_chat_apply_template`.
  - The doc suggests "an external jinja parser, like minijinja, to parse jinja templates not supported by the llama.cpp template engine".

**Vocab**
- `LlamaVocab` (from `model.vocab()`):
  - `tokenize(&self, text: &[u8], add_special: bool, parse_special: bool) -> Vec<LlamaToken>`. It returns a Vec, not a Result.
  - `is_eog(token) -> bool`
  - `token_to_piece(token, special: bool, lstrip: Option<NonZeroU16>) -> Vec<u8>`
  - `detokenize(...)`, `bos()`, `eos()`, `eot()`, `should_add_bos()`

**Batch and decode**
- `LlamaBatch::new(n_tokens: usize, n_seq_max: i32)`
- `batch.add(token, pos: i32, seq_ids: &[i32], logits: bool) -> Result`
- `batch.clear()`, `batch.n_tokens()`
- `ctx.decode(&mut batch) -> Result`

**Sampling**
- Sampler constructors:
  - `LlamaSampler::chain_simple(impl IntoIterator<Item=LlamaSampler>)`, `chain(samplers, no_perf)`
  - `temp(f32)`, `top_k(i32)`, `top_p(p: f32, min_keep: usize)`, `min_p(p, min_keep)`
  - `penalties(..)`, `dry(..)`, `dist(seed: u32)`, `greedy()`
  - `grammar(model: &LlamaModel, grammar_str: &str, grammar_root: &str) -> Result<Self, GrammarError>`
  - `grammar_lazy(..)`, `logit_bias(..)`
- Sampler use: `sampler.sample(&ctx, idx: i32) -> LlamaToken`, `sampler.accept(token)`, `sampler.reset()`

**Crate-level functions**
- `llama_cpp_2::json_schema_to_grammar(schema_json: &str) -> Result<String>`. Requires the `common` feature, which is on by default.
- `list_llama_ggml_backend_devices()`. Each device has `name`, `description`, `device_type`, `backend`, `memory_total` and `memory_free`; use it to detect whether a Vulkan device exists.
- `send_logs_to_tracing(LogOptions::default().with_logs_enabled(bool))`. Silences llama.cpp's stderr spam.

**Official examples on `main`**
- The repo's `examples/simple/src/main.rs` shows:
  - `LlamaModelParams::default().with_n_gpu_layers(1000)` under `#[cfg(any(feature="cuda", feature="vulkan"))]`
  - `model.vocab().tokenize(prompt.as_bytes(), true, true)`, `LlamaBatch::new(512, 1)`
  - `LlamaSampler::chain_simple([LlamaSampler::dist(seed), LlamaSampler::greedy()])`
  - `model.vocab().is_eog(token)`, `model.vocab().token_to_piece(token, true, None)`
  - An `encoding_rs` UTF-8 streaming decoder
  - Source: [examples/simple/src/main.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/examples/simple/src/main.rs)
- `examples/usage.rs` is the smallest example. It hard-codes a ChatML prompt string rather than calling `apply_chat_template`. — [examples/usage.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/examples/usage.rs)
- Workspace examples on main: `embeddings`, `simple`, `reranker`, `mtmd`, plus `usage` and `llguidance` (which requires the `llguidance` feature). — [root Cargo.toml](https://github.com/utilityai/llama-cpp-rs/blob/main/Cargo.toml); [llama-cpp-2 Cargo.toml](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-2/Cargo.toml)

### Minimal chat-streaming example for llama-cpp-2 = 0.1.161
Assembled from the verified signatures above and the structure of the official `simple` and `usage` examples. It is not copied verbatim and has not been compiled in this session.

```toml
[dependencies]
llama-cpp-2 = { version = "=0.1.161", features = ["vulkan"] }  # drop "vulkan" for CPU-only; default features include openmp + common
encoding_rs = "0.8"
anyhow = "1"
```

```rust
use std::num::NonZeroU32;
use llama_cpp_2::{
    context::params::LlamaContextParams,
    llama_backend::LlamaBackend,
    llama_batch::LlamaBatch,
    model::{params::LlamaModelParams, LlamaChatMessage, LlamaModel},
    sampling::LlamaSampler,
    send_logs_to_tracing, LogOptions,
};

fn generate(model_path: &str, user: &str, mut on_token: impl FnMut(&str)) -> anyhow::Result<()> {
    send_logs_to_tracing(LogOptions::default().with_logs_enabled(false));
    let backend = LlamaBackend::init()?;                       // call once per process; keep it alive
    let mparams = LlamaModelParams::default().with_n_gpu_layers(999); // 0 = CPU only
    let model = LlamaModel::load_from_file(&backend, model_path, &mparams)?;
    let cparams = LlamaContextParams::default().with_n_ctx(NonZeroU32::new(4096));
    let mut ctx = model.new_context(&backend, cparams)?;

    // Chat template from GGUF metadata (llama.cpp built-in template matcher)
    let tmpl = model.chat_template(None)?;
    let msgs = vec![
        LlamaChatMessage::new("system".into(), "You are a concise Windows assistant.".into())?,
        LlamaChatMessage::new("user".into(), user.into())?,
    ];
    let prompt = model.apply_chat_template(&tmpl, &msgs, true)?;

    // Templates usually already contain BOS text; parse_special=true turns it into special tokens.
    let tokens = model.vocab().tokenize(prompt.as_bytes(), false, true);

    let mut batch = LlamaBatch::new(512.max(tokens.len()), 1);
    let last = tokens.len() as i32 - 1;
    for (i, t) in (0_i32..).zip(tokens.iter().copied()) {
        batch.add(t, i, &[0], i == last)?;
    }
    ctx.decode(&mut batch)?;

    let mut sampler = LlamaSampler::chain_simple([
        LlamaSampler::top_k(40),
        LlamaSampler::top_p(0.9, 1),
        LlamaSampler::temp(0.7),
        LlamaSampler::dist(1234),
    ]); // or LlamaSampler::greedy()

    let mut decoder = encoding_rs::UTF_8.new_decoder();
    let mut n_cur = batch.n_tokens();
    let max_new = 512;
    for _ in 0..max_new {
        let tok = sampler.sample(&ctx, batch.n_tokens() - 1);
        sampler.accept(tok);
        if model.vocab().is_eog(tok) { break; }
        let bytes = model.vocab().token_to_piece(tok, false, None);
        let mut s = String::with_capacity(decoder.max_utf8_buffer_length(bytes.len()).unwrap());
        let _ = decoder.decode_to_string(&bytes, &mut s, false);
        on_token(&s);                                     // send over a channel to the egui thread
        batch.clear();
        batch.add(tok, n_cur, &[0], true)?;
        n_cur += 1;
        ctx.decode(&mut batch)?;
    }
    Ok(())
}
```

For JSON-constrained output, add a grammar sampler to the front of the chain:

```rust
let gbnf = llama_cpp_2::json_schema_to_grammar(r#"{"type":"object","properties":{"cmd":{"type":"string"}},"required":["cmd"]}"#)?;
LlamaSampler::grammar(&model, &gbnf, "root")?
```

The repo also ships `grammar/json.gbnf`.

### Cargo feature names (0.1.161)
- `vulkan`, `openmp` (default), `static-openmp` (GNU-only per comment), `common` (default), `dynamic-link`, `dynamic-backends`, `opencl`, `cuda`, `mkl`, `llguidance`, `mtmd`, `sampler`, `system-ggml`, `system-ggml-static`, `static-stdcxx`. Source: [crates.io](https://crates.io/crates/llama-cpp-2).
- There is no `static` feature. Static linking is the default.

### Inferences
- `token_to_piece(.., special=false, ..)` is safer for chat UI output because it won't print control tokens. The official example uses `true`.
- Tokenizing the templated prompt with `add_special=false` and `parse_special=true` avoids a double BOS when the template text already includes `<s>` or `<|begin_of_text|>`. This mirrors llama.cpp's own chat code (background knowledge). For models whose template omits BOS, use `vocab().should_add_bos()` to decide.
- Run inference on a dedicated worker thread and stream tokens to egui via `std::sync::mpsc` or crossbeam, calling `ctx.request_repaint()`. `LlamaContext<'a>` borrows the model, so keep the model and context together in the worker. `LlamaBackend::init()` errors if called twice (background knowledge), so create it once.
- Recent templates (Qwen3, Gemma, Phi-4 tool templates) can fail in the built-in matcher. The fallback is rendering `model.meta_val_str("tokenizer.chat_template")` with `minijinja`, as the crate docs suggest.

### Gaps
- The exact error behaviour of `apply_chat_template` on unsupported templates for specific 2026 models (e.g. Qwen3.5 or Gemma 4) was not tested.
- No changelog exists in the crate; the version where `str_to_token`/`AddBos` were removed is undocumented here.

## Q3. Vulkan on Intel Arc iGPU (Meteor Lake): reliability, speedup, build vs runtime needs

### Takeaway
**Vulkan on Meteor Lake works but is modest and somewhat fragile.** The llama.cpp Vulkan scoreboard lists "Intel Core Ultra 100 Series" (Meteor Lake) at about 8.2 tok/s generation and 185 tok/s prompt processing on Llama-2-7B Q4_0. Enabling flash attention there cuts prompt speed to about 78 tok/s. Crash and gibberish reports exist for some models on the 155H.

**Expected gain over CPU:** mainly faster prompt processing; generation speed is mostly memory-bandwidth-bound, so expect only a small gain there.

**Build vs runtime needs:**
- Building needs the Vulkan SDK (`VULKAN_SDK` env var, which also provides glslc for shader compilation).
- Running needs only the GPU driver's Vulkan loader.

### Cited Findings
- From the llama.cpp "Performance of llama.cpp with Vulkan" scoreboard, Llama 2 7B Q4_0 with `-ngl 100`:

  | Device | Flash attention | pp512 (tok/s) | tg128 (tok/s) |
  |---|---|---|---|
  | "Intel Core Ultra 100 Series" (Meteor Lake) | off | 185.51 | 8.21 |
  | "Intel Core Ultra 100 Series" (Meteor Lake) | on | 77.66 | 7.75 |
  | "Intel Core Ultra 200 Series" | off | 864.99 | 24.37 |
  | "Intel Core Ultra 300 Series" | off | 1380.07 | 24.45 |

  The scoreboard rows don't name the iGPU explicitly. Source: [Discussion #10879](https://github.com/ggml-org/llama.cpp/discussions/10879)
- Issue #17389 reports a Vulkan crash during evaluation with Gemma3n-E2B-Q4_K_M on an Intel iGPU (Core Ultra 7 155H, Windows). — [Issue #17389](https://github.com/ggml-org/llama.cpp/issues/17389)
- Issue #12096 reports gibberish on a Core Ultra 7 155H Arc iGPU; that report is SYCL, not Vulkan. — [Issue #12096](https://github.com/ggml-org/llama.cpp/issues/12096)
- A third-party fork targeting Meteor Lake/Lunar Lake iGPUs claims better low-bit quant speed. It says that on Meteor Lake, for long prompts, flash attention off with the default f16 KV cache was fastest. — [sje-qebgh/llama.cpp-igpu release](https://github.com/sje-qebgh/llama.cpp-igpu/releases/tag/igpu-b12634-9e1b619)
- llama.cpp's Windows Vulkan build instructions:
  - Install the Vulkan SDK.
  - Run `cmake -B build -DGGML_VULKAN=ON`.
  - The w64devkit path copies `glslc.exe`, `vulkan-1.lib` and headers from the SDK.
  - The "Git Bash MINGW64" path uses Visual Studio C++ + CMake + Vulkan SDK.
  - Source: [llama.cpp docs/build.md – Vulkan](https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md)
- llama-cpp-2's build.rs panics without the `VULKAN_SDK` env var on Windows and links `vulkan-1.lib` from it. — [build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)
- llama.cpp now ships a Windows SYCL build (`llama-b12921-bin-win-sycl-x64.zip`, 166.5 MB) and an OpenVINO build (`llama-b12921-bin-win-openvino-2026.4.1-x64.zip`, 100.9 MB). Both are alternative Intel-GPU paths. — [llama.cpp releases b12921](https://github.com/ggml-org/llama.cpp/releases)

### Inferences
- The scoreboard's 7B Q4_0 model is about 3.6 GB. A 3–4B Q4_K_M is about 2–2.5 GB, so iGPU generation should land very roughly in the low-to-mid teens of tok/s. Prompt processing would be several hundred tok/s with flash attention off. These are extrapolations, not measurements.
- On Meteor Lake the CPU and iGPU share LPDDR5/5x bandwidth, so generation speed won't differ dramatically between CPU and Vulkan. The real Vulkan benefits are:
  - much faster prompt ingestion, which matters for long system prompts and RAG context;
  - lower CPU load, keeping the UI and other work responsive.
- Ship Vulkan as an option with automatic CPU fallback. Either detect a Vulkan device via `list_llama_ggml_backend_devices()` or use `dynamic-backends` so a missing driver doesn't break startup. Default flash attention to off on Meteor Lake.
- **Runtime:** `vulkan-1.dll` is installed by the Intel graphics driver, so end users need no SDK (background knowledge). **Build machines** need the LunarG Vulkan SDK, because ggml-vulkan compiles GLSL shaders with `glslc` at build time.

### Gaps
- No direct, sourced CPU-only tok/s figure was found for a Core Ultra 9 185H on a 3–4B Q4_K_M. The search turned up no clean benchmark; an OpenBenchmarking page exists but wasn't fetched. Recommend running `llama-bench` from the release zips (CPU vs Vulkan) on the target machine.
- The Vulkan-on-Meteor-Lake stability of current builds with specific target models (Qwen3/3.5-4B, Phi-4-mini, Llama-3.2-3B) is unverified.

## Q4. NPU (Intel AI Boost) support

### Takeaway
**No llama-cpp-2 feature targets the NPU.** The realistic NPU routes are:
- the `openvino-genai` Rust crate (0.11.2), using OpenVINO IR INT4-symmetric models;
- llama.cpp's OpenVINO backend (`GGML_OPENVINO=ON`, `GGML_OPENVINO_DEVICE=NPU`), which runs Q4_K_M GGUF directly but has small-context constraints.

Both are documented and validated on Lunar Lake (Core Ultra Series 2) or newer. Meteor Lake NPU validation is not claimed, so treat the NPU as experimental.

### Cited Findings
- **llama.cpp OpenVINO backend: what it runs on.** It "runs the same GGUF model files on Intel CPUs, GPUs and NPUs". It is "validated specifically on AI PCs such as the Intel Core Ultra Series 2 (Lunar Lake) and Series 3 (Panther Lake)". — [llama.cpp OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **Validated models on NPU** include Llama-3.2-3B, Qwen3-4B, Qwen3.5-4B, gemma-3-4b-it, Phi-3.5-mini, Phi-4-mini and Ministral-3b, all as Q4_K_M. The validation system was a Core Ultra 7 258V running Ubuntu with NPU driver 1.38.0. — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **Quantization on NPU.** Other quantized tensors are requantized to `Q4_0_128`. — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **Context limit on NPU.** The default context resolves to the model's training context (e.g. 131072), which "can OOM or fail or degrade performance on NPU". The docs use `-c 512` for NPU. — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **General limitation.** "Supports a subset of GGML ops and text-only models." — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **Windows build.** The Windows build script installs Git, Ninja, CMake, VS 2022 Build Tools, vcpkg + OpenCL and OpenVINO Runtime 2026.4.1. — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- **OpenVINO GenAI on NPU: model export.** Models need symmetric INT4 (or NF4) weights with ratio 1.0, channel-wise (`--group-size -1`) or group-wise. Example: `optimum-cli export openvino -m meta-llama/Meta-Llama-3.1-8B-Instruct --weight-format int4 --sym --ratio 1.0 --group-size -1 Meta-Llama-3.1-8B-Instruct`. — [OpenVINO GenAI on NPU](https://docs.openvino.ai/2026/openvino-workflow-generative/inference-with-genai/inference-with-genai-on-npu.html)
- **OpenVINO GenAI on NPU: limits.** `MAX_PROMPT_LEN` defaults to 1024 and `MIN_RESPONSE_LEN` to 128. The pipeline uses a static-shape approach. Dynamic prompts via `PREFILL_HINT` / `NPUW_LLM_PREFILL_CHUNK_SIZE` arrived in 2025.3. NF4 is Series 2+ only. The page does not mention Meteor Lake. — [OpenVINO GenAI on NPU](https://docs.openvino.ai/2026/openvino-workflow-generative/inference-with-genai/inference-with-genai-on-npu.html)

### Inferences
- **Meteor Lake's NPU is first-generation and much weaker than Lunar Lake's** (about 11 vs about 48 TOPS; background knowledge). For a chat assistant it will likely be no faster than the iGPU. Its value is mainly power efficiency.
- **Not worth making NPU the primary path.** It would add about 100 MB of OpenVINO runtime and a second model format (unless using llama.cpp's OpenVINO backend with GGUF).
- **Lowest-effort NPU experiment:** an optional `llama-server` built for OpenVINO (prebuilt `win-openvino` zip) launched with `GGML_OPENVINO_DEVICE=NPU`.

### Gaps
- No Meteor Lake NPU tok/s numbers were found for either path.
- The `openvino-genai` crate's API surface (streaming callback, chat-template handling) was not examined beyond its description.

## Q5. Sidecar llama-server.exe vs in-process linking; Ollama / LM Studio detection

### Takeaway
**Bundling a prebuilt `llama-server.exe` (win-vulkan, about 36 MB zipped) is the most reliable path with the existing MSVC toolchain.**
- Zero native build steps.
- Same MIT llama.cpp engine.
- Easy updates by swapping binaries.
- Full OpenAI-compatible streaming.

Costs: process lifecycle management, port selection, HTTP/SSE parsing, and possible AV heuristics.

**In-process llama-cpp-2 gives a single binary and tighter control,** but needs CMake, the Vulkan SDK and (for 0.1.161) libclang on the build machine.

**Ollama / LM Studio detection** via their local OpenAI-compatible endpoints makes sense as an optional "use existing local server" backend.

### Cited Findings
- The latest llama.cpp build b12921 (2026-12-02, flagged prerelease) ships these Windows assets:

  | Asset | Size |
  |---|---|
  | `llama-b12921-bin-win-cpu-x64.zip` | 24.4 MB |
  | `llama-b12921-bin-win-vulkan-x64.zip` | 36.3 MB |
  | `llama-b12921-bin-win-sycl-x64.zip` | 166.5 MB |
  | `llama-b12921-bin-win-openvino-2026.4.1-x64.zip` | 100.9 MB |
  | `llama-b12921-bin-win-cuda-12.4/13.5-x64.zip` | 223–358 MB |

  Builds are produced several times per day (b12918, b12919 and b12921 all on 2026-12-02). The "latest" tagged release is v1.1.0 (2026-11-26). Source: [llama.cpp releases](https://github.com/ggml-org/llama.cpp/releases)
- llama.cpp is MIT-licensed. The repo has about 137k stars and was pushed 2026-12-02. — [ggml-org/llama.cpp](https://github.com/ggml-org/llama.cpp)
- llama.cpp's server has a health endpoint and a built-in web UI on `http://localhost:8080` by default. The OpenVINO doc shows "Test health endpoint" and the web UI. — [OPENVINO.md](https://github.com/ggml-org/llama.cpp/blob/master/docs/backend/OPENVINO.md)
- llama-cpp-2 itself does not build the server: build.rs sets `LLAMA_BUILD_SERVER=OFF`, `LLAMA_BUILD_TOOLS=OFF` and `LLAMA_CURL=OFF`. — [build.rs](https://github.com/utilityai/llama-cpp-rs/blob/main/llama-cpp-sys-2/build.rs)

### Inferences (pros/cons; partly background knowledge)

**Sidecar pros**
- No CMake, Vulkan SDK or libclang on the build machine.
- Upgrades by dropping in a new zip.
- CPU / Vulkan / OpenVINO variants can be chosen at runtime by launching a different exe.
- A crash in the native code doesn't take down the egui app.
- `llama-server` implements full Jinja chat templates (`--jinja`) and `response_format` / `json_schema` constrained output. This beats llama-cpp-2's built-in template matcher (background knowledge; verify flags against `llama-server --help` of the shipped build).
- The same client code also talks to Ollama, LM Studio or any OpenAI-compatible server.

**Sidecar cons**
- Must manage child-process lifetime. Use a Windows Job Object with KILL_ON_JOB_CLOSE so the server dies with the app.
- Must pick a free port: bind 127.0.0.1 with `--port 0`, or probe; and bind only to 127.0.0.1.
- Must poll `/health` until the model is loaded.
- Must parse SSE from `/v1/chat/completions` with `"stream": true`.
- Ships several DLLs (ggml-*.dll, llama.dll).
- Unsigned helper executables that open a localhost listener can trigger AV/SmartScreen heuristics. Code-sign both executables if possible.

**In-process pros**
- One exe.
- No ports.
- Direct token-level control (custom samplers, KV-cache reuse, cancellation per token).
- Static link by default.

**In-process cons**
- Heavier build: CMake, VULKAN_SDK, libclang for 0.1.161.
- Long C++ compile times.
- No semver.
- A native crash kills the UI.

**Licensing.** Both paths are MIT (llama.cpp) plus MIT/Apache-2.0 (crate). Include llama.cpp's LICENSE in third-party notices either way.

**Ollama / LM Studio.** Ollama's default API is `http://127.0.0.1:11434` and it exposes `/v1/chat/completions`. LM Studio's local server defaults to `http://localhost:1234/v1`. Probing these on startup (a GET on `/v1/models` with a short timeout) is a cheap optional backend. It reuses models the user already has, with no redistribution concerns. (Background knowledge; ports not re-verified this session.)

### Gaps
- No AV false-positive reports specific to `llama-server.exe` were researched this session.
- The exact current `llama-server` flags were not fetched from the server README this session: `--jinja` (possibly now default), `--port`, `--host`, `-ngl`, `--json-schema`.
- The default Ollama and LM Studio ports were not re-verified this session.

## Recommendation summary (for the report writer)

1. **Primary: `llama-cpp-2 = "=0.1.161"` in-process.**
   - CPU build by default (default features: openmp + common).
   - Optional `vulkan` cargo feature for the Arc iGPU, behind a runtime device check and with flash attention off on Meteor Lake.
   - Build machine needs: VS Build Tools (C++ + CMake component), LLVM/libclang (`LIBCLANG_PATH`) for 0.1.161, and the Vulkan SDK (`VULKAN_SDK`) only if `vulkan` is enabled.
   - Watch for 0.1.162+, which on main drops bindgen and so the libclang requirement.
   - Use `model.chat_template(None)` + `apply_chat_template`, with a minijinja fallback.
   - Use `json_schema_to_grammar` + `LlamaSampler::grammar` for structured output.
2. **Fallback / alternative: bundle `llama-bXXXX-bin-win-vulkan-x64.zip`'s `llama-server.exe`** as a sidecar, talking to `/v1/chat/completions` with streaming. This is the best choice if build complexity is a problem, and it offers full Jinja and JSON-schema support.
3. **Optional: auto-detect Ollama (11434) and LM Studio (1234)** OpenAI-compatible endpoints.
4. **Experimental only: NPU** via llama.cpp's OpenVINO build or the `openvino-genai` crate. Not validated on Meteor Lake; small context limits.
5. **Avoid:**
   - edgenai `llama_cpp`: dead since 2024.
   - kalosm: crates.io release from Feb 2025.
   - candle / mistral.rs: no Intel GPU, so CPU-only here.
   - ort + onnxruntime-genai: no Rust GenAI crate; ort still RC.
