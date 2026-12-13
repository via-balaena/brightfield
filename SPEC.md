# Brightfield — Genome-Style Mapping for Neural Networks

**Status:** Draft v0.25 (see §17 changelog)
**Formats:** normative definitions live in Appendix B, versioned separately (§5.5)
**Language:** Rust, edition 2024, for everything users run. Python only in `scripts/`, where Rust has no reasonable equivalent (§5.4). Toolchain pinned in `rust-toolchain.toml` (candle-mi currently needs Rust 1.95+)
**Primary dev workflow:** Claude Code
**Target models:** open-weight models of tens of billions of total parameters and more, including mixture-of-experts models and models built largely by automated AI research (§3)
**Development hardware:** an Apple M4 Pro (24 GiB of unified memory) via Metal, primary; an NVIDIA RTX 4070 Ti (12 GB VRAM) via CUDA, second; CPU fallback (§5.2). Cloud GPUs for the target models and for jobs that don't fit; ROCm optional later.

---

## 1. Summary

Brightfield is a Rust toolkit that applies the workflow of genome mapping to neural network interpretability. It treats a model's internal activations the way optical genome mapping treats long DNA molecules: label sparse landmarks, assemble them into a reference map, annotate function, and call structural variants between samples.

Concretely, Brightfield will:

1. Capture activations ("reads") from open-weight transformer models, either to disk or streamed directly into training.
2. Train sparse dictionaries (sparse autoencoders, transcoders) that turn dense activations into a small set of active, labeled features ("landmarks").
3. Assemble those features into a versioned **feature map** with annotations.
4. **Diff** models or checkpoints and report differences in a VCF-like format ("feature variant calling").
5. Run **knockout** experiments (feature ablation / steering) and record their effects on model output.
6. Score everything against **truth-set models** with known mechanisms, and report calibrated quality scores for every feature and variant call (§10).
7. (Later) Build **pathway** graphs (attribution graphs) showing how features drive a specific output.

## 2. Motivation

Interpretability today resembles genomics before the genetic code was cracked: full access to the raw material (weights), little grammar for reading it. Genomics solved a similar problem with a mature pipeline — reads → alignment → reference → annotation → variant calling — plus standard file formats and calibrated quality scores that let tools interoperate and results be compared.

Most of Brightfield's individual methods already exist as research code, mostly in Python (§16). What's missing is the genomics-style layer on top: standard formats, calibrated quality scores, evidence tiers, truth sets for model diffing, and one integrated pipeline. That layer is Brightfield's contribution. Where a good implementation already exists, Brightfield builds on it or interoperates with it rather than duplicating it.

Rust is chosen for fast, memory-safe processing of very large activation datasets and single-binary distribution. Development runs on local GPUs (§5.2), where the full core pipeline runs on small models; the same code is meant to run the target models of §3 on rented GPUs.

## 3. Goals and non-goals

### Goals
- A reproducible, end-to-end pipeline from model weights to an annotated, diffable feature map.
- Stable, documented file formats for feature maps and feature variants.
- Built for large open-weight models: tens of billions of total parameters and more, including mixture-of-experts models, mixed sliding-window and full attention, long contexts, quantized releases, and models built largely by automated AI research. Two examples from 2026 (§16): Flint, a mixture-of-experts model whose expert configuration, quantization and kernels its maker says were chosen by its automated research system; and Ripple-65B Preview, a dense model with a context of 1,048,576 tokens. Whether §B.4.4's hooks cover mixture-of-experts layers is open.
- Developed on small models: development and tests run on an Apple M4 Pro through Metal, an RTX 4070 Ti through CUDA, or the CPU, and CI on the CPU, with models up to ~2–3B parameters at bf16 (MVP: SmolLM2-135M) and the tiny models Brightfield trains for its truth sets (§10.3). The target models are meant to run on rented cloud GPUs with the same code (§5.2).
- Interop with existing open work: Hugging Face safetensors models; pretrained dictionaries (Gemma Scope, SAELens format); InterpBench truth-set models; export to SAELens format so maps can be evaluated with SAEBench.
- Every stage scriptable from a CLI; every result traceable to the inputs and config that produced it.

### Scope
- **Core product: Phases 0–3** (§11). These deliver the pipeline, diffing, and the calibrated truth-set benchmark.
- **Extensions: Phases 4–5.** Valuable, but started only after Phase 3's hard gate and review checkpoint 3 (§11).

### Non-goals (v1)
- Full "decompilation" of a model into readable code.
- Interpreting closed models (Claude, GPT, Gemini) — weights are not available.
- Training or fine-tuning the base models themselves (beyond small truth-set models).
- A polished GUI. Output HTML/JSON reports; visualization can come later or use existing frontends.
- A shared feature database, curated catalog, or browser. These are the long-term direction (§14), not part of v1.

## 4. Glossary: genomics ↔ Brightfield

| Genomics concept | Brightfield equivalent | Notes |
|---|---|---|
| Genome | Model weights | Fully readable, but not self-explanatory |
| Sample / individual | A specific model or checkpoint | Identified by repo + revision hash |
| Read (long DNA molecule) | Activation vector at one token position and layer | Collected in bulk from a text corpus |
| Labeling motif (e.g. CTTAAG) | Dictionary feature (SAE/transcoder latent) | Sparse: few active per read |
| Label pattern / barcode | Set of active features for one read | Stored sparsely |
| Reference map assembly | Training a dictionary + building the feature map | One map per (model, layer, dictionary) |
| Locus / gene | A single feature, with ID and coordinates | Coordinates = (layer, hook point, index) |
| Functional annotation | Feature label + top activating examples + stats | Auto-labeled by an LLM, human-reviewable |
| Coverage / depth | Feature activation frequency across corpus | Flags dead and dense features |
| Structural variant calling | Model diffing | Output: FVF file (§7.3) |
| Gene knockout | Feature ablation | §6.6 defines the exact method |
| Overexpression | Feature steering (clamp feature high) | |
| Regulatory pathway | Attribution graph | Phase 5 |
| Phred quality score | Feature quality (FQ) and variant quality (QUAL) | §10.2 |
| Genome in a Bottle truth set | Truth-set models with known mechanisms | §10.3 |
| Pangenome graph | Pan-dictionary across seeds and widths | §10.4 |
| CRISPR / Perturb-seq screen | Systematic knockout screen | §10.5 |
| Conserved sequence | Feature conserved across model families | §10.6 |
| Technical replicate | Same model, dictionary retrained with a new seed | Sets the noise floor (§9) |
| Mapping quality | Reconstruction error, loss recovered | Reported per map |
| Synonymous mutation | Equivalent input written differently | Invariance tests (§10.10) |
| Gene-set enrichment analysis | Enrichment of a feature's top tokens for curated sets | Domain annotation (§6.4) |

## 5. Architecture

Cargo workspace with focused crates:

```
brightfield/
├── Cargo.toml                 # workspace, edition 2024
├── CLAUDE.md                  # instructions for Claude Code (see §12)
├── SPEC.md                    # this file
├── crates/
│   ├── brightfield-formats/   # readers, writers, validators for Appendix B; no model or GPU dependencies
│   ├── brightfield-core/      # shared types, config, errors, provenance capture, secrets handling
│   ├── brightfield-kernels/   # base versions of the numerical kernels, plain Rust on the CPU (§5.2)
│   ├── brightfield-model/     # model loading + hooked forward passes (wraps candle-mi)
│   ├── brightfield-reads/     # activation capture: sharded store and streaming mode
│   ├── brightfield-dict/      # dictionary training (SAE variants, diff-SAE, transcoder, crosscoder)
│   ├── brightfield-map/       # feature map assembly, stats, SAELens export
│   ├── brightfield-annotate/  # auto-labeling via Claude API; detection/fuzzing scoring
│   ├── brightfield-diff/      # diff modes and variant calling (FVF)
│   ├── brightfield-knockout/  # ablation, steering, attribution-patching screens
│   ├── brightfield-pan/       # pan-dictionary assembly (§10.4)
│   ├── brightfield-bench/     # truth sets, planted-difference pairs, scoring (§10.3)
│   ├── brightfield-graph/     # attribution graphs (Phase 5)
│   ├── goodhart-gate/         # a gate between an optimizer and its held-out evaluations; its own spec and version (§5.5)
│   └── brightfield-cli/       # `brightfield` binary
├── xtask/                     # repository checks of this file (`cargo xtask check`; xtask/src/main.rs lists them)
├── formats/                   # JSON schemas (formats/schemas/), conformance vectors (formats/testdata/), invalid vector files (formats/invalid-vectors/), rules still without vectors (formats/pending.json)
├── fixtures/                  # tiny models, corpora, and reference outputs for tests
├── bench/                     # truth-set packages (§B.12), e.g. bench/toy-v0
├── panels/                    # versioned prompt panels for screens (§10.5)
├── invariance/                # versioned equivalence sets (§10.10)
├── cases/                     # case-study configs, e.g. cases/cellgemma/ (Appendix A)
├── scripts/                   # the only place Python is allowed (§5.4); each script justified in scripts/README.md
├── runs/                      # outputs of local runs; gitignored (§12)
├── maps/                      # feature maps built locally; gitignored (§12)
└── docs/
```

### 5.1 Model layer: build on candle-mi

`candle-mi` is an existing Rust interpretability crate on top of `candle`. It already provides TransformerLens-style hook points for common architectures (Llama, Qwen, Gemma 1/2, Mistral, Phi-3, and others), activation capture, interventions (replace, add, scale, zero, knockout), steering, logit lens, SAE loading (SAELens-format safetensors and Gemma Scope NPZ), and cross-layer transcoder training with circuit-tracer export.

- `brightfield-model` wraps candle-mi rather than reimplementing forward passes. Keep the wrapper thin so Brightfield can follow upstream releases.
- **Build flags:** candle-mi enables `cuda` by default, which breaks builds on machines without CUDA (CPU-only CI, contributors without NVIDIA GPUs). Depend on it with `default-features = false` and list features explicitly, e.g. `["transformer", "sae", "mmap"]`, plus `clt`/`training` when needed. Brightfield exposes its own `metal` and `cuda` features, which turn on candle-mi's features of the same names (in candle-mi 0.2.3, `cuda` is on by default and `metal` isn't). Enable the one for the machine's GPU (e.g. a cargo alias or `.cargo/config.toml`), and leave both off in CI.
- **Hook names:** Brightfield uses the short names §B.4.4 defines in CLIs and files; `brightfield-model` maps them to candle-mi's `HookPoint` variants in one place. The mapping below was read from candle-mi 0.2.3's source (its generic transformer's forward pass).

| Brightfield name | candle-mi `HookPoint` |
|---|---|
| `resid_pre` | `ResidPre(n)` |
| `attn_out` | `AttnOut(n)`, after Gemma 2's post-attention norm |
| `mlp_in` | `MlpPre(n)`, captured right after the pre-MLP norm. Its doc comment calls it the MLP pre-activation, TransformerLens's `mlp.hook_pre`, but candle-mi's GemmaScope transcoder loader matches it to TransformerLens's `ln2.hook_normalized`, the normalized residual stream. Where the tensor is captured decides. |
| `mlp_out` | `MlpOut(n)`, after Gemma 2's post-feedforward norm |
| `resid_post` | `ResidPost(n)` |
- Upstream fixes and features to candle-mi where they benefit both projects, instead of forking.

### 5.2 Compute backend

- **Primary: Apple Metal** through candle-mi's `metal` feature, on an Apple M4 Pro whose 24 GiB of unified memory the CPU and GPU share (owner, 2026-12-11). If heavy optimization comes, it targets Metal first (below). candle-mi 0.2.3's `from_pretrained` chooses its device with `Device::cuda_if_available(0)`, so it never chooses Metal, and it loads every model in F32 (both in candle-mi's `backend.rs`). Its public `MIModel::new` and `GenericTransformer::load` take a device. Not yet checked, and checked in Phase 0 (§11): whether a model built on a Metal device that way runs, and if not, whether the fix should be upstreamed (§12); whether the hooks, interventions and training steps Brightfield uses run on Metal; whether bf16 works on its Metal path; and how much of the 24 GiB the GPU may use.
- **Second: CUDA** through candle-mi, on an RTX 4070 Ti (Ada architecture, supports bf16).
- **Fallback: CPU.** Always works, so CI and contributors without a supported GPU can run tests. Fine for truth-set models and small fixtures; too slow for real capture on 2B models.
- **Cloud NVIDIA GPUs** for the target models (§3) and for jobs that don't fit on the local GPUs or take too long there (8B models, full screens, large replicate sets). Same binary and configs. Running a model whose weights, at the dtype a job needs, don't fit on one GPU isn't specified yet.
- **Later, optional:** ROCm (e.g. an AMD Ryzen AI Halo box). candle-mi has no ROCm path, so ROCm would mean contributing upstream. Not part of Phases 0–3.

**Base and fast versions** (owner, 2026-12-11):
- Each numerical kernel of Brightfield's has a base version: plain Rust on the CPU, in `brightfield-kernels`, kept as the reference and never removed. A base version has nothing to do with a base model.
- A fast version computes a kernel on a backend: first through candle on Metal, CUDA or CPU; later as hand-tuned Metal kernels. It is graded against the kernel's base version.
- Which kernels have a base version, and how a fast version is graded, aren't decided: open question K1 in `docs/open-questions.md`, decided at the start of Phase 1.

**MVP model:** SmolLM2-135M (`HuggingFaceTB/SmolLM2-135M`), a Llama-architecture model small enough for fast CPU tests, supported by candle-mi's generic transformer backend (verify in Phase 0). Its instruction-tuned sibling (`HuggingFaceTB/SmolLM2-135M-Instruct`) is the base-vs-fine-tune pair for Phases 2a and 2b, so Brightfield never has to fine-tune a real model itself (it trains only tiny truth-set models, §10.3). GPT-2 is avoided because candle-mi only covers GPT-2-style models through a specialized research backbone. If SmolLM2 turns out to be unsupported, use the smallest supported Llama- or Qwen-architecture model with a public base/instruct pair, and record the substitution.

**Phase 0 benchmark task:** a SmolLM2-135M forward pass with hooks and one SAE training step at 16k width, on Metal, CUDA and CPU, plus a Gemma-2-2B bf16 forward pass on Metal and on CUDA to confirm it fits in GPU memory, and a measurement of how much of the M4 Pro's unified memory the GPU may use. Record results in `docs/backend-benchmarks.md`.

### 5.3 Key external crates (verify versions at implementation time)

- `candle-mi`, `candle-core` — models, hooks, interventions
- `safetensors`, `tokenizers`, `hf-hub` — weights, tokenization, downloads
- `arrow` / `parquet` — indexes and feature tables
- `serde`, `serde_json` — manifests and configs
- `clap` — CLI
- `rayon` — CPU parallelism
- `reqwest` + `tokio` — LLM calls for annotation (Claude API, or a local OpenAI-compatible server)
- `tracing` — logging
- `proptest`, `insta` — property and snapshot tests

### 5.4 Language policy

**Rust owns the product. Python is allowed only where Rust has no reasonable equivalent, and only in `scripts/`.**

- **Rust:** every crate, the CLI, file formats, capture, training, diffing, statistics, annotation, reports, and anything a user runs.
- **Python, only in `scripts/`:** current allowed uses:

| Script purpose | Why not Rust | Phase |
|---|---|---|
| Reference fixtures (logits and activations from a standard implementation) | Needs an independent reference implementation; a Rust-only cross-check against candle-transformers is tried first | 0 |
| SAEBench evaluation of exported maps | SAEBench is a Python suite; reimplementing all of it isn't worth it | 1+ |
| Converting third-party model files to safetensors (e.g. InterpBench's), for candle or because a local model's identity covers only safetensors (§B.4.1) | Format conversion only; skipped when neither needs it | 0, 4 |
| SMILES variants and chemical fingerprints (RDKit) | No mature Rust cheminformatics library | Appendix A |
| Independent reference for conformance test vectors (§B.13): a vector counts only when this reference and `brightfield-formats` agree on it | Decided 2026-12-09: the reference is written in a second language, so it doesn't share the Rust implementation's library defaults. For example, serde_json writes `1e-7` and a raw `é` where Python's `json` writes `1e-07` and `\u00e9` by default | 0+ |
| Independent reference for `goodhart-gate`'s conformance vectors (`crates/goodhart-gate/SPEC.md`, GQ8): a vector counts only when this reference and the crate agree on it | Decided 2026-12-11 (GQ8), for the reason of the row above. For example, Python's `json` accepts `NaN`, a repeated key and an unpaired surrogate by default, and the gate's contract refuses all three (its §3.2) | Before L3 |

- **The boundary is files, never code:** Python reads and writes the same Parquet, safetensors, JSON, and text files Brightfield uses. Brightfield never calls Python, embeds it, or shells out to it. `cargo build`, `cargo test`, and the `brightfield` binary work on a machine with no Python installed; script outputs that tests need are committed as fixtures.
- **Every script is justified:** `scripts/README.md` lists each script, what it produces, and what Rust lacks. When a Rust replacement becomes reasonable, the script is removed.
- **Scripts are reproducible:** each declares its dependencies with pinned versions (e.g. a `requirements.txt` or `pyproject.toml` per script folder), and its outputs record the script name and version in provenance.
- Adding a new Python use requires a row in the table above, with a reason.

### 5.5 Standards are separable

The formats, quality fields, and truth sets are meant to outlive any one tool, as VCF and BAM have in genomics. So they're kept separate from the pipeline:

- **Appendix B is the source of truth**, with its conformance vectors, which win where the two disagree (§B.13). It defines identifiers, manifests, `.bfmap` maps, activation stores, FVF, provenance, licensing, comparability keys, quality and evidence fields, truth-set packages, and the scoring protocol. It has its own version number, independent of tool releases, and §7 only summarizes it. It lives in this file for now and is published as a standalone document when it reaches 1.0.
- **`brightfield-formats` is a small, standalone crate.** It reads, writes, and validates every format, and depends only on light crates (`serde`, `serde_json`, `arrow`/`parquet`, `safetensors`, `sha2`). It MUST NOT depend on candle, candle-mi, CUDA, or any other Brightfield crate, so another Rust project can use the formats without pulling in the pipeline. It is published to crates.io on its own, and its version tracks the format versions.
- **All other `brightfield-*` crates use `brightfield-formats`** for every file they read or write; no `brightfield-*` crate writes a format by hand.
- **Truth sets are released as standalone data packages** (§B.12): versioned, with their own licenses and a documented scoring protocol, so any tool can be scored against them, not just Brightfield.
- **Conformance:** `formats/` holds the conformance vectors and the JSON Schemas (§B.13). `brightfield validate <path>` checks any output with `brightfield-formats`' validator, which decides where a schema can't (§B.13).
- **`goodhart-gate` stands apart too** (owner, 2026-12-11). It is meant to be the only way that an agent which changes models, and keeps the changes that score better, learns how they score on held-out evaluations. Whether it is depends on how it is deployed. It answers with coarse decisions, counts and caps the submissions, and logs everything for people. It has its own spec and version, `crates/goodhart-gate/SPEC.md`, and depends on no Brightfield crate, so that it can move to its own repository. Its code is in the same crate, and an independent Python reference, `scripts/goodhart-gate/check.py` (§5.4), checks its conformance vectors.

## 6. Pipeline stages

Each stage reads and writes files on disk, so stages can be rerun independently. Every output includes a provenance block (§7.4).

### 6.1 `brightfield reads` — activation capture
- Input: model ID + revision, corpus (text files or a Hugging Face dataset), layer(s), hook point (`resid_pre`, `resid_post`, `mlp_in`, `mlp_out`, `attn_out`).
- **Two modes:**
  - `--mode store`: write activations to disk as **binary shards** (safetensors, bf16 by default) with a Parquet index of positions (`doc_id`, `token_pos`, `token_id`, shard, row); each shard holds one tensor per layer and hook (§B.6.2). Parquet is used only for the index and metadata, not the dense vectors.
  - `--mode stream`: feed activations straight into dictionary training through a shuffle buffer, with nothing written to disk. Only one model is loaded at a time, so stream mode is for single-model work.
- **Capture dtype vs storage dtype:** `--capture-dtype` is the precision the *model runs in* (weights and computation); `--dtype` is the precision activations are *stored* in. Both are recorded in the manifest.
- **Difference stores (`--diff-against <A.store>`):** when capturing model B, read A's stored activations for the same tokens and write `h_B − h_A`, stored in **fp32**. This is required for diff-SAE training: base and fine-tune activations differ by a small amount relative to their size, and bf16 keeps 8 significant bits, about 2.4 decimal digits. Storing in fp32 isn't enough on its own, because rounding also accumulates *inside* each forward pass. So both models must be captured with `--capture-dtype f32` and stored as fp32; `brightfield reads --diff-against` refuses otherwise. For models too large to run in fp32 locally (e.g. Gemma-2-2B on 12 GB), capture on a cloud GPU. The only exception is `--allow-bf16-diff`, which first runs a measured check: on at least 100 documents, compute the difference with both models in fp32 (CPU is fine) and in bf16, and proceed only if the median relative error `‖Δ_bf16 − Δ_fp32‖ / ‖Δ_fp32‖` is at most 0.05; the check result is recorded. Difference stores take twice the disk of bf16 stores.
- **Evaluation stores:** KL recovery and KL-based statistics (§6.5) need every position of each document, in order, because `B_rest(h)` runs B's remaining layers from a full sequence of activations. Evaluation stores are captured with `--mode store --sampling none` on a separate, smaller evaluation corpus (default 500 documents), and are never shuffled. Commands that compute KL recovery refuse sampled or shuffled stores. Alternatively, `h_A` can be recomputed on the fly, one model at a time. For `diff-sae` and `crosscoder`, which use `h_B − h_A` directly, the evaluation stores follow the same precision rule as difference stores: both captured with `--capture-dtype f32 --dtype f32` (or an evaluation difference store), with the same `--allow-bf16-diff` exception. At 500 documents this is cheap.
- **Statistics stores:** coverage statistics for `same-dict` and `match` (§6.5.3) need many documents but not full sequences. Any pair of stores with document IDs and identical sampling works (default: 20,000 documents); bf16 is fine here, since coverage doesn't depend on small activation differences.
- **Inherited settings:** `--like <store>` and `--diff-against <store>` capture B on exactly the stored corpus, documents, positions, sampling, layers, hooks, and dtypes, read from that store's index and manifest; only the model changes.
- **Paired stores for diffing:** diff methods that need both models' activations on the same tokens (`diff-sae`, `crosscoder`, KL recovery) read from two stores captured separately on the same corpus with the same tokenization and sampling. Stores record their corpus's hash and sampling (§B.9), and paired reads are joined on `(doc_id, token_pos)`; mismatched stores are rejected. This avoids loading two models into GPU memory at once.
- **Shuffling:** training must not see tokens in document order. Store mode shuffles at shard level and within a large in-memory buffer; stream mode fills a buffer from many documents before sampling batches. Record buffer size and seed in provenance.
- Support sampling for training stores (e.g. skip BOS, sample N tokens per doc), recorded in the manifest, and resuming an interrupted run.
- Report "sequencing stats": tokens captured, storage size, activation norm distribution.

### 6.2 `brightfield dict` — dictionary training
- Train on a read store or a stream (single model), or on two paired stores (diff-SAE, crosscoder).
- **Architectures (v1):** ReLU + L1 (baseline), TopK, BatchTopK, and Matryoshka training, which isn't an `arch` (§B.4.2). Prior work found TopK dictionaries are more seed-dependent than ReLU + L1, and Matryoshka dictionaries disentangle features better at scale.
- **Default architecture, in two steps:** Phase 1 picks a **provisional** default on SmolLM2-135M from loss recovered, dead-feature fraction, `toy-v0` recall, and the **seed-replicate match rate** (fraction of features with a match above threshold in a second seed; this needs only two training runs, not the full pan-dictionary). Phase 1 uses **basic matching**: decoder cosine only, one-to-one (Hungarian or greedy), fixed threshold 0.7. The full match score of §6.5.2 arrives in Phase 2b. Phase 4 **freezes** the default after SAEBench runs on a supported model (e.g. Gemma-2-2B) and pan-dictionary stability results.
- **Diff-SAE** (for `diff`, §6.5): an SAE trained on the *difference* between two models' activations on the same tokens (B − A), read from an fp32 difference store (§6.1). Training refuses bf16 inputs. It takes the same `--arch` options; its manifest records `objective: diff` (§B.6.3). At least two seeds are trained, because diff latents must be seed-stable to pass `FILTER` (§6.5.3).
- **Later:** transcoders (Phase 5) and BatchTopK crosscoders (Phase 4).
- **Input scaling:** a trainer that multiplies its inputs or targets by constants folds them into the tensors before writing them (§B.6.3), so every dictionary acts on the model's own activations.
- Track and log: reconstruction MSE, fraction of variance explained, mean L0, dead-feature fraction, and **loss recovered** (downstream loss when reconstructions are spliced back into the model).
- Checkpoint regularly; support resume.
- `brightfield dict import` loads compatible pretrained dictionaries (Gemma Scope, SAELens format) into the Brightfield format.

### 6.3 `brightfield map` — map assembly
- Run the dictionary over a held-out corpus and compute per-feature stats: activation frequency ("coverage"), mean/max activation, top-k activating contexts, logit effects (top tokens promoted/suppressed via the unembedding).
- Write a feature map (§7.1). Flag dead features (coverage ≈ 0) and dense features (coverage above a threshold) as low-quality loci.
- Flag likely positional features (high mutual information with token position) and unigram features (very few distinct tokens among top activations). These get template labels (e.g. "position ~12", "token: ' the'") and skip LLM annotation, which saves budget and keeps them from inflating annotation scores.

### 6.4 `brightfield annotate` — functional annotation
- **LLM backend is pluggable:** the Claude API or a local model served through an OpenAI-compatible endpoint (e.g. llama.cpp or vLLM). On the 12 GB GPU, local models are limited to roughly 7–8B quantized, which is fine for a scorer but weak as an explainer; what fits on the M4 Pro hasn't been measured. Default: Claude API as explainer; a small local model or the API as scorer. Don't run a local LLM on the same GPU during capture or training jobs.
- **Separate roles:** the *explainer* (writes labels) and the *scorer* (runs detection/fuzzing) should be different models, so labels aren't graded by the model that wrote them. Record both in provenance.
- For each feature, send activating contexts (sampled across activation quantiles, not just the top) and logit effects to the explainer and ask for a short label and description.
- **Scoring**, following established automated-interpretability practice:
  - **Detection score:** given the label, a model classifies held-out sequences as activating or not. Report balanced accuracy, precision, and recall.
  - **Fuzzing score:** given the label, a model judges whether highlighted tokens are correctly marked. Report balanced accuracy.
  - **Intervention score (Phase 4):** steer the feature and check whether the label predicts the change in output.
- Use hard negatives (semantically similar non-activating contexts) where available.
- **Domain-grounded annotation (optional):** for models with a structured domain vocabulary (e.g. one token per gene in CellGemma, Appendix A), also score features against curated reference sets with **enrichment analysis**: take the domain tokens a feature fires on most strongly, test whether they over-represent any curated set (e.g. a Gene Ontology term or Reactome pathway) with a hypergeometric test, and apply FDR correction across all features × sets.
  - **Universe:** the background is the set of domain tokens that actually appear in the annotation corpus (e.g. genes present in the cell sentences), not the full vocabulary. Testing against all ~20,000 genes when the corpus only contains some of them inflates significance. Gene sets are intersected with the universe before testing, and sets left with fewer than a minimum size (default 10) are skipped.
  - **Top tokens:** a token counts as "top" for a feature if its mean activation at that token's positions ranks in the top N (default 100) or passes an activation threshold, recorded in provenance. A rank-based alternative (`--enrichment-method rank`, GSEA-style) tests the full ranked list instead of a cutoff. Reference sets are loaded from standard GMT files (`--gene-sets <file.gmt>`). Significant enrichments are stored alongside LLM labels in `annotations.parquet` and count as independent labels for flag `P` (§10.1).
- Cache all requests by a hash of the request; support budget limits (`--max-features`, `--max-spend`).
- Record the exact explainer and scorer model IDs, prompt template versions, and sampling settings in provenance. Labels from different model or prompt versions are not mixed in one report without being marked.
- Humans can override labels; overrides are stored separately and never overwritten.

### 6.5 `brightfield diff` — feature variant calling
Diffing two separately trained dictionaries mixes dictionary noise with real model change, so `diff` offers several modes. Each mode calls only the variant types it can support statistically:

| Mode | How it works | Calls | Phase |
|---|---|---|---|
| `same-dict` (default first pass) | Apply map A's dictionary to both models' activations on the same documents; compare per-feature coverage. No matching step. | `SHIFT`, `DEL` (a feature that goes silent). Cannot find new features. | 2 |
| `diff-sae` | A diff-SAE (§6.2) trained on `h_B − h_A`; each latent is a direction of change. | `DIFF` | 2 |
| `match` | Separately trained dictionaries, matched one-to-one. | Phase 2b: `MATCH` and `SHIFT` among matched pairs only. Phase 4: also `INS`, `DEL`, `SPLIT`, `MERGE`, using pan-dictionaries (§10.4). | 2 / 4 |
| `crosscoder` | BatchTopK crosscoder trained jointly on both models. | `INS` (B-only latents), `DEL` (A-only), `SHIFT` (shared latents whose decoders changed). | 4 |

`match` can't call `INS`/`DEL` from single dictionaries, because dictionaries trained with different seeds share only part of their features (§10.4): an unmatched feature is the normal case even with no model change. Pan-dictionaries fix this by restricting calls to features that recur across seeds.

#### 6.5.1 Requirements
- `same-dict`, `diff-sae`, and `crosscoder` compare activations position by position, so A and B must share architecture, `d_model`, the **tokenization of the diffed corpus**, and (for `same-dict`) residual basis. In practice this means a **fine-tune lineage** (base vs fine-tune, or checkpoints of one run). `brightfield diff` refuses pairs that fail the structural checks. `match` also needs a shared tokenizer for activation correlation; different families go through `conserve` (§10.6).
- **Extended vocabularies:** some fine-tunes add tokens (e.g. CellGemma's gene tokens). The base model has no trained embeddings for them, so those positions can't be diffed. Worse, in a causal model every *later* position attends to them, so B's activations after the first added token are conditioned on inputs A never learned. `brightfield diff` therefore diffs only documents whose tokenization is identical in both models, or, with `--shared-prefix`, only the positions **before the first token where the two tokenizations differ** in each document, reporting the fraction excluded. Positions with added tokens are analyzed with a single-model map of B instead.
- **Validity check for `same-dict`:** report A's dictionary loss recovered on B's activations next to its value on A. If it drops by more than a configured threshold, the residual basis has drifted too far, and the report warns that `same-dict` results are unreliable (`FILTER` gets `low_validity`).
- **Inputs:** paired training stores (or a difference store) for training diff dictionaries, paired **statistics stores** (§6.1) for coverage statistics, and paired **evaluation stores** (§6.1) for KL recovery and KL-based statistics.

#### 6.5.2 Matching algorithm (`match`)
- **Match score** between A feature `i` and B feature `j`: `s_ij = (cos(W_dec^A[i], W_dec^B[j]) + r_ij) / 2`, where `r_ij` is the Pearson correlation of their activations over paired evaluation-store positions.
- **One-to-one assignment:** Hungarian matching below a size threshold (default 8k features), greedy best-match above it; record which was used.
- **Match threshold `τ`:** taken from seed replicates of A (A vs A retrained with another seed), whose match scores are bimodal (shared vs orphan features, §10.4). Fit a two-component Gaussian mixture to the best-match scores; `τ` is the score where both components have equal posterior probability. If the one-component fit has the lower BIC, the scores aren't bimodal and `τ = 0.7`. Pairs with `s ≥ τ` are matched; `τ` is recorded in the FVF header.
- **Rows:** every matched pair is tested as a `SHIFT` candidate (§6.5.3). `MATCH` rows are optional (`--emit-matches`), record correspondence only, and are never tested.
- **Phase 4 additions** (needs pan-dictionaries):
  - `INS`: a feature in B's pan-dictionary core with no match `≥ τ` in A's pan-dictionary. `DEL` is the reverse.
  - `SPLIT` / `MERGE`: a second, many-to-one pass over features without a one-to-one match. A parent feature is explained by up to 4 child features from the other dictionary with `s ≥ 0.5` each, when a least-squares fit of the parent's decoder vector from the children's decoder vectors reaches `R² ≥ 0.8` and their activations overlap the parent's.

#### 6.5.3 Statistics: test, null, and filter for each mode
General rules:
- **Resample documents, never tokens.** Tokens in a document are correlated, so all bootstraps and splits are by document.
- **Which store:** coverage statistics (`same-dict`, `match`) use paired **statistics stores** (§6.1, default 20,000 documents). KL-based statistics (`diff-sae`) use the paired **evaluation stores**, which for `diff-sae` and `crosscoder` must meet the fp32 rule (§6.1).
- **Minimum count:** a feature is tested only if, in at least one model, it fires at least 20 times **and** in at least 10 different documents; otherwise its row gets `FILTER=low_count` and isn't tested.
- **Effect-size floor:** with large corpora almost every feature differs a little after fine-tuning, so statistical significance alone is meaningless. `FILTER=PASS` requires **both** `q ≤ α` (default 0.05) **and** an effect at least as large as the mode's floor `δ`. Both are recorded in the header.
- **Candidate types:** `TYPE` names the change being tested (e.g. `SHIFT`); `FILTER` says whether it was called. Rows that fail keep their candidate type with the failure reasons.
- **FDR family:** all tested rows in one FVF file. Untested rows (`MATCH`, `low_count`, `not_tested`, and rows from tests with no validated null) have `QUAL` and `QVAL` of `.` and are excluded. The family size is in the header.
- **Empirical p-values** are `(r + 1) / (N + 1)`, where `N` is the number of null values and `r` is the number at least as extreme as the observed value; they can never be 0.
- **QUAL** = `−10·log10(p)`, capped at `−10·log10(1/(N+1))` for empirical tests and at **50** for the bootstrap z-test (a normal tail beyond p = 10⁻⁵ isn't supported by the bootstrap). The test type and cap are in the header; files mixing tests record them per variant type (§B.11.1).

| Mode | Test statistic | Null and p-value | Effect floor `δ` (default) |
|---|---|---|---|
| `same-dict` | Background-corrected log2 coverage ratio (B vs A), using A's dictionary on both | `doc_bootstrap_z`: **paired document bootstrap** on the statistics store (2,000 replicates; the background correction is recomputed inside every replicate) gives a standard error; `z = effect / SE`; two-sided normal p-value | `|log2 ratio| ≥ 0.5` (≈1.4×). A `DEL` candidate is a feature passing the minimum count in A with **zero** firings in B on the statistics store. |
| `match` (Phase 2b) | Same coverage statistic, between matched features | `empirical_replicate_z`: the same statistic for matched pairs between A and each of **at least 5 seed replicates of A**, background-corrected the same way. Within each baseline-coverage decile, null and observed values are standardized by the null's median and scaled MAD, then the standardized null values are pooled across deciles (~25k values); two-sided empirical p-value | `|log2 ratio| ≥ 0.5` |
| `diff-sae` | **KL contribution** of latent `j`, as a fraction of the baseline gap: `c_j = (G − G'_j) / G`, where `G'_j` patches only that latent's reconstruction `a_j · W_dec[j]` onto `h_A` (§6.5.4) | `empirical_latent_z`: for each tested latent, 50 null patches with the **same positions and magnitudes** `a_j(x) · ‖W_dec[j]‖` but a **realistic difference direction**: the normalized `h_B − h_A` from a random *other* document and position. `c_j` and its null values are standardized by that latent's own null mean and standard deviation (leave-one-out for the null values), and standardized null values are pooled across tested latents (256 × 50 = 12,800); one-sided empirical p-value | The lower 95% **document-bootstrap** bound on `c_j` is ≥ 0.01, **and** the latent has a match with cosine ≥ 0.7 in the second diff-SAE seed |
| `match` (Phase 4, `INS`/`DEL`) | Best match score of a pan-core feature to the other model's pan-dictionary | `empirical_own_replicate`: best match scores of the same model's pan-core features against a held-out seed of *that same model*; p = `(r + 1)/(N + 1)` with `r` the number of null scores ≤ observed | Best match `< τ` |
| `match` (Phase 4, `SPLIT`/`MERGE`) | Fit `R²` of the many-to-one decoder fit | `empirical_own_replicate_r2`: the `R²` distribution of the same fit applied between seed replicates of one model | `R² ≥ 0.8` |
| `crosscoder` | Relative decoder norm `ρ_j = ‖W_dec^B[j]‖ / (‖W_dec^A[j]‖ + ‖W_dec^B[j]‖)`, with Latent Scaling to check presence in each model | `none`: no validated null yet. Rows report `QUAL=.` and `QVAL=.`, are excluded from the FDR family and from calibration, and `FILTER=PASS` requires the classification (`ρ < 0.1` A-only, `ρ > 0.9` B-only) to hold in two crosscoder seeds and to agree with Latent Scaling. A tested null is a Phase 4 decision, made on truth sets. | as left |

- **Which latents `diff-sae` tests:** latents are ranked by firing rate × decoder norm and the top `N` (default 256) are tested; the rest get `FILTER=not_tested`.
- **Background correction:** fine-tuning often shifts many features a little in the same direction, which can swamp specific changes, much as generic stress responses swamp treatment-specific signal in cell-response modeling. For coverage statistics, the global trend is removed before testing (default: subtract the median log ratio across tested features; optionally a fitted trend against baseline coverage). Ratios use a pseudocount (default: one activation per corpus), and dead features in either model are excluded when estimating the trend. Raw and corrected ratios are both reported.
- **Resolution:** with the default sizes, the smallest achievable p-values are about 10⁻⁵ (`same-dict`), 4 × 10⁻⁵ (`match`), and 8 × 10⁻⁵ (`diff-sae`). That's enough for Benjamini–Hochberg at α = 0.05 when real changes are numerous, as they are after fine-tuning, but too coarse to call a handful of changes among thousands of tests. Increase replicates or null draws when that matters; the header records the sizes used.

#### 6.5.4 Evaluation — KL recovery
Does the diff explain real behavior? Let `h_A`, `h_B` be the two models' activations at the diffed layer on the same evaluation documents, and `B_rest(h)` run B's remaining layers from activation `h`.
- **Residual-stream hooks only** (`resid_pre`, `resid_post`): for standard architectures, patching the residual stream at every position fully determines everything downstream, so the comparison is clean. Architectures where later layers reuse state computed earlier (e.g. shared key/value caches across layers, or per-layer embeddings) must be checked before this is assumed (Appendix A). For component hooks (`mlp_out`, `attn_out`), the patch is instead applied inside B's own forward pass (replace the tensor that component adds to the residual stream at that layer, keep everything else from B), and reports label it `component-patch KL recovery` so the two are never compared directly.
- **Baseline gap:** `G = KL(B(x) ‖ B_rest(h_A))`, computed per position over full evaluation documents and averaged; the distribution is reported, not just the mean.
- **Patched gap:** `G' = KL(B(x) ‖ B_rest(h_A + Δ))`, where `Δ` is the explanation of the change for a set of variants. Decoder biases are excluded from variant contributions. A diff-SAE's decoder bias `b_dec` holds the average shift between the models, so it's reported separately as a **mean-shift term** (recovery from patching `b_dec` alone), next to the mean-difference baseline (§10.3). With `a^A`, `a^B` the feature activations computed on `h_A` and `h_B`:

| Variant type | Contribution to `Δ` |
|---|---|
| `SHIFT` (`same-dict`, A's dictionary on both) | `(a_i^B − a_i^A) · W_dec^A[i]` |
| `SHIFT` (`match`, A feature `i` ↔ B feature `j`) | `a_j^B · W_dec^B[j] − a_i^A · W_dec^A[i]` |
| `DEL` | `−a_i^A · W_dec^A[i]` |
| `INS` | `+a_j^B · W_dec^B[j]` |
| `SPLIT` / `MERGE` | sum of the B-side terms minus sum of the A-side terms |
| `DIFF` (`diff-sae`) | `a_j(h_B − h_A) · W_dec^diff[j]` |
| `crosscoder` latent `j` (any class) | `a_j · (W_dec^B[j] − W_dec^A[j])` |

- **KL recovery** = `1 − G'/G`, reported per mode for all `PASS` variants together and for the top 50 by effect, alongside the **random-feature baseline**: 100 random sets of the same size from the same dictionary. "Clearly above baseline" (used in §11) means above the 95th percentile of those 100 sets. A diff that finds many variants but recovers little more than the baseline is describing noise or minor changes.
- **Sanity check:** with `Δ = h_B − h_A`, recovery must be 1 (up to numerical tolerance); this is a unit test.

#### 6.5.5 Output
An FVF file with its manifest (§7.3, §B.11) plus an HTML summary ranked by effect size and QUAL, with evidence flags where available. **Cross-architecture diffing** (models with different architectures) is out of scope for v1; note it as future work.

### 6.6 `brightfield knockout` — ablation and steering
**Ablation method (required):** interventions act on the model's *real* activation, never on the dictionary's reconstruction. With activation `h`, feature activation `a_i(h)`, and the dictionary's **raw** decoder row `W_dec[i]` (not normalized; many published dictionaries don't use unit-norm decoders):
- **Knockout (zero-ablation):** `h' = h − a_i(h) · W_dec[i]`
- **Clamp / steer to value c:** `h' = h + (c − a_i(h)) · W_dec[i]`, with `c` in the dictionary's own activation units.
- **Mean-ablation** (optional): replace `a_i(h)` with its corpus mean instead of 0.

**Input normalization:** none to undo. A dictionary's tensors act on the model's own activations: a trainer that scaled its inputs folds the constant into the tensors before writing them, and a dictionary normalized token by token is unsupported (§B.6.3).

**Positions:** interventions apply at all token positions by default, or at positions selected with `--positions` (indices, or a rule such as "last token" or "tokens matching a pattern"). The positions used are recorded with each result.

The dictionary's reconstruction error stays in `h'` untouched, so every measured effect comes from the targeted feature, not from swapping in an approximate reconstruction. Tests verify this for every dictionary architecture, including non-unit-norm decoders, such as those of dictionaries whose input scale was folded in (§B.6.3).

- Report the change in loss, top-token changes, and KL divergence vs the unmodified model.
- **Efficiency:** cache activations up to the dictionary's layer and run only the remaining layers for each intervention, if candle-mi can start a forward pass from a given layer's activations (a Phase 0 check, §11). Otherwise, run full forward passes with the intervention applied by a hook.
- Results append to a knockout log (§B.6.4) linked to feature IDs.

### 6.7 `brightfield graph` — pathways (Phase 5)
- Build attribution graphs for a single prompt from transcoder features, following the published circuit-tracing method; include error nodes explicitly. candle-mi's transcoder and attribution-graph support is the starting point.
- Prune to the top paths by attribution; export JSON compatible with existing graph viewers where practical.

## 7. File formats

The formats are defined normatively in **Appendix B** (§5.5). This section summarizes them and lists tool behavior that isn't part of the formats themselves. If the two ever disagree, Appendix B wins and this section is fixed.

### 7.1 Feature map (`.bfmap` directory)
A directory with a manifest, dictionary weights, and Parquet tables for features, activating examples, annotations, and human overrides (§B.6.1).

### 7.2 Feature IDs
`<model_short>@<rev7>/<layer>.<hook>/<dict_id>:<index>`, where `dict_id` is `<arch>-<width>-s<seed>-h<scheme>-<hash12>`, `scheme` is the version of the hash scheme its hashes were computed with (§B.2), and `hash12` comes from a canonical hash of the dictionary's weights and of the encoder settings that change what it computes, so dictionaries that compute different things get different IDs unless their hashes collide (§B.4.2). Local models without a repository revision use the local weights hash of their files (§B.4.1) plus a `--model-name` alias; dictionaries trained on two models (diff-SAEs, crosscoders) use both model references (§B.4.3).

Example: `gemma-2-2b@a1b2c3d/12.resid_post/topk-16k-s42-h5-b3ac235eb1e0:4821`

### 7.3 Feature Variant Format (FVF)
Tab-separated variant calls with a `##` header, modeled on VCF: variant type, features, match score, QUAL, q-value, FILTER, coverages, label, and extra info. Each `.fvf` file has a sidecar manifest (`<name>.fvf.json`) with provenance, licensing, and both comparability keys (§B.11; examples in §B.11.3).

### 7.4 Provenance, secrets, and reproducibility
Provenance fields are defined in §B.7. Tool behavior:
- **Secrets:** API keys and tokens are read only from environment variables (e.g. `ANTHROPIC_API_KEY` for annotation, `HF_TOKEN` for gated Hugging Face models such as Gemma-2-2B), never accepted as CLI flags or config values, never logged, and never written to provenance. Provenance stores environment variable *names*, never values.
- **Reproducibility:** whether a forward pass and a training step repeat bit for bit is measured on each backend in Phase 0 (§11), not assumed, and so is whether a result on the CPU depends on its thread count. Where a backend doesn't repeat them, reruns are expected to match within documented numerical tolerances, not exactly. Where an identical retrain produces identical weights, it gives the same dictionary ID, which is correct.

### 7.5 Licensing and redistribution
Every manifest records input licenses, whether the output can be shared (`yes`, `no`, or `unknown`), and the output's license (§B.8). `brightfield export` and any publishing command refuse outputs marked `no` and warn on `unknown`, so a future shared database (§14) knows what it may republish.

### 7.6 Comparability rules
Every manifest carries a comparability key: model revision, hook and layer, capture dtype, quantization, tokenizer hash, and corpus (§B.9). Commands that combine outputs (`diff`, `pan`, `conserve`, future aggregation) refuse mismatched model revision, hook, layer, or tokenizer, unless built for that comparison (diffs across models; extended-vocabulary diffs under §6.5.1), and warn on differences in dtype, quantization, or corpus.

## 8. CLI sketch

Core (Phases 0–3). `A` is SmolLM2-135M, `B` is SmolLM2-135M-Instruct.

```
# A: one stored training set, several dictionary seeds from it, and a map
brightfield reads    --model HuggingFaceTB/SmolLM2-135M --layers 6 --hook resid_post \
                     --corpus data/pile-sample --tokens 20M --mode store --out runs/a.reads
brightfield dict     train --reads runs/a.reads --layer 6 --arch topk --k 32 \
                     --width 16384 --seed 42 --out runs/a-s42.bfdict        # repeat for seeds 43–47 (replicates)
brightfield map      --dict runs/a-s42.bfdict --corpus data/heldout --out maps/a.bfmap
brightfield annotate --map maps/a.bfmap --max-features 2000 --max-spend 20
brightfield stats    maps/a.bfmap

# B: same corpus and positions as A's store (inherited), its own dictionary and map (for match mode)
brightfield reads    --model HuggingFaceTB/SmolLM2-135M-Instruct --like runs/a.reads --out runs/b.reads
brightfield dict     train --reads runs/b.reads --layer 6 --arch topk --k 32 --width 16384 --seed 42 \
                     --out runs/b-s42.bfdict
brightfield map      --dict runs/b-s42.bfdict --corpus data/heldout --out maps/b.bfmap

# statistics stores (many documents, sampled) and fp32 evaluation stores (full documents, in order)
brightfield reads    --model HuggingFaceTB/SmolLM2-135M --layers 6 --hook resid_post \
                     --corpus data/stats --documents 20000 --mode store --out runs/a-stats.reads
brightfield reads    --model HuggingFaceTB/SmolLM2-135M-Instruct --like runs/a-stats.reads --out runs/b-stats.reads
brightfield reads    --model HuggingFaceTB/SmolLM2-135M --layers 6 --hook resid_post --corpus data/eval \
                     --mode store --sampling none --capture-dtype f32 --dtype f32 --out runs/a-eval.reads
brightfield reads    --model HuggingFaceTB/SmolLM2-135M-Instruct --like runs/a-eval.reads --out runs/b-eval.reads

# same-dict diff
brightfield diff     --mode same-dict --map maps/a.bfmap --stats-a runs/a-stats.reads --stats-b runs/b-stats.reads \
                     --eval-a runs/a-eval.reads --eval-b runs/b-eval.reads --out diffs/same.fvf --html

# diff-SAE: fp32 training captures, a difference store, two seeds, then the diff
brightfield reads    --model HuggingFaceTB/SmolLM2-135M --layers 6 --hook resid_post --capture-dtype f32 --dtype f32 \
                     --corpus data/pile-sample --tokens 20M --mode store --out runs/a-f32.reads
brightfield reads    --model HuggingFaceTB/SmolLM2-135M-Instruct --diff-against runs/a-f32.reads \
                     --out runs/b-minus-a.diffreads            # inherits A's corpus, positions, and fp32 settings
brightfield dict     train --diff --reads runs/b-minus-a.diffreads --layer 6 --arch topk --k 32 \
                     --width 4096 --seed 42 --out runs/diff-s42.bfdict      # repeat with --seed 43
brightfield diff     --mode diff-sae --diff-dicts runs/diff-s42.bfdict,runs/diff-s43.bfdict \
                     --eval-a runs/a-eval.reads --eval-b runs/b-eval.reads --out diffs/diffsae.fvf

# match diff (Phase 2b: SHIFT candidates among matched pairs), with A's seed replicates as the null
brightfield diff     --mode match --map maps/a.bfmap --map-b maps/b.bfmap \
                     --replicates runs/a-s43.bfdict,runs/a-s44.bfdict,runs/a-s45.bfdict,runs/a-s46.bfdict,runs/a-s47.bfdict \
                     --stats-a runs/a-stats.reads --stats-b runs/b-stats.reads \
                     --eval-a runs/a-eval.reads --eval-b runs/b-eval.reads --out diffs/match.fvf

brightfield knockout --map maps/a.bfmap --features :4821 --mode zero --prompts prompts/panel.jsonl
brightfield export   maps/a.bfmap --format saelens --out export/a        # for SAEBench
brightfield validate maps/a.bfmap                                       # check any output against Appendix B
brightfield reads    --synthetic bench/toy-v0/cases/sparse-1 --out runs/toy.reads   # truth-set activations
brightfield bench    --truth bench/toy-v0 --run-pipeline --out bench/results
```

`--like <store>` captures another model on exactly the same corpus, documents, positions, layers, hooks, and dtypes as an existing store.

Phase 4 additions: `brightfield pan`, `brightfield screen`, `brightfield conserve`, `brightfield invariance --map … --sets invariance/equivalents.jsonl`, `brightfield annotate --gene-sets <file.gmt>` (domain enrichment), `brightfield dict import` (e.g. Gemma Scope), and `diff --mode crosscoder` and `match`-mode `INS`/`DEL`/`SPLIT`/`MERGE`.

All commands accept `--config <file.toml>`; CLI flags override config values. Local models are referenced by path plus `--model-name <alias>` (§B.4.1).

## 9. Validation and quality metrics

A map is only useful if its quality is measured. Every map and diff reports:

- **Mapping quality:** reconstruction MSE, fraction of variance explained, and loss recovered (required; MSE alone is not enough).
- **Sparsity:** mean and distribution of L0.
- **Coverage health:** dead-feature and dense-feature fractions.
- **Annotation quality:** distributions of detection and fuzzing scores; fraction of features above a usable threshold.
- **Practical quality:** proxy metrics like MSE and L0 don't reliably predict how useful a dictionary is. Export maps to SAELens format (§8) and run SAEBench's evaluations (e.g. sparse probing, feature absorption, spurious-correlation removal) for dictionary-architecture decisions. SAEBench supports a limited set of models, which may not include SmolLM2; SAEBench runs are optional in Phase 1, but before the default architecture is frozen it must be checked on a SAEBench-supported model (e.g. Gemma-2-2B). Reimplement in Rust only the metrics Brightfield needs on every run.
- **Diff reliability (noise floor):** diff a map against independently retrained maps of the *same* model (different seeds). The variants found are the noise floor; real diffs are interpreted relative to it. `match` mode needs at least 5 seed replicates of A for its null (§6.5.3), so A's dictionary is trained at least 6 times per layer (A and 5 replicates), and diff-SAEs need 2 seeds. Budget for it, and reuse one stored activation set across replicates (§13).
- **Diff usefulness:** KL recovery per diff mode, against the random-feature baseline (§6.5.4).
- **Knockout sanity checks:** ablating random features or random directions should have much smaller effects than ablating top-annotated features for a targeted behavior.
- **Invariance tests ("synonymous inputs," §10.10):** `brightfield invariance` takes sets of inputs that mean the same thing but are written differently (paraphrases, equivalent code, the same molecule written as different valid SMILES strings) and measures how consistently each feature responds within a set versus across sets.
  - **Pooling:** equivalent inputs tokenize to different lengths, so positions can't be compared directly. Each feature's activation is pooled over the input span with the **mean** by default (max pooling grows with input length, so it's optional and flagged as length-sensitive).
  - **Score:** a one-way ANOVA intraclass correlation, ICC(1), on the pooled values grouped by equivalence set (§B.10.3). It's near 1 when a feature responds to *which concept* an input expresses, and near 0 when its response varies with spelling inside a set.
  - **Minimum activity:** a feature is scored only if it's active on at least 20% of inputs in at least 3 sets; otherwise its score is null. This avoids 0/0 and avoids judging features that never fire on the sets.
  - **Which sets count:** sets where the feature is inactive on every member are left out of the ANOVA.
  - **Non-discriminating features:** a feature that responds equally to everything gets a low ICC without depending on surface form. So `surface_form` needs both ICC < 0.3 **and** large variation within sets on an absolute scale: the mean within-set standard deviation is at least half the feature's mean activation when active on the corpus. Thresholds are recorded with the report.
  - Features meeting both conditions are flagged `surface_form` in quality flags. Equivalence sets are versioned files in `invariance/`, and can be generated by scripts in `scripts/` (e.g. RDKit for SMILES variants).

## 10. Lessons from genomics

Genomics solved several problems interpretability still faces, mostly through standards, calibration, and rigor rather than any single method. Brightfield has one advantage genomics never had: reads are exact and perturbations are nearly free. The design principle is **genomics-grade rigor at AI-experiment scale**: adopt the field's validation discipline, and run it exhaustively where biology could only sample.

### 10.1 Hybrid assembly (independent evidence)
*Field definitions for flags and tiers are normative in §B.10.1; this section explains the methods.*
*Genomics:* optical maps were most valuable combined with sequencing reads, each covering the other's blind spots.
*Brightfield:* each feature stores independent **evidence flags**, and a summary **tier** is derived from them. Flags are independent because a feature can have causal evidence without a probe, or vice versa.

| Flag | Meaning |
|---|---|
| `A` | Annotation holds up: detection score on held-out data ≥ threshold (§6.4) |
| `P` | External labels agree: on an **independently labeled** concept dataset (e.g. SAEBench's sparse-probing tasks), or via significant enrichment for a curated reference set (§6.4), the feature's activation predicts the concept label with AUROC ≥ threshold (default 0.85). Labels must never be derived from the feature's own activations, which would be circular. |
| `K` | Causal: significant, reproducible knockout effect beyond negative controls (§10.5) |
| `R` | Recurs: in the pan-dictionary core across seeds/widths (§10.4) |
| `C` | Conserved: matched in another model family (§10.6) |

| Derived tier | Rule |
|---|---|
| `E0` | None of `A`, `P`, `K` (`R` or `C` alone show stability, not meaning) |
| `E1` | `A` or `P`, without `K` (correlational evidence only) |
| `E2` | `K`, without `R` or `C` |
| `E3` | `K` plus `R` or `C` |

Every combination of flags maps to exactly one tier. Reports show flags and tier; diffs can be filtered by minimum tier.

**Flags fill in by phase:** `A` from Phase 2a (annotation), and `P`, `K`, `R`, `C` from Phase 4. Before a flag's phase, it is simply absent, and the manifest lists which flags were evaluated (`evidence_evaluated`), so "no `K`" is never confused with "`K` not tested".

### 10.2 Quality scores
*Field definitions for QUAL, QVAL, FILTER, and FQ are normative in §B.10.2; this section explains the methods.*
*Genomics:* Phred scores (Q = −10·log10 P(error)) made data comparable across labs and machines.
*Brightfield:*
- **QUAL, QVAL, and FILTER** come from each diff mode's own test, null, effect floor, and FDR family, defined in §6.5.3. The null depends on the mode because the noise sources differ: corpus sampling for `same-dict`, dictionary seeds for `match`, and, for `diff-sae`, difference directions taken from other documents and positions.
- **Not an error probability:** unlike a true Phred score, a p-value isn't the probability that a call is wrong. QUAL is mapped to an error rate only through calibration on truth sets.
- **FQ (feature quality):** a score on a Phred-like scale, `FQ = −10·log10(1 − P(real))`, capped at 40, where `P(real)` comes from an L2-regularized logistic model **fit on truth sets**, on which a dictionary feature counts as real if it matches a ground-truth feature (cosine ≥ 0.9). `P(real)` is a probability only on the truth-set distribution it was fit on; on real models it's a ranking heuristic. Log coverage uses the same pseudocount as background correction, so dead features don't produce infinities.
  - **FQ v0 (Phase 3)** uses only inputs that exist by then and on synthetic models: the feature's best match score in a seed replicate (the replicate's dictionary reference is recorded as `fq_replicate`), log coverage, and the dead and dense flags.
  - **FQ v1 (Phase 4)** adds the detection score, pan-dictionary recurrence, and per-feature loss contribution, and is refit.
  - The model's version and coefficients are recorded in every map manifest.
- **Calibration honesty:** calibration is only meaningful on truth sets, and it is **conditional on the truth-set suite**. The error rate among calls at a given QUAL depends on how common true changes are, which differs between planted toy pairs and real fine-tunes. So:
  - Calibration is done **per diff mode**, because each mode's QUAL comes from a different test with a different cap.
  - Curves use **all tested rows**, not just `PASS` rows, binned by QUAL, with a **hierarchical bootstrap** (resample cases, then variants within cases) for confidence intervals.
  - The decision-relevant number is the **observed false discovery rate among `PASS` calls**, per mode, with its confidence interval; a calibrated mode keeps it near the nominal α.
  - Scores are labeled `calibrated on <package>@<version>`, never just `calibrated`, and reports on real models carry a note that real-model error rates may differ.
  - `planted-v1` is sized for this: at least 30 model pairs and at least 200 planted variants (§10.3).

### 10.3 Truth sets (Genome in a Bottle for models)
*Genomics:* variant callers became trustworthy once NIST published reference genomes with validated answers to score against.
*Brightfield:* a versioned benchmark suite, built mostly from existing resources:
- **`toy-v0` (Phase 1):** small toy models of superposition with known ground-truth features (synthetic sparse features embedded in a lower-dimensional space). They aren't tokenized language models, so their activations come from the case's own generator through `brightfield reads --synthetic`, and their manifests mark `synthetic: true` with tokenizer and corpus fields null (§B.9). Cheap to build, and enough to test whether dictionary training recovers known features from day one.
- **Planted-difference pairs (Phase 3, Brightfield-built):** pairs of **tiny transformers** (2–4 layers, `d_model` 64–256, a vocabulary of a few hundred tokens) trained by `brightfield-bench` on synthetic token tasks. They have real documents, real logits, and full forward passes, so every diff mode, statistic, and KL-recovery measurement runs on them exactly as on a language model. (`toy-v0` generators remain for Phase 1 feature recovery only.)
  - **Tasks:** documents are sequences sampled from a small probabilistic grammar built from named **mechanisms** (e.g. copying a marked span, matching brackets, key–value lookup, counting). Each mechanism has trigger positions where it's needed.
  - **Construction:** train a base model A on a mixture of mechanisms. Make B by continuing A's training with one planned change per mechanism: `INS` adds a mechanism to the mixture, `DEL` removes one, and `SHIFT` changes how often a mechanism's triggers occur. A pair may carry several planted changes if they involve different mechanisms.
  - **Sham control:** for every pair, also make B′ by continuing A's training for the same number of steps on the unchanged mixture. The sham shows what continued training changes on its own.
  - **Truth directions:** for each planted change, the difference between the mean activation at the mechanism's trigger positions and at matched non-trigger positions, at the case's layer and hook, measured in B for `INS` and in A for `DEL` and `SHIFT`.
  - **Don't-care regions:** the top principal directions of `h_B′ − h_A` that together explain 90% of the sham's change. Calls matching these are excluded from scoring (§B.12.2).
  - **Size:** `planted-v1` has at least **30 pairs** and at least **200 planted variants**, covering `SHIFT`, `DEL`, and `INS`.
  - **Training** uses candle-mi's trainable backbones, in Rust. Data generation and initialization are seeded and deterministic. Whether that regenerates a package exactly depends on whether training repeats bit for bit, which Phase 0 measures (§7.4). Tiny models train on a local GPU or on CPU. Training *real* models stays a non-goal (§3).
  - Fine-tuned small language models may be added later as harder cases, with the same sham control.
  - This is the main gap in existing benchmarks; coordinate with other groups building diffing evaluations rather than competing.
- **InterpBench (optional):** an existing, openly licensed set of semi-synthetic transformers with known circuits. It ships GPT-2-style models as PyTorch pickle files, which is the architecture family candle-mi supports least, so Phase 0 includes a test load of one model (converting the file with a script if needed, §5.4). If it loads, its circuit cases are added in Phase 4 (they need knockout evidence to score, §B.12.2). If not, it stays optional and the benchmark relies on `toy-v0` and the planted pairs. Raw Tracr-compiled models are used only for unit tests: they're unrealistic (mostly zero weights, no superposition).

`brightfield bench` runs the full pipeline and reports exactly what §B.12.2 defines: feature recovery, planted-diff calls by mode and variant type, and calibration, each next to its baselines. Annotation and knockout results are scored only on cases whose truth files include labels or causal effects. Results are published with every release so pipeline changes can be compared.

**Truth sets ship as standalone packages** in the format of §B.12, with the scoring protocol defined there, so other tools can be scored on the same terms. Each package has a name and a version (§B.4.5) and is released separately from the tool, with its own licenses.

**Mandatory baselines:** every method is reported next to a simple baseline on the same task, and a method that doesn't beat its baseline is reported as such. Defaults:
- Feature recovery: a random dictionary and PCA directions of the same count.
- Diffing: the mean activation difference (B − A) as a single direction, and random feature sets of the same size for KL recovery.
- Annotation: a token-frequency labeler (label = most common activating tokens).
- Domain models: the field's standard simple baseline where one exists (e.g. chemical fingerprint similarity for molecules, Appendix A).

### 10.4 Pan-dictionary (pangenome)
*Genomics:* a single reference genome biased analyses toward one individual; pangenome graphs represent variation across many.
*Brightfield:* one dictionary is one arbitrary "reference." Prior work found that dictionaries trained with different seeds share only part of their features (about 30% in one large-model case), with a bimodal split between closely matched "shared" features and unmatched "orphans," and orphans are often still interpretable. `brightfield pan`:
- Merges maps from several seeds and widths of the same model and layer into a graph. Nodes are features; edges link matched features across runs and parent→child splits across widths.
- Sets the shared/orphan threshold from the observed bimodal similarity distribution (prior work used cosine ≈ 0.7 as a starting point), recorded in the manifest.
- **Matching methods differ by edge type:** same-width runs (seeds) use one-to-one matching (Hungarian or greedy, §6.5). Across widths, a feature in a narrow dictionary can split into several in a wider one, so each wide feature is assigned to its best-matching narrow "parent" above the threshold (many-to-one), and the edge is kept only if the children's activations co-occur with the parent's (activation-overlap check).
- Labels each node **core** (recurs in most runs), **shell** (some runs), or **cloud** (one run only), following pangenome terminology. Core features earn flag `R`.

### 10.5 Knockout screens (CRISPR / Perturb-seq)
*Genomics:* the move from correlation (GWAS) to causation came from systematic, pooled knockouts with rich readouts.
*Brightfield:* `brightfield screen` estimates the causal effect of **every** feature across a fixed, versioned prompt panel (`panels/core-vN.jsonl`), using the established two-stage approach:
1. **Triage with attribution patching (AtP\*-style):** a gradient-based estimate of every feature's effect in a few forward and backward passes. Include the published fixes for its known failure modes (cancellation and saturation). This needs gradients through the model, which relies on candle-mi's differentiable forward pass; verify it supports the Phase 4 models (§11) before starting Phase 4.
2. **Verify with exact ablations (§6.6):** run true single-feature knockouts on the top-ranked features to remove false positives.
3. **Bound false negatives:** run exact ablations on a random sample of the lower-ranked features and report the estimated miss rate.

Output: a feature × prompt effect matrix (KL divergence, loss change, top-token changes) as Parquet, plus random-direction ablations as negative controls. A feature with a significant, reproducible verified effect earns flag `K`. Optional sampled pair ablations estimate interactions.

### 10.6 Conservation across model families (comparative genomics)
*Genomics:* sequences conserved across species tend to be functional.
*Brightfield:* `brightfield conserve` pairs features across model families (e.g. Gemma vs Llama) by activation correlation on a shared corpus aligned at word or character spans (tokenizers differ), then measures how similar the paired feature spaces are with a representational similarity metric (e.g. SVCCA). Decoder vectors can't be compared directly across models. Prior work found evidence of universal feature spaces but also that different dictionaries don't consistently capture the same universal features, so conservation results inherit dictionary noise and should be reported with pan-dictionary support. Conserved features earn flag `C`.

### 10.7 Activity is not function (ENCODE's lesson)
*Genomics:* ENCODE's claim that ~80% of the genome was "functional," based on biochemical activity, was widely criticized for conflating activity with function.
*Brightfield:* reports and docs use precise language. A feature is **active** if it fires, **annotated** if it has a label, and **causal** only with flag `K`. Reports never describe a feature as "responsible for" a behavior without `K`.

### 10.8 Track the unfinished regions (telomere-to-telomere)
*Genomics:* the draft genome appeared in 2001, but the hardest repetitive regions took until 2022 to finish.
*Brightfield:* the unexplained part of a model is a first-class output, not a footnote. Every map reports residual (error) magnitude by layer and token type from Phase 1, and attribution graphs add explicit error nodes and breakdowns by prompt category in Phase 5, so it's visible where the map is "unfinished" and whether that shrinks over versions.

### 10.9 Open data norms
*Genomics:* the Human Genome Project's Bermuda Principles (rapid public release) and standard formats (FASTA, BAM, VCF) let an ecosystem of tools grow.
*Brightfield:* formats are specified in Appendix B, versioned independently of the tool, with schemas and test vectors in `formats/` and a standalone `brightfield-formats` crate (§5.5); truth sets, panels, and (where licenses allow) reference maps for common open models are published so results from different groups can be compared directly. Export to existing ecosystem formats (SAELens, circuit-tracer) is supported so Brightfield outputs are usable outside Brightfield.

### 10.10 Synonymous mutations (invariance)
*Genomics:* a synonymous mutation changes the DNA spelling without changing the protein it encodes; whether something depends on the spelling or on the meaning is a basic question in genetics.
*Brightfield:* the same question applies to features. A feature that tracks meaning should respond the same way to equivalent inputs written differently; one that tracks surface form won't. `brightfield invariance` (§9) measures this. Surface-form features aren't wrong, but they shouldn't be described as encoding the underlying concept, and reports say so.

## 11. Milestones

Each milestone ends with tests passing on CPU and a short report in `docs/milestones/`. **Phases 0–3 are the core product.** Phases 4–5 are extensions.

**Go/no-go checks.** Each phase ends with a check. If it fails after a reasonable effort, stop and reassess in `docs/milestones/` before building the next phase on top. Reassessing can mean changing the approach, cutting scope, or stopping. Phase 3's check has a stricter rule (below).
- **Time box:** Phases 0–3 have estimates in weeks; Phases 4–5 get theirs when they're planned, before they start. If a phase takes more than twice its estimate, pause and re-scope before continuing.
- **Phase 0:** candle-mi runs SmolLM2-135M (or the documented substitute) on CPU and on at least one of Metal and CUDA, with logits matching the reference. If not, evaluate using candle-transformers directly for the model layer before going further. A GPU backend it fails on gets a documented workaround: development continues on the other backends, and the gap is noted for upstreaming (§12, §15).
- **Phase 1:** on `toy-v0`, dictionaries recover the planted features with recall ≥ 0.8 for features above a minimum frequency (fixed before running). If not, don't build diffing on these dictionaries.
- **Phase 2a:** on two disjoint halves of one statistics store's documents (same model, same dictionary), `same-dict` calls `PASS` on no more features than a bound written in `docs/milestones/` before the run; and the KL-recovery sanity test passes. The halves have no paired documents, so how `same-dict`'s paired bootstrap runs on them is open (question S1 in `docs/open-questions.md`). Calls on SmolLM2-135M vs Instruct are reported but not part of this check, which tests whether the statistics are calibrated, not whether the two models differ.
- **Phase 2b:** on SmolLM2-135M vs Instruct, `same-dict` or `diff-sae` produces variants passing `FILTER` (which includes the effect-size floor, §6.5.3), **and** their KL recovery is clearly above the random-feature baseline (§6.5.4). If not, the diff methods aren't finding real changes; reassess before building the benchmark around them.
- **Phase 3:** on `planted-v1`, for `same-dict` and `diff-sae` separately, over the variant types each mode can call (`same-dict`: `SHIFT`, `DEL`; `diff-sae`: all), excluding don't-care regions: recall ≥ 0.7 among `PASS` calls, **and** the observed false discovery rate among `PASS` calls is at most 2α. If the false discovery rate check fails for a mode, that mode's QUAL may still ship, labeled uncalibrated and at formats 0.x, and its defaults other than α are revisited, but Phase 3 isn't accepted. **This check is a hard gate** (owner, 2026-12-12). Phase 4 starts only after checkpoint 3's Critical and Major findings are fixed (below) and one run, on the code as it then stands, has both modes meeting both bars. A reassessment may change the approach and rerun. From the first run on, only the owner changes the check itself, including dropping a mode, in a spec PR before the next run. The check is the bars with α's value, `planted-v1`'s cases and don't-care rule, the modes and the variant types each can call, and the rule for estimates (S14 in `docs/open-questions.md`). How many reruns are allowed, and on which cases, is open (S22, S23).

**Phase 0 — Foundations (weeks 1–2)**
- Workspace (edition 2024, toolchain pinned), CI (fmt, clippy, tests on CPU, building candle-mi with `default-features = false`).
- Appendix B sections for identifiers, the common manifest, provenance, licensing, and the comparability key; `brightfield-formats` crate implementing them (canonical weights hash, feature and dictionary IDs, manifest types, validators) with test vectors; CI check that `brightfield-formats` has no model or GPU dependencies.
- `brightfield-core`: config, errors, provenance capture with secret redaction (§7.4).
- `brightfield-model` wrapping candle-mi, with the hook-name mapping table verified (§5.1).
- **candle-mi capability checklist**, each confirmed or given a documented workaround in `docs/backend-benchmarks.md`:
  - generic-backend support for SmolLM2-135M (Llama architecture);
  - bf16 and fp32 loading for the generic transformer backend;
  - Metal: a model built on a Metal device, since `from_pretrained` picks CUDA or CPU only (§5.2), and the hooks, interventions and training steps used here running on it, bf16 included;
  - starting a forward pass from a given layer's activations (§6.6); otherwise, hook-based interventions in full passes;
  - loading SAELens-format safetensors dictionaries (documented support may be NPZ only); otherwise, an importer in `brightfield-dict`;
  - hook points matching the §5.1 table.
- Backend benchmarks on Metal, CUDA and CPU (§5.2), including **TopK and BatchTopK** training steps (BatchTopK needs a top-k over the whole batch × width on the GPU).
- Repeatability on each backend (§7.4): whether a forward pass and a training step repeat bit for bit on Metal, on CUDA and on the CPU (the M4 Pro's and CI's), and whether a CPU result depends on the thread count.
- Gemma-2-2B access: `HF_TOKEN` read from the environment (§7.4), model loads, and a bf16 forward pass fits in GPU memory on Metal and on CUDA.
- InterpBench test load: one model loaded, via a conversion script if needed (§5.4, §10.3); the result decides whether InterpBench stays in the plan.
- Reference fixtures: first cross-check candle-mi against candle-transformers' own implementation of the same model (two independent Rust code paths) and hand-computed tiny models. If an external reference is still needed, generate it once with a script in `scripts/` (§5.4) and commit the outputs, so tests never need Python.
- Acceptance: `brightfield-formats` passes its test vectors and builds without candle; every checklist item is confirmed or has a documented workaround; SmolLM2-135M logits match the reference fixtures within tolerance on CPU, and on Metal and CUDA except a backend with the go/no-go's documented workaround; tests prove secrets never reach logs or provenance; re-saving an identical dictionary in the same dtype reproduces its ID, and changing any weight or encoder setting changes the weights hash (checked with test vectors).

**Phase 1 — MVP pipeline and first truth set (weeks 3–7)**
- `reads` (store and stream modes, shuffling, evaluation stores with `--sampling none`, `--synthetic`); `dict train` (ReLU + L1, TopK, BatchTopK, Matryoshka); `map`; `stats` (including residual magnitude by layer and token type, §10.8); `export --format saelens`.
- `.bfmap`, dictionary (`.bfdict`), and activation-store formats implemented in `brightfield-formats` per §B.6, with schemas and test vectors; `brightfield validate`.
- `bench/toy-v0` (toy superposition generators, §B.12.4), packaged per §B.12, and a minimal `brightfield bench` (feature recovery).
- Basic matching for the seed-replicate match rate and `toy-v0` recall: decoder cosine, one-to-one (Hungarian or greedy), fixed threshold 0.7 (§6.2).
- `brightfield-kernels`: K1 decided first (§5.2), then the base versions of Phase 1's kernels, and tests that grade their candle versions against them.
- **Provisional** default architecture chosen from loss recovered, dead fraction, `toy-v0` recall, and the seed-replicate match rate (§6.2).
- Acceptance: the Phase 1 go/no-go passes; each fast version passes the grading K1 fixes (§5.2); an SAE on one SmolLM2-135M residual layer reaches a sensible loss-recovered level with a low dead-feature fraction; the provisional default and its evidence are documented; every map, dictionary, and store passes `brightfield validate`.

**Phase 2a — Annotation, same-dict diffing, and knockouts (weeks 8–11)**
- `annotate` with caching, detection scoring, fuzzing scoring, and pluggable explainer/scorer backends; flag `A` populated.
- Statistics stores and fp32 evaluation stores (§6.1); `--like`.
- `diff --mode same-dict` with the statistics of §6.5.3 (document bootstrap, effect floor, minimum count, FDR family), the validity check, and KL recovery against the random-feature baseline (§6.5.4).
- FVF and its sidecar manifest implemented in `brightfield-formats` per §B.11, with test vectors; HTML report.
- `knockout` using the exact ablation method in §6.6; knockout log format (§B.6.4).
- Acceptance: unit tests prove knockouts leave the reconstruction error term intact, including for non-unit-norm decoders; the KL-recovery sanity test (`Δ = h_B − h_A` gives recovery 1) passes; `same-dict` runs end-to-end on SmolLM2-135M vs Instruct; the Phase 2a go/no-go passes.

**Review checkpoints.** The variant statistics were redesigned twice on paper (v0.12, v0.13) without code, so each part is reviewed before the first phase that builds it. Checkpoint 3 also reviews what Phases 0–3 have built. Each checkpoint runs an **independent review**: the reviewer starts fresh, with no part in drafting the spec, on the strongest available model, and checks the sections against what earlier phases actually built, using the milestone reports in `docs/milestones/` for real numbers. Critical and Major findings are fixed in the spec (and in Appendix B, with a formats version bump) before the next phase starts, and the review and the changes are recorded in `docs/milestones/` and the changelog.
- **Checkpoint 1, before Phase 2a:** §6.5.3 as `same-dict` uses it (the paired document bootstrap, effect floor, minimum count, FDR family), §6.5.4 (KL recovery), and §B.11 (FVF), checked against Phases 0–1 (e.g. measured store sizes, firing counts, and runtimes).
- **Checkpoint 2, before Phase 2b:** §6.5.3 for `match`, `diff-sae`, and `crosscoder`, §10.2–§10.3 (quality scores and truth sets), and §B.10–§B.12 (quality fields, FVF, truth packages and scoring), checked against Phases 0–2a (e.g. measured null sizes, store sizes, and runtimes).
- **Checkpoint 3, at the end of Phase 3, before core formats 1.0 and Phase 4:** the whole core, every section Phases 0–3 implement, and every section Phase 4's bullets below name, Appendix A and the formats Phase 3 leaves provisional included; checked against Phases 0–3 (e.g. `planted-v1`'s results, the QUAL calibration curves, and runtimes). It runs after Phase 3's go/no-go has passed in full, and after Phase 3's milestone report records that result. It is the review the core formats get before 1.0: they are released as 1.0 after its Critical and Major findings are fixed.
- Suggested prompt, with each checkpoint's sections and phases filled in: *"Review SPEC.md <sections> as a skeptical statistician and interpretability researcher, using the Phase <phases> milestone reports in docs/milestones/ for real numbers. Find correctness errors, contradictions with the rest of the spec or with what was built, and anything not implementable as written. Rank findings by severity; don't rewrite the spec."*

**Phase 2b — diff-SAE and matched diffing (weeks 12–15)**
- fp32 captures and difference stores (§6.1); diff-SAE training with two seeds; `diff --mode diff-sae` with the per-latent standardized null and document-bootstrap bounds (§6.5.3).
- At least 5 seed replicates of A; full match score and `τ` (§6.5.2); `diff --mode match` limited to `SHIFT` candidates among matched pairs, with the replicate null standardized by coverage decile.
- Acceptance: the Phase 2b go/no-go passes.

**Phase 3 — Calibrated truth-set benchmark (weeks 16–21)**
- Tiny-transformer training and the planted-pair construction of §10.3, with sham controls; `planted-v1` (at least 30 pairs and 200 planted variants) released as a standalone package with the §B.12 scoring protocol.
- FQ v0 fit on truth sets (§10.2); QUAL calibration curves over all tested rows with bootstrap confidence intervals.
- **Core formats 1.0:** the formats used end-to-end in Phases 0–3 (identifiers, manifest, provenance, licensing, comparability, `.bfdict`, `.bfmap`, activation stores, knockout logs, FVF for `same-dict`/`diff-sae`/`match` `SHIFT`, truth packages) are reviewed at checkpoint 3 (above) and released as 1.0, published as a standalone document, and `brightfield-formats` is published to crates.io. Formats first exercised in Phase 4 (screens, pan graphs, invariance reports, crosscoder dictionaries, Phase 4 FVF variant types) stay marked provisional at 0.x until then.
- Acceptance: the Phase 3 go/no-go passes in full; `brightfield bench` runs end-to-end on CPU; results are checked into `docs/bench/`.

*End of core product.*

**Phase 4 — Real models, screens, and evidence (extension)**
- Gemma-2-2B and Llama-3.2-1B; `dict import` for Gemma Scope. Dictionaries on Gemma-2-2B are trained on at least 50–100M tokens (stream mode or a cloud GPU), since thinner training inflates the noise floor with under-training artifacts.
- SAEBench runs on Gemma-2-2B and pan-dictionary stability results; the default architecture is **frozen**.
- Confirm candle-mi's differentiable forward pass works for the Phase 4 models (needed for screens); attribution patching is implemented in Brightfield (candle-mi provides gradients, not the method).
- `pan` (§10.4); `match`-mode `INS`/`DEL`/`SPLIT`/`MERGE` (§6.5.2); `diff --mode crosscoder` (BatchTopK); `screen` with attribution-patching triage and exact verification (§10.5); `conserve` (§10.6); flags `P`, `K`, `R`, `C` and tiers (§10.1); FQ v1; intervention scoring for annotations; `invariance` (§10.10); domain enrichment annotation (§6.4).
- InterpBench circuit cases, if the Phase 0 test load succeeded (§B.12.2).
- **CellGemma case study** (Appendix A), after the Gemma-2 work is solid.
- Acceptance: imported Gemma Scope features reproduce published activation behavior on sample features; a full screen of one 16k-feature map on Gemma-2-2B completes (locally, or on a cloud GPU if GPU memory requires) with a reported false-negative bound; reports follow the active / annotated / causal language of §10.7.

**Phase 5 — Pathways (extension)**
- Transcoder training, `graph` command with explicit error nodes, JSON export, and residual breakdowns by prompt category (§10.8).

## 12. Notes for Claude Code

Put the following in `CLAUDE.md` at the repo root:

- Read `SPEC.md` before starting any task; work one milestone at a time and don't start the next until acceptance criteria pass.
- Keep every crate compiling and `cargo test --workspace` green on CPU after each change. Run `cargo fmt` and `cargo clippy -- -D warnings` before finishing a task.
- Follow the language policy (§5.4): all product code is Rust. Never add Python outside `scripts/`, never call Python from Rust, and add a justified row to the §5.4 table before writing any new script.
- Check the go/no-go criteria (§11) at the end of each phase and write the result in the milestone report.
- **Stop at the review checkpoints.** Don't start Phase 2a until checkpoint 1 in §11 has been run and its Critical and Major findings are fixed in the spec, don't start Phase 2b until checkpoint 2 has, and don't release core formats 1.0 or start Phase 4 until checkpoint 3 has. Say so in the milestone report of the phase before each. Phase 4 also waits for Phase 3's hard gate in §11.
- Prefer building on candle-mi and existing formats over reimplementing them. If candle-mi lacks something, note whether it should be upstreamed. Always depend on candle-mi with `default-features = false`.
- Numerical code needs tests against small hand-computed or reference fixtures; use `proptest` for format round-trips and `insta` snapshots for report output.
- Interventions always modify the real activation as specified in §6.6 (raw decoder rows), never the dictionary reconstruction. Every new intervention gets a test proving the error term is preserved.
- Format changes start in Appendix B: update the spec text and its changelog, bump the format version per §B.2, update schemas and test vectors in `formats/`, then implement in `brightfield-formats`. Never read or write a format outside `brightfield-formats`.
- `brightfield-formats` must never depend on candle, candle-mi, CUDA, or other Brightfield crates.
- **From Phase 1 onward** (once `brightfield bench` exists), any change to dictionary training or matching must be re-run against `brightfield bench`; **from Phase 3 onward** (once it scores diffs on truth sets), so must any change to diffing or scoring. Put before/after results in the commit message. Don't merge changes that reduce benchmark precision or recall without an explanation.
- Follow §10.7 wording in all generated reports: never call a feature causal without flag `K`.
- Secrets come only from environment variables. Never add a CLI flag or config field for an API key, and never print or persist one.
- Don't add a dependency without noting why in the commit message; prefer pure-Rust crates.
- Each GPU-dependent test is gated behind its backend's feature, `metal` or `cuda`, and skipped in CI. Load models in bf16 on GPU by default; use fp32 where a test needs it and for difference-store captures (§6.1).
- Diff statistics follow §6.5.3 exactly: resample documents, never tokens; apply the minimum count and effect floor; never report a variant as `PASS` on significance alone.
- Large artifacts (`runs/`, `maps/`, model weights, activation stores) are gitignored.
- When a spec detail is ambiguous, write the question into `docs/open-questions.md` and choose the simplest option rather than guessing silently.

Suggested first prompt: *"Read SPEC.md, including Appendix B, and set up Phase 0 in this order: the workspace and CI; brightfield-formats (identifiers, canonical weights hash, common manifest, provenance, licensing, and comparability types, with test vectors, and no model or GPU dependencies); brightfield-core (config, errors, provenance capture with secret redaction); brightfield-model wrapping candle-mi; then the candle-mi capability checklist and benchmarks. Stop when the Phase 0 acceptance criteria pass, and write the milestone report."*

## 13. Hardware budget

Rough planning estimates for Gemma-2-2B (~2.6B parameters, d_model 2304), to be replaced with measurements in Phase 0. The memory figures are for the RTX 4070 Ti's 12 GB of VRAM; a 16 GB card (4070 Ti Super) gives more headroom everywhere below. The Apple M4 Pro's 24 GiB is shared by the CPU and GPU, and how much of it the GPU may use is measured in Phase 0 (§5.2); these figures are redone for it then.

- **VRAM (4070 Ti):**
  - Gemma-2-2B weights: ~5.2 GB in bf16 (fp32 would be ~10.4 GB, too tight). Load bf16 by default. Difference-store captures need fp32 (§6.1), so Gemma-2-2B diff-SAE work runs on a cloud GPU; SmolLM2-135M in fp32 is ~0.5 GB and fits easily.
  - Capture: weights plus a modest batch of activations fits comfortably.
  - SAE training (16k wide, ~75M parameters): ~1–2 GB including optimizer state and batches. Stream mode (model + SAE together) fits for one model.
  - Two models at once: ~10.4 GB of weights alone, which leaves too little room. **Diffing uses paired stores** (§6.1), loading one model at a time.
  - Attribution-patching screens (backward passes through a 2B model): tight. Use bf16, short sequences, small batches, and gradient checkpointing if available; otherwise run screens on a cloud GPU.
  - 8B models: don't fit at bf16 (~16 GB). Use a cloud GPU; quantized capture is possible locally but changes activations, so it must be recorded in provenance and never mixed with unquantized results.
- **Storage:** activations at bf16 are ~4.6 KB per token per layer, so 50M tokens ≈ 230 GB per layer. For the MVP on SmolLM2-135M (d_model 576, ~1.2 KB per token at bf16), 10–20M tokens per layer is ~12–23 GB and enough. For 16k-wide dictionaries on Gemma-2-2B, plan on at least 50–100M tokens (~230–460 GB per layer), so use stream mode or a cloud GPU; thinner training inflates the noise floor. A 2 TB NVMe drive holds a useful working set; replicate sets and paired diff stores are the main consumers.
- **Store vs stream:** store mode pays disk once and is worth it when training several dictionaries on the same activations (seed replicates, width sweeps) and for any diffing. Stream mode pays model compute every run but uses no disk; use it for one-off single-model dictionaries.
- **Capture compute:** a forward pass costs ~2 × params FLOPs per token, so 50M tokens on a 2.6B model ≈ 2.6 × 10¹⁷ FLOPs. On a 4070 Ti at realistic bf16 utilization that's a few hours; 10–20M tokens is roughly an hour. On CPU it would take days. The M4 Pro's rate is measured in Phase 0.
- **Dictionary training compute:** roughly 6 × 75M ≈ 4.5 × 10⁸ FLOPs per token, or ~2 × 10¹⁶ FLOPs for 50M tokens: tens of minutes on the 4070 Ti, hours on CPU. Likely compute-bound rather than disk-bound. Measure before optimizing.
- **When to rent:** the target models (§3), 8B models, full screens that don't fit, or large replicate sweeps you want finished overnight. Copy back feature maps and reports, not raw activation stores.

## 14. Future direction (not in scope for v1)

Genomics became useful at scale as a stack, not a single tool: instruments, then standard formats, then benchmarked pipelines, then truth sets, then shared reference databases and browsers. Phases 0–5 of Brightfield cover the pipeline, formats, and truth sets. The remaining layers are the long-term direction:

| Genomics layer | Example | Brightfield counterpart (future) |
|---|---|---|
| Population database | gnomAD | A public catalog of features across many open models: how often each recurs across seeds, sizes, and families, with stable IDs and evidence |
| Curated interpretations | ClinVar | Features and variants with established causal effects, each with its evidence and reviewer notes |
| Browser | IGV, UCSC Genome Browser | An interactive viewer for maps, diffs, evidence, and residuals |

**Why not now:** each needs a trustworthy pipeline first, plus compute and contributors well beyond one developer. A catalog built on an uncalibrated pipeline would spread mistakes at scale. And as in genomics, these layers can be built later, or by others, on top of good formats.

**What v1 does to keep the door open** (cheap now, painful to retrofit):
- Stable, hashed feature and dictionary IDs (§7.2).
- Full provenance (§7.4).
- Evidence flags and quality scores stored per feature and variant (§10.1, §10.2).
- License and redistribution fields (§7.5).
- Comparability keys and merge rules (§7.6).

Nothing in Phases 0–5 should be built for these layers directly. Revisit after Phase 3 passes its go/no-go check.

## 15. Risks and open questions

- **GPU memory ceiling:** the 4070 Ti's 12 GB limits development there to ~2–3B models and makes screens tight; how much of the M4 Pro's 24 GiB the GPU may use hasn't been measured. Mitigations: bf16, paired stores, small batches, and cloud GPUs for the rest.
- **Target-model support:** candle-mi 0.2.3's source has no match for "expert", "moe", "router" or "mixture", and running weights that don't fit on one GPU isn't specified (§5.2). Mitigation: check candle-mi against each target model before its first run, and upstream what's missing (§12).
- **Metal support:** Metal is the primary backend, but whether the hooks, interventions and training steps Brightfield uses run on it through candle-mi, bf16 included, hasn't been checked (§5.2). Mitigations: Phase 0's checklist; for what doesn't run, a documented workaround on CUDA and the CPU (§11, Phase 0's go/no-go); and upstreaming what's missing (§12). ROCm would also need upstream work if AMD hardware is adopted later.
- **CellGemma case study:** needs Gemma 4 architecture support in candle-mi (not currently listed), a cloud GPU (~16 GB at bf16, about twice that for fp32 difference captures), and careful handling of its extended vocabulary. Published critiques of the model are early and should be tested, not assumed (Appendix A).
- **Dependency youth:** candle-mi is young and has raised its minimum Rust version several times. Pin versions and keep the wrapper thin.
- **Seed instability:** dictionaries learn different features across seeds, and TopK is worse than ReLU + L1 here. The noise floor, pan-dictionary, and architecture choice in Phase 1 are the mitigations.
- **Feature matching is ill-posed:** prefer `same-dict` and `diff-sae` modes; treat `match` results as provisional without a measured noise floor.
- **Annotation cost and bias:** LLM labels can be confidently wrong; scores and human overrides must stay visible in every report.
- **Truth-set realism:** planted mechanisms in small models may be cleaner than real ones in large models, so benchmark scores can overstate real-world accuracy. Keep adding harder truth sets, and report results per difficulty level.
- **Screen cost:** exact single-feature screens scale with features × prompts; attribution-patching triage is required, and pairwise screens must be sampled.
- **Untested statistics:** the tests, nulls, and effect floors in §6.5.3 are reasoned designs, not yet validated. Phase 3 truth sets are where they're checked, and defaults (effect floors, thresholds) may change as a result. The crosscoder null is left open until Phase 4, when crosscoders are built, and is decided on truth sets (§6.5.3).
- **Cloud dependence for fp32 diffs:** fp32 weights take 4 bytes per parameter, so Gemma-2-2B's 2.6B take ~10.4 GB of a 12 GB GPU before any activations (§13). The largest model whose fp32 captures and diff-SAE training fit in 12 GB, or on the M4 Pro, hasn't been measured (question S21 in `docs/open-questions.md`); beyond it, diff-SAE work depends on rented GPUs.
- **Overlap with active research:** several groups are building diffing toolkits and evaluations. Interoperate and contribute (especially planted-difference truth sets) rather than duplicate.
- **Licensing:** check model, dictionary, and truth-set licenses before redistributing any derived maps.
- **Open:** should `.bfmap` also support single-file packaging (e.g. zip) for sharing? Should FVF support multi-sample diffs (cohort studies across many checkpoints)? Should cross-architecture diffing be a v2 goal?

## 16. Prior art and references

Brightfield builds on or interoperates with:

| Work | What it provides | Brightfield use |
|---|---|---|
| candle-mi (crate, docs.rs/candle-mi) | Rust hooks, interventions, SAE/transcoder loading and training on candle | Model layer (§5.1) |
| Circuit tracing (Anthropic; github.com/decoderesearch/circuit-tracer) | Attribution graphs on open-weight models | Phase 5 method and export target |
| InterpBench (arXiv 2407.14494; github.com/FlyingPumba/InterpBench) | Semi-synthetic transformers with known circuits | Truth set (§10.3) |
| SAEBench (arXiv 2503.09532; github.com/adamkarvonen/SAEBench) | Eight-metric SAE evaluation suite | Architecture evaluation via export (§9) |
| Paulo & Belrose, "SAEs trained on the same data learn different features" (arXiv 2501.16615) | Seed instability; shared vs orphan features | Noise floor, pan-dictionary (§10.4) |
| Minder et al., crosscoder sparsity artifacts (arXiv 2504.02922); Dumas, Minder, and Nanda, diff-SAE results ("What We Learned Trying to Diff Base and Chat Models", LessWrong, 2025-06-30, lesswrong.com/posts/xmpauEXEerzYcJKNm) | BatchTopK crosscoders; diff-SAEs; KL-recovery evaluation | Diff modes (§6.5) |
| Jiralerspong and Bricken, cross-architecture model diffing with Dedicated Feature Crosscoders (arXiv 2602.11729) | Cross-architecture model diffing | Future work |
| Paulo et al., "Automatically interpreting millions of features" (arXiv 2410.13928; github.com/EleutherAI/delphi) | Detection, fuzzing, and intervention scoring | Annotation scoring (§6.4) |
| Kramár et al., AtP\* (arXiv 2403.00745) | Attribution patching with failure-mode fixes and false-negative bounds | Knockout screens (§10.5) |
| Lan et al., universal feature spaces across LLMs (arXiv 2410.06981) | Cross-model feature pairing and space similarity | Conservation (§10.6) |
| CellGemma (Google DeepMind, Dec 2026; huggingface.co/google/cellgemma-e4b; report at storage.googleapis.com/deepmind-media/gemma/cellgemma-report.pdf) | Open cell-response model with per-gene tokens; background-corrected predictions; baseline-relative evaluation | Case study target; background correction (§6.5); baselines (§10.3) |
| Ouyang, "CellGemma isn't mechanistic" (LessWrong, Dec 2026) | Early critique using equivalent-SMILES tests and mechanism-of-action comparisons | Invariance tests (§10.10); hypotheses for Appendix A |
| Flint (Recursive, Oct 2026; huggingface.co/RecursiveSI/flint; recursive.com/updates/introducing-recursive-flint) | Open-weight mixture-of-experts model, 39.8B total and about 2.5B active parameters, whose maker says its automated research system chose its expert configuration, quantization and kernels | Example target model (§3) |
| Ripple-65B Preview (Ricursive Intelligence, Dec 2026; huggingface.co/ricursiveAI/Ripple-65B-Preview; ricursive.com/ripple) | Open-weight dense 65B model with a 1,048,576-token context, released in BF16 and NVFP4, with a BF16 base model | Example target model (§3) |

## 17. Changelog

**v0.25**
- Layer L5 of `docs/plan-spec-fixes.md`: composed identifiers and references. Appendix B goes to formats 0.8 (§B.14). The owner's decisions behind it are in `docs/open-questions.md` (2026-12-12).
- §7.2 and §10.2 follow Appendix B: a dictionary ID records the hash scheme its hashes were computed with, and a map records the seed replicate FQ used by its dictionary reference. §7.2's example is computed from a fixture (§B.13).

**v0.24**
- Layer L4 of `docs/plan-spec-fixes.md`: the hash rules. Appendix B goes to formats 0.7 (§B.14). The owner's decisions behind it are in `docs/open-questions.md` (2026-12-12).
- §5.4: a model file is converted to safetensors when candle can't read it, or when it is a local model's weights, since a local model's identity covers only safetensors.
- §6.1 and §7.2 use Appendix B's hashes: a store records its corpus's hash (§B.9), and a local model is identified by the local weights hash of its files (§B.4.1).

**v0.23**
- The end of Phase 3 is a hard gate (owner, 2026-12-12). §11: Phase 4 starts only after a third review checkpoint, and after one run of Phase 3's go/no-go, on the code as it stands after that checkpoint's fixes, in which both modes meet both bars. When a mode's false discovery rate check fails, its QUAL may still ship labeled uncalibrated, at formats 0.x, but Phase 3 isn't accepted; its acceptance needs the check passed in full. A reassessment may change the approach and rerun. From the first run on, only the owner changes the check itself: its bars with α's value, `planted-v1`'s cases and don't-care rule, the modes and the variant types each can call, and the rule for estimates. Checkpoint 3 runs once the go/no-go has passed in full and Phase 3's milestone report records it. It reviews the whole core again and every section Phase 4's bullets name, against Phases 0–3, and the core formats are released as 1.0 after its Critical and Major findings are fixed. §3 and §12 follow.
- No format changes.

**v0.22**
- Layer L3 of `docs/plan-spec-fixes.md`: the schemas of the content that gets hashed. Appendix B goes to formats 0.6 (§B.14). The owner's decisions behind it are in `docs/open-questions.md` (2026-12-11).
- §5.5: `brightfield validate` uses `brightfield-formats`' validator, which decides where a schema can't.
- §6.2, §6.6, §7.2, §11 and §12: a dictionary holds no input normalization. A trainer that scales its inputs folds the constant into the tensors, so knockout has no normalization to undo, and the weights hash covers no normalization settings.
- §11: in Phase 0's acceptance, re-saving a dictionary reproduces its ID when the dtype is the same.

**v0.21**
- §5.4: a row for `scripts/goodhart-gate/check.py`, the independent reference for `goodhart-gate`'s conformance vectors (GQ8, owner, 2026-12-11). §5.5: `goodhart-gate` has code, with its contract at v0.2; that version's changes are in `crates/goodhart-gate/SPEC.md` §11.
- No format changes.

**v0.20**
- Apple Metal is the primary development backend, on an Apple M4 Pro with 24 GiB of unified memory; if heavy optimization comes, it targets Metal first (owner, 2026-12-11). CUDA on the RTX 4070 Ti is the second backend, the CPU the fallback, and cloud NVIDIA GPUs run the target models. Header, §2, §3, §5.1's build flags (`metal` and `cuda` features), §5.2, §6.1, §6.4, §11 (Phase 0's go/no-go, checklist, benchmarks and acceptance; Phase 4's acceptance), §12, §13 and §15. Phase 0's go/no-go needs CPU and at least one GPU backend; a GPU backend candle-mi fails on gets a documented workaround. candle-mi 0.2.3's `from_pretrained` never chooses Metal and loads every model in F32. Not yet checked, and checked in Phase 0: building a model on a Metal device, whether the hooks, interventions and training steps Brightfield uses run on Metal, bf16 on its Metal path, and how much of the unified memory the GPU may use. Open question C-9 is decided.
- Base and fast versions (§5.2), after CortenForge's soft-body code (owner, 2026-12-11): each numerical kernel of Brightfield's gets a base version, plain Rust on the CPU in a new crate, `brightfield-kernels` (§5), never removed, and its fast versions are graded against it. Which kernels, and how they are graded, is open question K1, decided at the start of Phase 1. §7.4: whether a backend repeats a forward pass and a training step bit for bit is measured in Phase 0, not assumed. §10.3: whether a truth-set package regenerates exactly depends on that measurement. §11: Phase 0's repeatability item, and Phase 1's `brightfield-kernels` deliverable and acceptance.
- No format changes.

**v0.19**
- §5 and §5.5: `goodhart-gate`, a separate component with its own spec, `crates/goodhart-gate/SPEC.md` at v0.1 (owner, 2026-12-11). It comes before L3 in `docs/plan-spec-fixes.md`. It has no code yet.
- §5.5: the rule that crates read and write formats only through `brightfield-formats` names the `brightfield-*` crates.
- No format changes.

**v0.18**
- Brightfield is built for large open-weight models: tens of billions of total parameters and more, including mixture-of-experts models, mixed attention, long contexts, quantized releases, and models built largely by automated AI research (owner, 2026-12-10). Flint and Ripple-65B Preview are examples (§16). §3 separates the models Brightfield is built for from the small ones it is developed on, and the header and §2 say the 12 GB GPU is for development. §5.2 and §13 add the target models to cloud GPUs; running weights that don't fit on one GPU isn't specified yet. §15: the VRAM ceiling limits development, and a new risk covers candle-mi's support for the target models. §10.5 and §11's Phase 4 say "the Phase 4 models" where they said "the target models", a term §3 now defines. No rule or format changes. `docs/plan-spec-fixes.md` says which layer carries what, and `cargo xtask lint-claims` retires the old wording that made the 12 GB GPU the target.

**v0.17**
- Layer L2 of `docs/plan-spec-fixes.md`: encodings, grammars, and names. Appendix B goes to formats 0.5 (§B.14).
- §5.1: the hook mapping, read from candle-mi 0.2.3's source. `mlp_in` is the input the MLP receives, after its norm.
- §6.2: Matryoshka is a way of training, not an `arch`.
- §6.5.4: a component patch replaces the tensor the component adds to the residual stream (§B.4.4).
- §10.3: a truth-set package has a name and a version (§B.4.5).

**v0.16**
- Layer L1 of `docs/plan-spec-fixes.md`: conformance, versioning, traceability, and the plan's own rules. Appendix B goes to formats 0.4 (§B.14).
- §11: two review checkpoints, before Phase 2a and before Phase 2b. They replace the one before Phase 2b, whose premise that Phases 0–2a don't use the variant statistics was false. Phase 2a gets a go/no-go, which checks calibration only, and the go/no-go labeled Phase 2 is Phase 2b's, as are `match` and `diff-sae`; `same-dict` and flag `A` are Phase 2a's. The time box covers Phases 4–5 once they're planned, and §12's bench rule covers diffing and scoring from Phase 3, when diffs are first benchmarked.
- Contradictions where one side was out of date: `match` needs at least 5 replicates, so A's dictionary is trained at least 6 times; the `null` examples and §10.2's `diff-sae` null; coverage statistics come from the statistics stores; §7.2's `hash12` covers encoder and normalization settings; flags `A` and `P` use ≥; the crosscoder null is a Phase 4 decision; the fp32 memory risk gives its arithmetic, not a size limit; bf16's precision; the §5 tree lists `bench/`, `panels/`, `invariance/`, `cases/`, `runs/`, `maps/`, and `xtask/`; two references.
- Appendix C: a table of default values stated in more than one place. `cargo xtask lint-claims` checks the mentions its patterns find.
- §5.5 points to §B.13 for conformance.
- Citations: circuit-tracer moved to `decoderesearch`; arXiv 2602.11729 is Jiralerspong and Bricken's crosscoder paper; the diff-SAE results are Dumas, Minder, and Nanda's post.
- Appendix A, checked against the model cards, configs, technical report, tokenizer, and transformers' implementation (sources listed there): CellGemma's parent is `google/gemma-4-E4B-it`, which v0.12 had replaced with the pretrained model; gene tokens also occur inside perturbation descriptions, so the shared prefix is short, and §6.5.1's `--shared-prefix` now ends where the two tokenizations first differ; Gemma 4 E4B's keys and values aren't unified, and its last 18 layers reuse those of layers 22 and 23.
- Not recorded before: v0.6 added FVF's INFO key `COV_RATIO_ADJ`, and a later version renamed it `LOG2R_ADJ` without a changelog entry.

**v0.15**
- SPEC.md moves into the repository. The five-reviewer review of v0.14 is in `docs/reviews/spec-v0.14/REVIEW.md`. Its findings are being fixed one layer at a time, in the order set out in `docs/plan-spec-fixes.md`.
- §5.4 gains a row for an independent Python reference that recomputes conformance test vectors.
- No format changes.

**v0.14**
- Review checkpoint added before Phase 2b: an independent review of the statistics, KL recovery, quality scores, truth sets, and their formats, checked against Phase 0–2a results, with a suggested prompt; Claude Code stops after Phase 2a until it's done (§11, §12).

**v0.13** — fixes from a second independent review:
- Planted pairs are tiny trained transformers on synthetic token tasks, with real documents and logits, each with a sham continued-training control that defines don't-care regions; construction and sizing specified (≥30 pairs, ≥200 variants) (§10.3).
- `diff-sae` and `crosscoder` evaluation stores must meet the fp32 rule; coverage statistics move to larger statistics stores; `--like` captures (§6.1).
- `diff-sae` null redesigned: realistic difference directions at matched positions and magnitudes, standardized per latent, plus a document-bootstrap lower bound in the effect floor (§6.5.3).
- `same-dict`: minimum documents as well as firings, bootstrap recomputes background correction, QUAL capped at 50, `DEL` defined as zero firings in B. `match`: ≥5 replicates, decile z-scores pooled, two-sided; every matched pair tested as a `SHIFT` candidate, `MATCH` rows optional and untested.
- Calibration per mode with hierarchical bootstrap; Phase 3 go/no-go uses recall over callable types and observed FDR among `PASS` ≤ 2α.
- `surface_form` uses an absolute within-set variation scale; Phase 1 gets basic matching; `τ` from a Gaussian mixture; KL-recovery defaults (top 50, 95th percentile of 100 random sets, diff-SAE bias reported as a mean-shift term).
- Core formats go to 1.0 after Phase 3; Phase 4 formats stay provisional. CLI walkthrough rebuilt to run end to end; FQ wording and regularization; CellGemma GPU sizes and `diff-sae` dependency on KL patching.
- Appendix B updated to formats 0.3 (§B.14).

**v0.12** — fixes from an independent review:
- Diff statistics rewritten (§6.5.3): each mode has its own test, null, effect floor, and minimum count; documents, not tokens, are resampled; the FDR family is defined. `same-dict` uses a paired document bootstrap; `diff-sae` gets a new `DIFF` variant type tested against matched random directions, with a seed-stability requirement; `match` calls only `MATCH`/`SHIFT` until pan-dictionaries exist (Phase 4), with a coverage-stratified replicate null; the crosscoder null is left to Phase 4.
- Written matching algorithm (§6.5.2) and KL-recovery patch definitions for every variant type, plus a random-feature baseline and a sanity test (§6.5.4).
- fp32 *capture* required for difference stores, not just fp32 storage, with a measured bf16 exception; unsampled evaluation stores for KL recovery (§6.1).
- Extended vocabularies: diffs restricted to identical documents or positions before the first added token (§6.5.1).
- QUAL calibration is conditional on a named truth-set version, uses all tested rows with confidence intervals; `planted-v1` sized at ≥200 planted variants with don't-care regions; FQ defined as a logistic model fit on truth sets, v0 in Phase 3 and v1 in Phase 4 (§10.2, §10.3).
- Evidence tiers cover every flag combination; flags fill in by phase (§10.1). Invariance uses ICC(1) with minimum activity and a defined `surface_form` rule (§9).
- InterpBench made optional, with a Phase 0 test load and circuit scoring in Phase 4 (§10.3).
- Milestones: Phase 0 candle-mi capability checklist (bf16, mid-model forward passes, SAELens loading, BatchTopK on CUDA, `HF_TOKEN`, InterpBench load); provisional default architecture in Phase 1, frozen in Phase 4; Phase 2 split into 2a and 2b; go/no-go checks updated; Gemma-2-2B token budget (§11, §13).
- CLI examples rewritten around SmolLM2 and evaluation stores; first Claude Code prompt corrected (§8, §12).
- CellGemma: base model corrected to `google/gemma-4-E4B`; architecture checks for per-layer embeddings and unified keys and values; experiment 1 reduced to a feasibility check before the first gene token; enrichment controls for expression-rank order (Appendix A).
- Appendix B updated to formats 0.2 (see §B.14).

**v0.11**
- Formats specification merged into this file as Appendix B (was a separate FORMATS.md); still normative and versioned separately, and published standalone at formats 1.0. References updated to §B.x.

**v0.10**
- Formats split into a standalone, normative FORMATS.md (now Appendix B), versioned separately; §7 now summarizes it (§5.5, §7).
- New `brightfield-formats` crate: readers, writers, and validators with no model or GPU dependencies, published separately; `brightfield validate` command.
- Truth sets released as standalone packages with a defined scoring protocol (§10.3, §B.12).
- Project renamed from Locus to Brightfield: crates `brightfield-*`, binary `brightfield`, map directories `.bfmap` (the genomics glossary entry "Locus / gene" is unchanged).
- Milestones and Claude Code notes updated: formats built phase by phase, formats 1.0 reviewed at the end of Phase 3.

**v0.9**
- New §14, Future direction: feature database, curated catalog, and browser named as long-term goals and explicit v1 non-goals; sections after it renumbered.
- New §7.5 licensing and redistribution fields, with export checks.
- New §7.6 comparability keys and rules for comparing or merging outputs.

**v0.8**
- Language policy: Rust for the whole product; Python only in `scripts/` for listed, justified uses, connected through files only (§5.4).
- Phase 0 reference fixtures try a Rust-only cross-check (candle-mi vs candle-transformers) before any external reference.
- Go/no-go checks for each phase, plus a time box (§11).
- Claude Code notes and Appendix A updated to match.

**v0.7**
- MVP model changed from GPT-2 small to SmolLM2-135M (Llama architecture, supported by candle-mi), with SmolLM2-135M-Instruct as the Phase 2 fine-tune pair (§3, §5.2, §11).
- fp32 difference stores via `reads --diff-against`; diff-SAEs refuse bf16 inputs (§6.1, §6.2, §8).
- KL recovery restricted to residual-stream hooks, with labeled component-patch variant; per-position distribution reported (§6.5).
- p-values, q-values, and `FILTER` moved to Phase 2; calibration stays in Phase 3 (§11).
- Enrichment uses the corpus's own domain tokens as the universe, with defined top-token cutoffs and a rank-based option (§6.4).
- Invariance tests pool activations over the input span and use a within- vs across-set variance ratio (§9).
- Background correction uses a pseudocount and excludes dead features; FQ labeled a heuristic until calibrated; SAEBench check required on a supported model before freezing defaults; Appendix A notes on Gemma 4 per-layer embeddings and expected diff size.

**v0.6**
- Domain-grounded annotation via gene-set enrichment with FDR; counts toward flag `P` (§6.4, §10.1).
- Background correction for `SHIFT` calls; FVF 0.5 adds `##background_correction` and `COV_RATIO_ADJ` (§6.5, §7.3).
- Diff requirement relaxed from "same tokenizer" to "same tokenization of the diffed corpus," with handling for extended vocabularies (§6.5).
- Invariance tests ("synonymous inputs") with per-feature invariance scores and a `surface_form` flag (§9, §10.10).
- Mandatory simple baselines in `brightfield bench` (§10.3).
- CellGemma case study added as a Phase 4 extension (Appendix A); prior-art table and risks updated.

**v0.5**
- Retargeted to an RTX 4070 Ti (12 GB) via CUDA, with CPU fallback and cloud GPUs for large jobs; ROCm moved to optional future work (header, §3, §5.2).
- `burn` dependency and the ROCm decision task removed; Phase 0 now benchmarks CUDA and CPU and checks Gemma-2-2B fits in VRAM (§5.2, §11).
- Paired activation stores for diffing, so only one model is in VRAM at a time; CLI updated (§6.1, §6.2, §8).
- Hardware budget rewritten for 12 GB VRAM, with 10–20M-token MVP captures and guidance on when to rent (§13).
- Annotation defaults adjusted for a 12 GB GPU: Claude API as explainer, small local model or API as scorer (§6.4).
- Risks updated: VRAM ceiling and single-backend dependence replace the ROCm gap (§15 as of v0.9).

**v0.4**
- Knockout uses raw decoder rows, undoes input normalization, and specifies positions (§6.6).
- QUAL: mode-specific nulls, FDR q-values with a `FILTER` column, and no longer described as an error probability (§10.2, §7.3).
- `same-dict`, `diff-sae`, and `crosscoder` require a fine-tune lineage; `same-dict` validity check (§6.5).
- KL recovery defined precisely for every diff mode (§6.5).
- FVF 0.4: `QVAL` and `FILTER` columns; `same-dict` and diff-dictionary headers (§7.3).
- candle-mi built with `default-features = false`; toolchain pinned; hook-name mapping table (§5.1).
- Pluggable annotation backend (Claude API or local model) with separate explainer and scorer (§6.4).
- Flag `P` defined by AUROC; replicate cost corrected to 3–5×; one-to-many matching across widths; screens depend on candle-mi's differentiable forward; greedy matching above 8k features; template labels for positional and unigram features.

**v0.3**
- Ablation method specified exactly; reconstruction error is always preserved (§6.6).
- Dictionary IDs include seed and weight hash (§7.2).
- Screens use attribution-patching triage, exact verification, and a false-negative bound (§10.5); interventions reuse cached prefix activations.
- Activation store is binary shards plus a Parquet index; new stream mode with shuffle buffer; storage and compute estimates corrected (§6.1, §13).
- Secrets read only from environment variables and redacted from provenance (§7.4).
- Toy truth set moved to Phase 1; benchmark rule in CLAUDE.md applies from Phase 1 (§10.3, §11, §12).
- Diff modes: `same-dict` default, `match`, `diff-sae`, and BatchTopK `crosscoder` in Phase 4; KL-recovery evaluation (§6.5).
- Evidence flags replace the strict tier ladder; probe data must be independently labeled (§10.1).
- QUAL defined as an empirical p-value against seed replicates; FQ marked heuristic outside truth sets (§10.2).
- Model layer builds on candle-mi; ROCm gap made an explicit Phase 0 decision (§5).
- Annotation uses detection and fuzzing scoring and records the Claude model and prompt version (§6.4).
- Rust edition 2024; Phases 0–3 marked as core; reproducibility defined as within tolerance; FVF examples clarified (tabs, MERGE row, per-child coverage), format version 0.3.

**v0.2** — Added §10, Lessons from genomics, and the truth-set milestone.

**v0.1** — Initial draft.

## Appendix A. Case study: CellGemma (Phase 4)

**Why:** CellGemma is an open (Apache 2.0) model from Google DeepMind that predicts how human cells respond to drugs, CRISPR edits, cytokines, and treatments. It's trained from the instruction-tuned Gemma 4 E4B checkpoint, first by continued pretraining on cell sentences and then by supervised fine-tuning, on about 500 billion tokens in all, and it gives each of ~20,000 human genes its own token. That makes it an unusually good Brightfield target: a fine-tune with a named parent, a domain with curated external ground truth (gene sets, drug mechanisms), and a live scientific question about whether the model learned biology or surface patterns.

**Models:** `google/cellgemma-e4b` (B) and its parent, the instruction-tuned `google/gemma-4-E4B-it` (A). The technical report says "CellGemma is fine-tuned from a Gemma 4 instruction-tuned checkpoint" (§M.1.2), and the model card's `base_model` field names `google/gemma-4-E4B-it`; the card's prose links the pretrained `google/gemma-4-E4B`, which is the parent's own base. Diffing against the pretrained model would mix the instruction-tuning change into the result. Re-verify both IDs and licenses from the model cards before starting.

**Prerequisites**
- Gemma 4 architecture support in candle-mi (not in its currently listed backends). Add upstream or via candle-mi's custom-backend path.
- A cloud GPU: the model card lists ~8B parameters including embeddings (~4.5B effective), roughly 16 GB at bf16, so ≥24 GB for bf16 work and ≥40 GB for the fp32 captures that `diff-sae` needs (§6.1). Quantized local capture is allowed for exploration only and must not be mixed with unquantized results.
- **Architecture checks** before planning captures or trusting KL recovery (§6.5.4): Gemma 4 E4B gives each layer its own per-layer token embeddings, computed from the token IDs. Its keys and values have separate projections (`attention_k_eq_v: false`), but its last 18 layers (`num_kv_shared_layers: 18`, layers 24–41) compute none of their own: in transformers' implementation they reuse those of layer 22 (sliding-window layers) or layer 23 (global layers). So `B_rest(h)` from a hook after layer 22 also depends on keys and values computed from the unpatched stream. Confirm where residual-stream hooks sit, and confirm that patching the residual stream at a layer fully determines what comes after it. If later layers read per-layer embeddings or cached state directly, `B_rest(h)` must also be given those inputs. Otherwise KL recovery is unsupported for this model, and so is `diff-sae`, whose test statistic is a KL contribution (§6.5.3); experiment 1 then runs `same-dict` only.
- An input corpus in CellGemma's expected format, built from the public datasets it documents. Per the model card, a prompt has a preamble, a perturbation description, a `Source:` cell sentence (the top 1,000 expressed genes, one token each), a `Mean Global prediction:` list, and a `Target:`, wrapped in the Gemma 4 turn format. Record the exact prompt format version in provenance.
- Gene-set files (GMT) for Gene Ontology and Reactome; public mechanism-of-action annotations for a panel of drugs.
- RDKit scripts in `scripts/` for SMILES variants and chemical fingerprints (§5.4); their outputs feed `brightfield invariance` and the Tanimoto baseline as files.

**Experiments**
1. **Feasibility check: what did fine-tuning change before the genes?** In the model card's two example prompts, gene tokens fill the gene lists and also occur inside the perturbation description. Gene tokens aren't special tokens, so they also match inside ordinary text: the first one falls inside the drug's SMILES string in the card's Panobinostat example, and at the start of the description in its MYC knockdown example. In a causal model every later position is conditioned on them, so the diff is restricted to the positions where both models' tokenizations agree (`--shared-prefix`, §6.5.1): at most the preamble and part of the perturbation description. Run `same-dict` and `diff-sae` there and report KL recovery if the architecture checks allow it. This is deliberately small; it answers whether fine-tuning changed how the model reads perturbation descriptions. If the diff is thin, the write-up says so rather than over-reading it.
   **Main result: a single-model map of B**, built over all positions, including gene tokens. Experiments 2–4 use this map.
2. **Do features correspond to biology?** Run enrichment annotation (§6.4) on B's features against GO and Reactome. Cell sentences list genes in expression order, so features that track position in the list will appear to "enrich" for highly expressed housekeeping genes. Exclude features flagged `positional`, and add a baseline that enriches each feature's top genes by expression rank alone. Report how many features show significant enrichment after FDR correction, compared with a random dictionary, a shuffled-gene baseline, and the rank-only baseline.
3. **Meaning or spelling? (synonymous inputs)** For a panel of drugs, generate several equivalent valid SMILES spellings of each molecule and run `brightfield invariance`. Features that track chemistry should be invariant; features that track the string won't be.
4. **Mechanism vs chemical similarity:** group drugs by mechanism of action and test whether B's internal representations cluster drugs by mechanism beyond what chemical fingerprint similarity (e.g. Tanimoto) already explains. Tanimoto similarity is the mandatory baseline (§10.3).

**Sources for the facts above** (checked 2026-12-09): the model card and `config.json` of `google/cellgemma-e4b` (revision `6212145e`), `google/gemma-4-E4B` (`11b8250e`), and `google/gemma-4-E4B-it` (`4ecc2ba6`); the CellGemma technical report (§M.1.2 and abstract); transformers' `configuration_gemma4.py` and `modeling_gemma4.py` (main at `4e572ec9`). Gene-token positions were measured with the card's own prompt-building code and its tokenizer (`tokenizers` 0.23.3), on the first cell of each example dataset.

**Framing:** an early public critique reports that CellGemma's predictions shift under equivalent SMILES spellings and that its internal representations track mechanism worse than a simple chemical-similarity baseline. Experiments 3 and 4 test those claims independently. Report results neutrally either way; the point is a reproducible method, not a verdict on the model.

**Deliverables:** feature maps for B (published if licenses allow), the feasibility diff of A vs B, an enrichment table, invariance and mechanism reports with baselines, and a short write-up.

**Acceptance:** all four experiments run end-to-end from configs in `cases/cellgemma/`; every result is shown next to its baseline and null; provenance records model revisions, prompt format, gene-set versions, and quantization status.


## Appendix B. Formats specification (normative)

**Formats version:** Draft 0.8, versioned separately from the rest of this spec (§B.2).
**Scope:** file formats, identifiers, quality fields, and benchmark packages for mapping and diffing neural-network features.
**Relationship to the tool:** this appendix is normative and independent of any implementation. The Brightfield tool described in the rest of this spec is one implementation; any program that reads and writes these formats and passes the conformance tests (§B.13) is conformant. When the formats reach 1.0, this appendix is published as a standalone document so other tools can adopt it without the rest of the spec.

The key words MUST, MUST NOT, SHOULD, and MAY are used as in RFC 2119.

### B.1 Design principles

- **Tool-independent:** every file can be read without running Brightfield. Formats use widely supported containers: JSON, Apache Parquet, safetensors, and tab-separated text.
- **Self-describing:** every file or directory carries its format name and version.
- **Traceable:** every output records how it was made (§B.7) and what it may be compared with (§B.9).
- **Shareable by design:** every output records its licensing status (§B.8), so outputs can be aggregated and republished safely.
- **Forward-compatible:** readers ignore unknown fields; writers never repurpose existing ones.

### B.2 Versioning

- **Version strings:** a version is `MAJOR.MINOR`: two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them. A reader rejects a file whose version string has any other form. `rule:version.syntax`
- **Before 1.0:** while MAJOR is `0`, any change may break compatibility, so a reader accepts a `0.x` file only if it implements exactly that version. `rule:version.zero-major-exact`
- **From 1.0:** MINOR changes are additive (new optional fields, new enum values readers may treat as unknown), so a reader that implements any version of a MAJOR accepts every MINOR version of that MAJOR, older or newer. `rule:version.same-major-any-minor`
- A reader rejects every other well-formed version, with an error that names the format, the file's version, and the versions it implements. `rule:version.reject-unsupported`
- **MAJOR** changes may break compatibility. From 1.0, fields MUST NOT change meaning within a MAJOR version; a field whose meaning changes gets a new name.
- **Operation `version.check`** (§B.13): the input is an object with exactly two keys: `implemented`, an array of the well-formed version strings a reader implements, and `file`, the string a file declares as its version. A vector whose input has any other form is invalid. The result is `{"outcome": "accept"}`; or `{"outcome": "reject", "reason": "malformed"}` when `file` breaks rule `version.syntax`; or `{"outcome": "reject", "reason": "unsupported"}`.
- **Appendix and format versions:** this appendix has its own version, listed at the top, separate from tool versions. Each format also has its own version, recorded in its manifest's `format_version` (§B.5) or in its header, and listed below. A change to this appendix that changes a format bumps that format's version too.

| `format` (§B.5) | Defined in | Version | Status |
|---|---|---|---|
| `activation-store` | §B.6.2 | 0.8 | core |
| `bfdict` | §B.6.3 | 0.8 | core; crosscoder dictionaries provisional until Phase 4 |
| `bfmap` | §B.6.1 | 0.8 | core |
| `knockout-log` | §B.6.4 | 0.8 | core |
| `fvf` | §B.11 | 0.11 | core; variant types first used in Phase 4 provisional until then |
| `bench-package` | §B.12 | 0.8 | core |
| `bench-results` | §B.12.3 | 0.8 | core |
| `screen` | §B.6.5 | 0.8 | provisional until Phase 4 |
| `pan-graph` | §B.6.6 | 0.8 | provisional until Phase 4 |
| `invariance-report` | §B.6.7 | 0.8 | provisional until Phase 4 |

- **Hash scheme:** the hashes and identifiers this appendix defines (§B.3's file-set hash, §B.4, §B.5's content hash, §B.7's `config_hash`, §B.9), and §B.3's rules for the JSON they hash (`json.integer`, `json.canonical`, `json.f32-exact`, `json.hashed-object`), form one hash scheme, with an integer version, currently `5`. The version changes whenever one of those rules changes what it computes. Every manifest records, as `hash_scheme` (§B.5), the version its hashes and IDs were computed with. Before 1.0, a formats bump may change the scheme, and with it the IDs of existing dictionaries and features. From 1.0, a scheme change is a MAJOR change of every format. `rule:version.hash-scheme-recorded`

### B.3 Common conventions

- **Text:** UTF-8, Unix line endings. A file read as text, such as `generator.json` or `tokenizer.json`, is its bytes as UTF-8, with nothing removed, not even a byte-order mark, and is refused when they aren't UTF-8. `rule:text.utf8`
- **Hashes** that this appendix defines: SHA-256, written as lowercase hex. Short forms use a prefix of the full hash; the length is stated wherever a short form is used.
- **Timestamps:** RFC 3339 in UTC (e.g. `2026-12-09T19:30:00Z`).
- **Floating point:** IEEE 754. Tensor dtypes use safetensors names (`F32`, `BF16`, ...).
- **Integers in JSON:** a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1), so that every implementation reads it exactly. `rule:json.integer`
- **Canonical JSON:** where this appendix hashes JSON, it hashes the UTF-8 bytes of the value's canonical form, as RFC 8785 (the JSON Canonicalization Scheme) defines it: no whitespace; object members sorted by the UTF-16 code units of their names; strings and numbers written as ECMAScript writes them, so `-0` is written `0`, 10^−7 is written `1e-7`, and `é` is written as itself, not escaped. Hashed JSON has no duplicate member names, no unpaired surrogates, no number that rounds to an infinite f64, and no value nested more than 32 deep, counting the top-level value as depth 1. `rule:json.canonical`
- **f32 values in JSON:** a value stored as an f32 is written as the exact f64 value of that f32, so 0.1 stored as an f32 is written `0.10000000149011612`. `rule:json.f32-exact`
- **Hashed objects:** the `encoder` of a dictionary (§B.6.3) and a synthetic generator's `generator.json` (§B.12.4) have no default values: each holds every key this appendix defines for it, and no other. A reader rejects one that lacks a key, or in which a key's value has the wrong form, as malformed. Otherwise it rejects one that holds a key this appendix doesn't define for it as unsupported, where §B.1 has readers ignore unknown fields elsewhere. Adding a key to a hashed object changes the hash scheme (§B.2). `rule:json.hashed-object`
- **File-set hash:** SHA-256 over a list of files, each with a path: for each file, in order of the UTF-8 bytes of the paths, the path's byte length (u64 little-endian) and bytes, the file's byte length (u64 little-endian), and the SHA-256 of the file's bytes, as its 32 bytes. A path is used as its UTF-8 bytes, with no Unicode normalization. Each file is hashed on its own, so the files can be hashed in parallel. There is no hash when a file can't be read. `rule:hash.file-set`
- **Directories in operations** (§B.13): an operation's input gives a directory as an array of entries, each an object with exactly the keys `path`, `kind` and `link`, and `data` for a file. `path` is the entry's path relative to the directory: its names joined by `/`, each name non-empty and neither `.` nor `..`. `kind` is `file`, `directory`, `missing` (a symbolic link that resolves to nothing: its target doesn't exist or can't be reached, as in a loop of links) or `other` (anything else, such as a named pipe). `link` is true when the entry is a symbolic link, and its `kind` is then what the link resolves to. `data` is a file's bytes as lowercase hex, two digits for each byte. No two entries have the same path, a `missing` entry is a link, and the part of a path before its last `/`, when it has one, is the path of an entry of kind `directory` that isn't a link.
- **Operations on JSON** (§B.13). Each result is `{"outcome": "reject"}`, or an object whose `outcome` is `"accept"`:
  - `json.canonicalize`: the input is an object with exactly one key, `text`, a string holding JSON text (RFC 8259). The text is carried as a string so that the vector file's own parser can't change it first. Each number in it is rounded to the nearest f64, ties to even, so `9007199254740993` becomes `9007199254740992`. The text is rejected when it isn't JSON or breaks rule `json.canonical`; otherwise the result's `canonical` is its canonical form, as a string.
  - `json.format-number`: the input is an object with exactly one key, `bits`: 8 lowercase hex digits, the bits of an f32 with the most significant first, or 16 for an f64. NaN and the infinities are rejected; otherwise the result's `canonical` is the number as canonical JSON writes it.
  - `json.read-integer`: the input is an object with exactly one key, `text`, a string. It is accepted when the string is exactly an integer as rule `json.integer` defines one, and the result's `value` is that integer.
- **Missing values:** `null` in JSON and Parquet; `.` in tab-separated files.
- **Licenses:** SPDX identifiers where one exists; otherwise a short name plus a URL.

### B.4 Identifiers

- **Names:** a `model_short`, an alias, a case ID (§B.12.1) and a truth-set package name are each a name: lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`
- **Numbers** in identifiers (a layer, a seed, a hash scheme's version, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 − 1, as in §B.3). `rule:id.number`
- **Malformed or unsupported:** a reader rejects an identifier that breaks any rule of this section as malformed. It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported.

#### B.4.1 Model reference
`<model_short>@<rev7>`, where `rev7` is 7 lowercase hex characters. `rule:id.model-ref`
- **Hub models:** `model_short` defaults to the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none, with ASCII letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first (e.g. `google/gemma-2-2b` → `gemma-2-2b`, `HuggingFaceTB/SmolLM2-135M` → `smollm2-135m`). If the result isn't a name, `--model-name` is required. `rule:id.model-short-from-repo` A user-supplied alias (`--model-name`) MAY replace it and is recorded in the manifest; an alias is a name. `rev7` is the first 7 characters of the repository revision, which is the full git commit ID: 40 lowercase hex characters, or 64 in a repository that uses SHA-256 object IDs. It is not one of this appendix's SHA-256 hashes. `rule:id.rev7-from-revision` The comparability key records the full repository ID as `model_repo` and the full revision as `model_revision` (§B.9). `rule:id.hub-model`
- **Local models:** `--model-name` is required and becomes `model_short`. `rev7` is the first 7 hex characters of the model directory's **local weights hash**: the file-set hash (§B.3) of its identity files, each with its name as its path. The comparability key records `model_repo: "local:<model-name>"` and the full hash as `model_revision`. `rule:id.local-weights-hash`
- **Identity files:** `config.json`, `model.safetensors.index.json` if there is one, and each file whose name ends in `.safetensors` and doesn't start with `.`, all directly in the model directory. Nothing in a subdirectory, and no other file, is an identity file; weights in another format are converted to safetensors first (§5.4). The identity files are found by listing the directory, and names are compared as UTF-8 bytes, with no Unicode normalization and no case folding, even where the filesystem ignores case. A symbolic link counts as what it resolves to, as in a Hugging Face cache, where a snapshot's files are links to blobs. The hash is refused when there is no `config.json` or no identity file ending in `.safetensors`, when an entry with an identity file's name resolves to anything but a file, or when an identity file's name isn't UTF-8. `rule:id.local-files`
- **Synthetic models** (truth-set generators): `model_short` is the case ID, and `rev7` is the first 7 hex characters of the **generator hash**: the weights hash of §B.4.2 computed over the tensors of `embedding.safetensors`, with the canonical JSON of `generator.json` in place of the `encoder`'s. No other file in `generator/` is read, and neither the whitespace and member order of `generator.json` nor the layout of `embedding.safetensors`, such as the order of its tensors, changes it. `rule:id.generator-hash` Its `model_repo` is `bench:<package>@<version>/<case_id>`, where `<package>@<version>` is the package's reference (§B.4.5), and its `model_revision` is the full generator hash. `rule:id.synthetic-model`
- **Planted models** (the models of a planted-difference case, §10.3): a case has three, the local model directories `a`, `b` and `sham` in its `models/` (§B.12.1), which are §10.3's A, B and B′. A planted model's `model_revision` is its directory's local weights hash, whose first 7 hex characters are its `rev7`, so a package's models are identified by the weights it ships, whether or not training them again would give the same weights (§7.4). Its `model_short` is `<case_id>-<model>` and its `model_repo` is `bench:<package>@<version>/<case_id>/<model>`, where `<package>@<version>` is the package's reference (§B.4.5) and `<model>` is the name of the model's directory: `a`, `b` or `sham`. `rule:id.planted-case-models`
- **Operation `id.model-short`** (§B.13): the input is an object with exactly one key, `repo`, a string holding a repository ID. The result is `{"outcome": "accept", "model_short": …}` with the default `model_short`, or `{"outcome": "reject"}` when that isn't a name.
- **Operation `id.rev7`** (§B.13): the input is an object with exactly one key, `revision`, a string. The result is `{"outcome": "accept", "rev7": …}` when the string is a full git commit ID as rule `id.rev7-from-revision` describes, or `{"outcome": "reject"}`.
- **Operation `id.local-weights-hash`** (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "local_weights_hash": …, "rev7": …}`, the directory's local weights hash as 64 lowercase hex characters and its first 7, or `{"outcome": "reject"}` when rule `id.local-files` refuses the directory. A name that isn't UTF-8 can't be given in this input.
- **Operation `id.generator-hash`** (§B.13): the input is an object with exactly two keys: `text`, a string holding the text of `generator.json`; and `tensors`, as in operation `dict.weights-hash` (§B.4.2). The result is `{"outcome": "reject"}` when the text isn't JSON or breaks rule `json.canonical`, with numbers read as operation `json.canonicalize` reads them; otherwise `{"outcome": "accept", "generator_hash": …, "rev7": …}`, the generator hash as 64 lowercase hex characters and its first 7. The operation checks neither rule `synth.config` nor rule `synth.tensors`.
- **Operation `id.model-ref`** (§B.13): the input is an object with a key `kind`, one of `hub`, `local`, `planted` and `synthetic`, and exactly these other keys for it:
  - `hub`: `repo` and `revision`, strings, and `alias`, a string or null;
  - `local`: `name`, a string, and `local_weights_hash`;
  - `planted`: `package`, `case_id` and `model`, strings, and `local_weights_hash`;
  - `synthetic`: `package` and `case_id`, strings, and `generator_hash`.

  Each hash is 64 lowercase hex characters. The result is `{"outcome": "accept", "model_ref": …, "model_short": …, "rev7": …, "model_repo": …, "model_revision": …}` for the model this section describes, where a Hub model's `model_short` is `alias` when that isn't null. The result is `{"outcome": "reject"}` when this section refuses the model: when `alias`, `name` or `case_id` isn't a name, when `alias` is null and the default `model_short` isn't a name, when `revision` isn't a full git commit ID, when `package` isn't a package reference (§B.4.5), or when `model` isn't `a`, `b` or `sham`.

#### B.4.2 Dictionary ID
`<arch>-<width>-s<seed>-h<scheme>-<hash12>`: five parts joined by `-`, where `hash12` is 12 lowercase hex characters. `rule:id.dict-id-with-scheme`
- `arch`: how the encoder computes its activations: `relu`, `topk`, `batchtopk`, or `jumprelu`. Any other `arch` made of lowercase ASCII letters and digits, starting with a letter, is unsupported, not malformed. `rule:id.arch` Training choices that don't change what the encoder computes, such as an L1 penalty or Matryoshka training, aren't part of `arch`; Matryoshka's prefix sizes are recorded in the manifest (§B.6.3). What the dictionary was trained *for* (`objective`) and where it came from (`origin`) are recorded in its manifest too, not in the ID.
- `width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n × 1,024, if and only if it is an exact multiple of 1,024: 16,384 is written `16k`, never `16384`, and 16,000 is written `16000`. `rule:id.width`
- `seed`: training seed, or `0` for imported dictionaries without one.
- `scheme`: the version of the hash scheme (§B.2) its hashes were computed with. It covers `hash12`, and the `rev7` of each local, planted or synthetic model in a feature ID or dictionary reference that holds the dictionary ID; a Hub model's `rev7` isn't one of this appendix's hashes. A writer writes the scheme it computed them with. A model reference on its own carries no scheme: the manifest of the file that holds it records `hash_scheme` (§B.2). `rule:id.scheme-mark`
- `hash12`: the first 12 hex characters (48 bits) of the **weights hash**. The full hash is in the dictionary manifest. `rule:id.hash12`
- **Collisions:** two dictionaries collide when their dictionary IDs are the same and their weights hashes differ. A program that has read the weights hashes of two dictionaries that collide, among the inputs of one command or in one file or directory, stops with an error, and changes neither ID. `rule:id.collision`

**Weights hash:** SHA-256 over the dictionary's tensors and its `encoder` in a canonical form, so re-saving the same dictionary in the same dtype doesn't change it, and dictionaries that compute different things get different hashes. A dictionary re-saved in another dtype gets a different hash. Sort tensor names by their UTF-8 bytes. For each tensor, append, in order: the name's byte length (u64 little-endian) and bytes; the dtype name's byte length (u64 little-endian) and bytes; the rank (u64 little-endian); each dimension (u64 little-endian); the data's byte length (u64 little-endian) and its raw little-endian bytes, with the elements in row-major order (the last index varies fastest). Then append the byte length (u64 little-endian) and bytes of the canonical JSON (§B.3) of the manifest's `encoder` object (§B.6.3), since it changes what the dictionary computes. Nothing else is hashed. `rule:dict.weights-hash`
- **Operation `dict.weights-hash`** (§B.13): the input is an object with exactly two keys: `encoder`, an object; and `tensors`, an array of objects, each with exactly the keys `name`, a string; `dtype`, `F32` or `BF16`; `shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits holding the tensor's raw little-endian bytes in row-major order, two digits for each byte, as many bytes as the shape and dtype require. No two tensors have the same name. The result is `{"outcome": "accept", "weights_hash": …, "hash12": …}`: the weights hash of those tensors and that `encoder`, as 64 lowercase hex characters, and its first 12. The operation checks neither the tensors (rule `dict.tensors`) nor the `encoder` (rule `dict.encoder`).
- **Operation `id.dict-id`** (§B.13): the input is an object with exactly four keys: `arch`, one of the four `arch` values; `width`, an integer from 1 to 2^53 − 1; `seed`, an integer from 0 to 2^53 − 1; and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "accept", "dict_id": …}`: the dictionary ID of a dictionary with that `arch`, width, seed and weights hash, whose hashes were computed with this appendix's hash scheme (§B.2).
- **Operation `id.check-collisions`** (§B.13): the input is an object with exactly one key, `dictionaries`, an array of objects, each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "reject"}` when two of them collide (rule `id.collision`), with the dictionary IDs compared as strings, and `{"outcome": "accept"}` otherwise. The operation doesn't check the dictionary IDs against this section's rules.

#### B.4.3 Feature ID
- **Single-model dictionaries:** `<model_ref>/<site>/<dict_id>:<index>`, e.g. `gemma-2-2b@a1b2c3d/12.resid_post/topk-16k-s42-h5-b3ac235eb1e0:4821`.
- **Two-model dictionaries** (diff-SAEs, crosscoders): `<model_ref_A>~<model_ref_B>/<site>/<dict_id>:<index>`, e.g. `smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s42-h5-956d8a7ef168:17`. A feature ID holds one model reference or two. `rule:id.feature`
- **Site** `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`. The digits are the zero-based layer index, a number; the rest is the hook, one of the names §B.4.4 defines, and `synthetic` only with layer `0`. A hook of this form that §B.4.4 doesn't define is unsupported, not malformed. `rule:id.site`
- **Reserved sites:** a non-empty site of any other form, made only of `[a-z0-9._-]`, is reserved for dictionaries that read one site and write another, such as transcoders (Phase 5). It is unsupported, not malformed. `rule:id.site-reserved`
- `index`: the zero-based feature index, a number less than the dictionary's width. `rule:id.index`
- **Dictionary reference:** a feature ID without `:<index>` identifies a whole dictionary; FVF headers use it (§B.11.1). An FVF header, and a map manifest's `fq_replicate` (§B.6.1), name a dictionary another file holds by its dictionary reference, not by its dictionary ID alone, which doesn't say which models and site the dictionary reads. `rule:id.dict-ref-across-files`
- **Short form:** `:<index>`, where `index` is a number, stands for the feature ID `<reference>:<index>`, where `<reference>` is the dictionary reference that the file's format binds to the field holding the short form. A format binds at most one dictionary reference to a field, from the file's header or manifest, and allows short forms only in fields it binds one to. A short form is malformed in a field with no binding, and when its index isn't less than the bound dictionary's width. `rule:id.short-form`
- **Operation `id.parse-feature`** (§B.13): the input is an object with exactly one key, `text`, a string. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't a feature ID or a dictionary reference as §B.4 defines them; otherwise `{"outcome": "reject", "reason": "unsupported"}` when its `arch`, hook or site is one this appendix doesn't define; otherwise `{"outcome": "accept"}` with the parts: `models`, an array holding `{"model_short": …, "rev7": …}` for each model reference; `layer`, `hook`, `arch`, `width`, `seed`, `hash_scheme` and `hash12`; and `index`, which is null for a dictionary reference. Numbers are integers, and `width` is the number of features.
- **Operation `id.format-feature`** (§B.13): the input is an object with exactly the keys of operation `id.parse-feature`'s accepted result other than `outcome`: `models`, an array of objects, each with exactly the keys `model_short` and `rev7`, strings; `hook`, `arch` and `hash12`, strings; `layer`, `width`, `seed` and `hash_scheme`, integers from 0 to 2^53 − 1; and `index`, null or an integer from 0 to 2^53 − 1. The text they give is each model's `<model_short>@<rev7>`, joined by `~`; then `/`, the layer, `.`, the hook and `/`; then `<arch>-<width>-s<seed>-h<hash_scheme>-<hash12>`; then `:` and the index, unless `index` is null. Each integer is written in decimal, and the width as rule `id.width` says. The result is `{"outcome": "accept", "text": …}` when operation `id.parse-feature` accepts that text and gives back these parts; the result that operation gives when it rejects the text; and `{"outcome": "reject", "reason": "malformed"}` otherwise.
- **Operation `id.resolve-short`** (§B.13): the input is an object with exactly two keys: `binding`, null or a dictionary reference that operation `id.parse-feature` accepts; and `text`, a string. The result is `{"outcome": "accept", "feature": …}`, the feature ID that the short form `text` stands for in a field bound to `binding`, or `{"outcome": "reject"}` when `binding` is null, when `text` isn't a short form, or when its index isn't less than the width of `binding`'s dictionary.

#### B.4.4 Hooks
A hook names a tensor of `d_model` values per token position, at one layer `n` of a transformer whose layers each apply attention and then an MLP, or a mixture-of-experts block in the MLP's place (below), each adding a tensor to the residual stream. A model whose layers are built otherwise isn't supported until its hooks are defined here.

| Hook | Tensor at layer `n` |
|---|---|
| `resid_pre` | The residual stream entering the layer. `rule:hook.resid-pre` |
| `attn_out` | The tensor the attention sublayer adds to the residual stream. `rule:hook.attn-out` |
| `mlp_in` | What the MLP's first linear layer receives: the residual stream after the attention addition, after the norm the layer applies before the MLP. `rule:hook.mlp-in` |
| `mlp_out` | The tensor the MLP sublayer adds to the residual stream. `rule:hook.mlp-out` |
| `resid_post` | The residual stream leaving the layer, after both additions. `rule:hook.resid-post` |
| `synthetic` | Not a model tensor: the activations a synthetic generator produces (§B.12.4), always at layer `0`. Only stores of synthetic activations, and the dictionaries and maps built from them, use it. `rule:hook.synthetic` |

**Mixture-of-experts layers:** in a layer with a mixture-of-experts block in the MLP's place, `mlp_in` is the tensor the block's router and its experts receive, and `mlp_out` is the tensor the block adds to the residual stream, after its experts' outputs are combined, including any shared expert's. One expert's output and the router's choices have no hooks. A block whose router and experts receive different tensors isn't supported until its hooks are defined here. `rule:hook.moe-block`

#### B.4.5 Truth-set package reference
`<package>@<version>`: the package's name, which is a name (§B.4), and its version in §B.2's `MAJOR.MINOR` syntax, e.g. `planted-v1@1.0`. The string holds exactly one `@`. `rule:id.package-ref`
- **Operation `id.parse-package-ref`** (§B.13): the input is an object with exactly one key, `text`, a string. The result is `{"outcome": "accept", "package": …, "version": …}`, both strings, or `{"outcome": "reject"}`.

### B.5 Common manifest

Every directory format (§B.6) and every standalone output has a manifest with at least the fields below. An `integer` is written as §B.3 defines integers in JSON.

| Field | Type | Meaning |
|---|---|---|
| `format` | string | Format name: `bfmap`, `bfdict`, `activation-store`, `fvf`, `knockout-log`, `screen`, `pan-graph`, `invariance-report`, `bench-package`, or `bench-results` |
| `format_version` | string | `MAJOR.MINOR` (§B.2) |
| `hash_scheme` | integer | Version of the hash scheme its hashes and IDs were computed with (§B.2) |
| `kind` | string | Specific output type within the format, if any |
| `created` | timestamp | When the output was written |
| `provenance` | object | §B.7 |
| `comparability` | object | §B.9. Outputs that involve two models (difference stores, two-model dictionaries, FVF files) carry `comparability_a` and `comparability_b` instead. |
| `licensing` | object | §B.8 |
| `content_hash` | string | Directory formats only: the content hash (below), as 64 lowercase hex characters |

Directory formats store it as `manifest.json`. Single-file outputs store it in a sidecar file named `<file>.json` (e.g. `inst.fvf.json`). Formats add their own fields alongside these.

**Content hash:** the file-set hash (§B.3) of a directory's content files: each file under it, at any depth, with its path relative to the directory, its names joined by `/`. Left out, with everything under them, are the entry `manifest.json` directly in the directory and every entry, at any depth, whose name starts with `.`. A symbolic link counts as the file it resolves to. The hash is refused when an entry that isn't left out is a link to a directory, resolves to nothing, is neither a file nor a directory, or has a name that isn't UTF-8. There is no hash when a directory under it that isn't left out can't be listed. A writer computes it after writing every other file of the output, and a reader can recompute it. `rule:output.content-hash`
- **Operation `output.content-hash`** (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "content_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when rule `output.content-hash` refuses the directory.

### B.6 Output formats

#### B.6.1 Feature map (`.bfmap`)
```
my_map.bfmap/
├── manifest.json        # common manifest + map-level stats and evidence status
├── dictionary.bfdict/   # the dictionary (§B.6.3), embedded
├── features.parquet     # one row per feature
├── examples.parquet     # activating contexts per feature
├── annotations.parquet  # labels and annotation scores
└── overrides.parquet    # human labels (optional)
```

**Manifest additions:** `dict_id`; map-level stats (reconstruction MSE, fraction of variance explained, loss recovered, mean L0, dead and dense fractions, residual magnitude by token type); `evidence_evaluated` (the flags from §B.10.1 that have been evaluated for this map, so an absent flag is never confused with an untested one); `evidence_thresholds`; `fq_model` (version and coefficients of the FQ model, §B.10.2, or null); and `fq_replicate` (the dictionary reference of the seed replicate FQ's match score used, or null).

**`features.parquet`** (columns are required; values MAY be null where the producing step hasn't run):

| Column | Type | Meaning |
|---|---|---|
| `index` | u32 | Feature index |
| `coverage` | f64 | Fraction of tokens where the feature is active |
| `mean_act` | f64 | Mean activation when active |
| `max_act` | f64 | Maximum observed activation |
| `fq` | f64, nullable | Feature quality (§B.10.2) |
| `fq_calibration` | string, nullable | Truth-set package the FQ model was fit on, as `<package>@<version>` (§B.4.5) |
| `evidence_flags` | string | Flags present, a subset of `APKRC` (§B.10.1); empty if none |
| `tier` | string | `E0`–`E3`, derived from `evidence_flags` (§B.10.1) |
| `quality_flags` | list<string> | e.g. `dead`, `dense`, `positional`, `unigram`, `surface_form` |
| `invariance` | f64, nullable | Invariance score (§B.10.3) |

**`examples.parquet`:** `index`, `quantile_bin`, `doc_id`, `token_pos`, `activation`, `context_tokens` (list of token IDs), `context_text`.

**`annotations.parquet`:** `index`, `label`, `description`, `source` (`llm`, `template`, `enrichment`), `explainer_model`, `scorer_model`, `prompt_version`, `detection_bacc`, `detection_precision`, `detection_recall`, `fuzzing_bacc`, `intervention_score`, and for enrichment rows: `gene_set_id`, `gene_set_source`, `overlap`, `pvalue`, `qvalue`.

**`overrides.parquet`:** `index`, `label`, `author`, `created`, `note`. Overrides are never rewritten by tools.

#### B.6.2 Activation store (`.reads`, `.diffreads`)
```
my_store.reads/
├── manifest.json
├── index.parquet        # doc_id, token_pos, token_id, shard, row
└── shards/
    ├── 000000.safetensors
    └── ...
```
- Each shard holds one tensor per `(layer, hook)`, named `L<layer>.<hook>` (e.g. `L6.resid_post`), each of shape `[rows, d_model]`. A store of synthetic activations holds one, `L0.synthetic` (§B.4.4). Row `r` of every tensor in a shard is the same indexed position.
- **Positions:** in a store of a model's activations, `token_pos` is a token's zero-based position in the sequence of token IDs the model received for its document, counting every token it received, so a BOS, when there is one, is at position 0. A store that leaves positions out, as a sampled one does, keeps the others' numbers. `rule:store.token-pos`
- **Manifest additions:** `dtype` (storage: `BF16` or `F32`); `capture_dtype` (the precision the model ran in); `d_model`; `layers` and `hooks` (lists); `sampling` (`none`, or the sampling rules and seed); `shuffled` (bool, with the seed if true); `synthetic` (bool).
- **Evaluation stores** have `sampling: none` and `shuffled: false`, so every position of every document is present in order.
- **Difference stores** (`.diffreads`) hold `h_B − h_A`. They MUST have `dtype: F32` and `capture_dtype: F32` for both models, unless the manifest records a passed bf16 check (`bf16_check: {documents, median_relative_error}`). They carry `comparability_a` and `comparability_b`.

#### B.6.3 Dictionary (`.bfdict`)
```
my_dict.bfdict/
├── manifest.json
└── weights.safetensors
```
- **Tensors:** `weights.safetensors` holds exactly the tensors below, all of one dtype, `F32` or `BF16`, and no others. `rule:dict.tensors`
  - For `objective` `reconstruct`, `diff` or `transcode`: `W_enc` `[d_in, width]`, `b_enc` `[width]`, `W_dec` `[width, d_out]`, and `b_dec` `[d_out]`.
  - For `crosscode`, which reads the concatenation `[h_A; h_B]`: `W_enc` `[2·d_in, width]` and `b_enc` `[width]`, and a decoder for each model, `W_dec.A` and `W_dec.B` `[width, d_out]` and `b_dec.A` and `b_dec.B` `[d_out]`.
  - And `threshold`: `[width]` for `jumprelu`, `[1]` for `batchtopk`, and none for `relu` and `topk`.

  The weights hash (§B.4.2) covers these tensors and the `encoder`. The safetensors header's `__metadata__` isn't hashed, and readers take no behaviour from it. `rule:dict.metadata-ignored`
- **Operation `dict.check-tensors`** (§B.13): the input is an object with exactly six keys: `arch`, one of the four `arch` values (§B.4.2); `objective`, one of the four `objective` values below; `width`, `d_in` and `d_out`, integers from 1 to 2^53 − 1; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1. The result is `{"outcome": "accept"}` when the tensors are as rule `dict.tensors` requires, and `{"outcome": "reject"}` otherwise.
- **No input normalization:** a dictionary's tensors act on the model's activations as they are. A trainer that multiplies its inputs or its targets by constants folds them in when it writes the tensors: it multiplies each row of `W_enc` by the constant its input was multiplied by, and divides each `W_dec` and `b_dec` by the constant its target was multiplied by. The folded tensors give the same feature activations on the model's own activations, up to rounding. It records the constants with its training statistics. A dictionary can't be written this way, and is unsupported, when its inputs are normalized token by token, or when `subtract_b_dec` is true and a `b_dec` was divided by a constant other than the one the inputs it is subtracted from were multiplied by. `rule:dict.no-input-normalization`
- **Encoder:** the manifest's `encoder`, a hashed object (§B.3, rule `json.hashed-object`) with exactly these keys: `arch`, one of the four `arch` values (§B.4.2); `subtract_b_dec`, a boolean, whether `b_dec` is subtracted from the input before encoding; and, for `topk` only, `k`, an integer from 1 to `width`. The manifest has no top-level `arch` key. `rule:dict.encoder`
- **What the encoder computes**, for an input `x` of `d_in` values (`2·d_in` for a crosscoder): the pre-activations are `z = (x − b_dec)·W_enc + b_enc` when `subtract_b_dec` is true, and `z = x·W_enc + b_enc` when it is false. A crosscoder subtracts the concatenation `[b_dec.A; b_dec.B]`. `rule:dict.pre-activation` `subtract_b_dec` is true only when `d_out` equals `d_in`, and a manifest that breaks this is malformed. `rule:dict.subtract-b-dec-dims` Then, for each feature `j`:
  - `relu`: `a_j = max(z_j, 0)`. `rule:dict.encode-relu`
  - `topk`: the `k` features with the largest `z_j` are kept, and of two features with equal `z_j` the one with the lower index ranks higher. A kept feature has `a_j = max(z_j, 0)`, and every other feature has `a_j = 0`. `rule:dict.encode-topk`
  - `jumprelu`: `a_j = z_j` when `z_j > threshold[j]`, and `a_j = 0` otherwise. `rule:dict.encode-jumprelu`
  - `batchtopk`: `a_j = z_j` when `z_j > threshold[0]`, and `a_j = 0` otherwise. Training keeps the top `k` pre-activations across a batch; the single threshold replaces that at inference, and the training `k` is recorded with the training statistics, not in `encoder`. `rule:dict.encode-batchtopk`

  These rules define the values exactly; an implementation that computes in floating point rounds them.
- **Operation `dict.check-encoder`** (§B.13): the input is an object with exactly two keys: `text`, a string holding the `encoder`'s JSON text; and `width`, an integer from 1 to 2^53 − 1. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON or breaks rule `json.canonical`; when the value isn't an object; when it lacks `arch` or `subtract_b_dec`, or lacks `k` while `arch` is `topk`; or when `arch` isn't a string of lowercase ASCII letters and digits starting with a letter (rule `id.arch`), `subtract_b_dec` isn't a boolean, or `k`, where present, isn't an integer (rule `json.integer`) from 1 to `width`. Otherwise it is `{"outcome": "reject", "reason": "unsupported"}` when `arch` isn't one of the four `arch` values, or the object holds a key that rule `dict.encoder` doesn't define for its `arch`; and otherwise `{"outcome": "accept", "canonical": …}`, with the object's canonical JSON as a string.
- **Operation `dict.encode`** (§B.13): the input is an object with `encoder`, an object that `dict.check-encoder` accepts for the width below; `W_enc`, an array of `d_in` arrays of `width` integers each; `b_enc`, an array of `width` integers; `b_dec`, an array of `d_in` integers; `threshold`, an array of `width` integers for `jumprelu` or of one integer for `batchtopk`, and absent otherwise; `x`, an array of `d_in` integers; and no other key. `d_in` and `width` are from 1 to 16, and every integer is from −64 to 64, so that computing in f32 gives the exact values. The result is `{"outcome": "accept", "activations": …}`, an array of the `width` values `a_j`, as integers.
- **Manifest additions:**
  - `dict_id`, `weights_hash` (full), `width`, `d_in`, `d_out`;
  - `objective`: `reconstruct`, `diff`, `crosscode`, or `transcode`;
  - `origin`: `trained` or `imported` (with the source and its license);
  - `encoder`, above;
  - `decoder_unit_norm`: bool;
  - training stats (loss recovered, fraction of variance explained, mean L0, dead fraction), the training store's comparability key, the constants folded in, if any, BatchTopK's training `k` and how its `threshold` was estimated, and, for Matryoshka training, its prefix sizes.

#### B.6.4 Knockout log (`.knockouts.parquet`, with sidecar manifest)
One row per intervention × prompt: `feature_id`, `mode` (`zero`, `clamp`, `mean`), `clamp_value`, `positions` (rule or list), `prompt_id`, `delta_loss`, `kl`, `top_token_before`, `top_token_after`, `control` (null, `random_feature`, or `random_direction`).

#### B.6.5 Screen matrix (`.screen.parquet`, with sidecar manifest)
One row per feature × prompt: `feature_id`, `prompt_id`, `atp_estimate`, `verified` (bool), `kl`, `delta_loss`. The manifest records the prompt panel and version, the verification count, the random-sample size, and the estimated false-negative rate.

#### B.6.6 Pan-dictionary graph (`.pan` directory)
`manifest.json` (member dictionary IDs and the match threshold), `nodes.parquet` (`node_id`, `dict_id`, `index`, `class`: `core`, `shell`, or `cloud`), and `edges.parquet` (`from`, `to`, `kind`: `seed_match` or `width_split`, `score`).

#### B.6.7 Invariance report (`.invariance.parquet`, with sidecar manifest)
One row per feature: `index`, `icc`, `within_set_p`, `sets_active`, `surface_form` (bool), `pooling`. The manifest records the equivalence-set file, its version, and the thresholds used.

### B.7 Provenance

Every manifest's `provenance` object records:
- `tool`, `tool_version`, `tool_git_hash`;
- `command`: the command line with secrets removed;
- `config_hash`: SHA-256 of the canonical JSON (§B.3) of the run's settings, an object. Which settings each command records is defined with the command. `rule:provenance.config-hash`
- `seeds`;
- `hardware` and `backend`;
- `inputs`: each input, by its own identifier where it has one: a Hub model by its repository ID and revision, a local or planted model by its local weights hash and a synthetic one by its generator hash (§B.4.1), a dictionary by its `dict_id` and weights hash, and a truth-set package by its reference (§B.4.5); any other directory by its content hash (§B.5), and a single file by the SHA-256 of its bytes. `rule:provenance.input-hash`
- for annotation: explainer and scorer model IDs and prompt template versions;
- for script-produced files: script name and version.

**Provenance MUST NOT contain secrets.** Where an environment variable was used, record its name, never its value.

- **Operation `provenance.config-hash`** (§B.13): the input is an object with exactly one key, `text`, a string holding the settings as JSON text. The result is `{"outcome": "accept", "config_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when the text isn't JSON, breaks rule `json.canonical`, or isn't an object.

### B.8 Licensing and redistribution

Every manifest's `licensing` object records:

| Field | Meaning |
|---|---|
| `source_licenses` | List of `{input, license, url}` for every input: model weights, imported dictionaries, corpus, truth-set models |
| `redistributable` | `yes`, `no`, or `unknown`, from the most restrictive input; `unknown` until every input license is recorded |
| `output_license` | License chosen for this output, if shared; otherwise null |

Tools MUST refuse to publish or export outputs marked `no`, and SHOULD warn on `unknown`.

### B.9 Comparability key

Every manifest's `comparability` object (or `comparability_a` and `comparability_b` for two-model outputs) records:

| Field | Meaning |
|---|---|
| `model_repo`, `model_revision` | Full repository ID and revision (§B.4.1 for local, synthetic and planted models) |
| `layers`, `hooks` | Where activations were read (lists; single-layer outputs have one entry each) |
| `capture_dtype` | Precision the model ran in during capture |
| `quantization` | `none` or the method used |
| `tokenizer_hash` | SHA-256 of the canonical JSON (§B.3) of an object holding the tokenizer's `model` (vocabulary and merges), `normalizer`, `pre_tokenizer`, `added_tokens` and `post_processor` sections from `tokenizer.json`. `rule:comparability.tokenizer-sections` The object has exactly those five keys, each holding the member of that name of the top-level object of `tokenizer.json`, or null when it has none. The hash is refused when the text of `tokenizer.json` (§B.3) isn't JSON, breaks rule `json.canonical`, or isn't an object. `rule:comparability.tokenizer-hash` The `decoder`, `truncation` and `padding` of `tokenizer.json`, chat templates and other configuration are excluded: decoding doesn't change the token IDs a model receives, and truncation and padding are off (below). Null for synthetic models. |
| `corpus` | `{id, hash, sampling}`, where `hash` is the corpus's content hash (§B.5) when it is a directory, or the SHA-256 of its bytes when it is one file. `rule:comparability.corpus-hash` Null for synthetic models. |
| `synthetic` | Whether activations came from a truth-set generator rather than a language model |

- **Operation `comparability.tokenizer-hash`** (§B.13): the input is an object with exactly one key, `text`, a string holding the text of `tokenizer.json`. The result is `{"outcome": "accept", "tokenizer_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when rule `comparability.tokenizer-hash` refuses it.

**Tokenization:** a tool tokenizes with the tokenizer's truncation and padding off, and refuses a language model that has no `tokenizer.json`. `rule:comparability.tokenizer-settings`

Rules for tools that compare or combine outputs:
- **Refuse** when `model_revision` differs, unless the operation is defined across models (diffing; comparing model families).
- **Refuse** when the operation needs a `(layer, hook)` that isn't present in every input.
- **Refuse** when `tokenizer_hash` differs, unless the operation is a cross-family comparison (§10.6) or a cross-model diff where, for each diffed document, the sequences of token IDs both models receive are identical, special tokens included. `rule:comparability.token-gate` That per-document check is the real gate for lineage diffs (§6.5.1): models that differ only by added special tokens or extended vocabularies pass it on documents that don't use the added tokens.
- **Warn and record** when `capture_dtype`, `quantization`, or `corpus` differ.
- Outputs with different `quantization` values MUST NOT be merged into one aggregate without being marked. Synthetic outputs are only compared with outputs from the same truth-set case.

### B.10 Quality and evidence fields

This section defines the fields. Methods for computing them are described in §6.5.3, §9, and §10 of the main spec.

#### B.10.1 Evidence flags and tiers
Flags (any combination):
- `A`: annotation holds up (held-out detection score ≥ threshold).
- `P`: independently labeled data agrees (concept-label AUROC ≥ threshold, or significant enrichment for a curated reference set).
- `K`: causal effect confirmed by exact ablation, beyond negative controls.
- `R`: recurs across dictionaries (pan-dictionary core).
- `C`: conserved across model families.

Tiers, derived from the flags present; every combination maps to exactly one tier:
- `E0`: none of `A`, `P`, `K`.
- `E1`: `A` or `P`, without `K`.
- `E2`: `K`, without `R` or `C`.
- `E3`: `K` plus `R` or `C`.

The thresholds used are recorded in the manifest (`evidence_thresholds`), along with which flags were evaluated (`evidence_evaluated`).

#### B.10.2 Quality scores
- **QUAL** (per variant): `−10·log10(p)`, where `p` is the p-value of the test named in the FVF header (`##test=`). Empirical p-values are `(r + 1)/(N + 1)` (§6.5.3), so QUAL is capped at `−10·log10(1/(N+1))`; the bootstrap z-test is capped at 50. The cap is recorded in the header. Untested rows have `QUAL=.`.
- **QVAL** (per variant): Benjamini–Hochberg q-value (or the method named in `##fdr=`) over the **family of all tested rows in the file**. Untested rows (`MATCH`, `low_count`, `not_tested`, and rows from tests of type `none`) are excluded from the family and have `QVAL=.`. The family size is in `##tests=`.
- **FILTER** (per variant): `PASS` only if `QVAL ≤ α` and the mode's effect floor is met (both in the header), except for rows whose test is `none` (crosscoder, §6.5.3), which pass on the stability criteria recorded in the header and are never counted in FDR or calibration; otherwise a semicolon-separated list of reasons from: `q>α` (written with the value, e.g. `q>0.05`), `below_effect_floor`, `low_count`, `low_validity`, `unstable`, `not_tested`. `MATCH` rows have `FILTER=.`.
- **FQ** (per feature): `−10·log10(1 − P(real))`, capped at 40, where `P(real)` comes from the FQ model named in the map manifest (`fq_model`, with version and coefficients). `fq_calibration` names the truth-set package the model was fit on.
- QUAL is **not an error probability**, and FQ's `P(real)` is a probability only on the truth-set distribution it was fit on. An estimated error rate may be reported only alongside the truth-set package and version it was calibrated on.

#### B.10.3 Invariance score
For each feature, activations are pooled over each input's span (`mean` by default, or `max`), and grouped by equivalence set. The score is the one-way ANOVA intraclass correlation ICC(1) = `(MSB − MSW) / (MSB + (k₀ − 1)·MSW)`, where `MSB` and `MSW` are the between-set and within-set mean squares, and `k₀ = (N − Σ nᵢ² / N) / (g − 1)` for `g` sets of sizes `nᵢ` totaling `N`. Sets where the feature is inactive on every member are excluded. Values near 1 mean the feature responds to which set an input belongs to; values near or below 0 mean within-set variation dominates. The score is null if the feature doesn't meet the minimum activity rule recorded in the report. The pooling method, thresholds, and `within_set_p` are recorded (§B.6.7).

### B.11 Feature Variant Format (FVF)

Tab-separated text with a `##` header block, modeled on VCF, plus a sidecar manifest `<file>.fvf.json` (§B.5) carrying provenance, licensing, and `comparability_a` and `comparability_b`.

#### B.11.1 Header
Lines starting with `##` are `key=value` metadata. Required keys:
- `fvf_version`
- `diff_mode`: `same-dict`, `match`, `diff-sae`, or `crosscoder`
- what was compared, by mode: `same-dict`: `map_a` and `model_b`; `match`: `map_a`, `map_b`, and `replicates` (comma-separated dictionary references, §B.4.3); `diff-sae`: `diff_dicts` (comma-separated, two or more seeds), `model_a`, and `model_b`; `crosscoder`: `diff_dicts`, `model_a`, and `model_b`
- `test`: the test used (`doc_bootstrap_z`, `empirical_replicate_z`, `empirical_latent_z`, `empirical_own_replicate`, `empirical_own_replicate_r2`, or `none`)
- `null`: the null used and its size (e.g. `bootstrap:2000` for `same-dict`, `latent_standardized_difference_directions:12800` for `diff-sae`)
- `qual_cap`, `fdr`, `alpha`, `effect_floor`, `min_count`, `tests` (FDR family size)
- `match_threshold` (`match` mode)
- **Per-type values:** when one file mixes tests (e.g. a Phase 4 `match` file with `SHIFT`, `INS`, and `SPLIT` rows), `test`, `null`, `qual_cap`, and `effect_floor` are given per variant type as `##test.SHIFT=…`, `##test.INS=…`, and so on. An unsuffixed key applies to every type without its own.

Optional keys: `background_correction`, `validity` (A's dictionary loss recovered on A and on B), and tool-specific keys prefixed `x-`.

The single line starting with `#` names the columns.

#### B.11.2 Columns
| Column | Meaning |
|---|---|
| `TYPE` | `MATCH`, `INS`, `DEL`, `SHIFT`, `SPLIT`, `MERGE`, or `DIFF` |
| `FEATURE_A`, `FEATURE_B` | Feature IDs; `.` if absent; comma-separated for the multi-feature side of `SPLIT` / `MERGE`. In `same-dict` files both columns hold the same A-dictionary feature. In `DIFF` rows, `FEATURE_A` is `.` and `FEATURE_B` is the diff latent's ID (§B.4.3). |
| `SCORE` | Match score (§6.5.2), if applicable; `.` otherwise |
| `QUAL`, `QVAL`, `FILTER` | §B.10.2 |
| `COV_A`, `COV_B` | Coverage on the paired statistics stores, the stores the coverage tests use (§6.5.3); comma-separated in the same order as the feature lists. In `DIFF` rows, `COV_A` is `.` and `COV_B` is the latent's firing rate on the evaluation store. |
| `LABEL` | Best available label, or `.` |
| `INFO` | Semicolon-separated `KEY=value` pairs (e.g. `LOG2R`, `LOG2R_ADJ`, `KL_CONTRIB`, `SEED_MATCH`, `NEAREST_A`); `.` if empty |

Columns are separated by **single tab characters**.

**Short forms:** this version of FVF binds no dictionary to a column or an `INFO` key, so it allows no short form (rule `id.short-form`). `rule:id.fvf-short-forms` The short forms in §B.11.3's examples need bindings it doesn't define yet.

#### B.11.3 Examples
Space-aligned here for readability; real files use tabs. Rows are excerpts, so the q-values come from the full family named in `##tests=`.

A `same-dict` file (Phase 2a):
```
##fvf_version=0.11
##diff_mode=same-dict
##map_a=smollm2-135m@12ab34c/6.resid_post/topk-16k-s42-h5-1456ffdb3b60
##model_b=smollm2-135m-instruct@56de78f
##test=doc_bootstrap_z
##null=bootstrap:2000
##qual_cap=50
##fdr=benjamini_hochberg
##alpha=0.05
##effect_floor=abs_log2_ratio>=0.5
##min_count=20_firings,10_documents
##tests=4812
##background_correction=median_log_ratio:0.42
#TYPE  FEATURE_A  FEATURE_B  SCORE  QUAL  QVAL    FILTER                 COV_A      COV_B    LABEL              INFO
SHIFT  :4821      :4821      .      50    0.0006  PASS                   0.002      0.019    refusal phrasing   LOG2R=3.25;LOG2R_ADJ=2.83
SHIFT  :120       :120       .      47    0.001   below_effect_floor     0.012      0.019    python error msgs  LOG2R=0.66;LOG2R_ADJ=0.24
DEL    :911       :911       .      43    0.003   PASS                   0.006      0        roman numerals     LOG2R=-14.87;LOG2R_ADJ=-15.29;PSEUDOCOUNT=2e-7
SHIFT  :55        :55        .      25    0.09    q>0.05;below_effect_floor  0.030  0.042    dates              LOG2R=0.49;LOG2R_ADJ=0.07
SHIFT  :640       :640       .      .     .       low_count              0.0000005  0.000002 currency symbols   .
```

A `diff-sae` file (Phase 2b):
```
##fvf_version=0.11
##diff_mode=diff-sae
##diff_dicts=smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s42-h5-956d8a7ef168,smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s43-h5-ff6cd8cc5a26
##model_a=smollm2-135m@12ab34c
##model_b=smollm2-135m-instruct@56de78f
##test=empirical_latent_z
##null=latent_standardized_difference_directions:12800
##qual_cap=41
##fdr=benjamini_hochberg
##alpha=0.05
##effect_floor=kl_contrib_lower95>=0.01;seed_match>=0.7
##min_count=20_firings,10_documents
##tests=256
#TYPE  FEATURE_A  FEATURE_B  SCORE  QUAL  QVAL   FILTER    COV_A  COV_B  LABEL                      INFO
DIFF   .          :17        .      41    0.02   PASS      .      0.031  assistant-turn formatting  KL_CONTRIB=0.084;KL_CONTRIB_LOWER95=0.061;SEED_MATCH=0.91;NEAREST_A=:2210,0.62
DIFF   .          :203       .      31    0.04   unstable  .      0.004  .                          KL_CONTRIB=0.012;KL_CONTRIB_LOWER95=0.004;SEED_MATCH=0.41
```

### B.12 Truth-set packages and scoring protocol

Truth sets are released as standalone, versioned packages, so any tool can be scored against them.

#### B.12.1 Package layout
```
planted-v1.bench/
├── manifest.json        # common manifest + package name and version (§B.4.5), case list, licenses
├── README.md            # what each case tests, and how it was built
└── cases/
    └── <case_id>/
        ├── case.json            # case type, models, layer/hook, task description
        ├── models/              # one local model directory (§B.4.1) per model; a planted-diff case's are a, b and sham (§10.3's A, B and B′)
        ├── generator/           # synthetic cases only: the activation generator (weights + config)
        ├── truth/
        │   ├── features.parquet   # feature-recovery cases: index, direction (list<f32>), label
        │   ├── variants.parquet   # planted-diff cases (schema below)
        │   ├── circuit.json       # circuit cases: nodes, their high-level variables, and edges
        │   ├── labels.parquet     # optional: ground-truth labels, for scoring annotation
        │   └── effects.parquet    # optional: ground-truth causal effects, for scoring knockouts
        └── inputs/              # evaluation inputs (prompts, corpus) for the case
```
Case types: `feature-recovery`, `planted-diff`, and `circuit`. A case ID is a name (§B.4). Each model in a case's `models/` is a local model directory (§B.4.1); this version has no model given by reference. `rule:id.case-models-local`

**`truth/variants.parquet`** (truth files are not FVF, which describes calls, not answers): `variant_id`, `type` (`SHIFT`, `DEL`, or `INS`), `status` (`expected` or `dont_care`), `direction` (list<f32>: the changed direction in activation space at the case's layer and hook; its sign is not meaningful), `effect` (expected log2 coverage ratio for `SHIFT`, or null), `mechanism` (the planted mechanism's name), and `note`. `dont_care` rows come from the sham control (§10.3).

#### B.12.2 Scoring protocol
- **Feature recovery:** a predicted feature matches a true feature when the cosine similarity of their directions is at least the case's threshold (default 0.9), using one-to-one matching. Report precision, recall, and F1.
- **Planted diffs:** each call has a direction: the decoder vector of its feature or latent (for `SHIFT`, `DEL`, `INS`, and `DIFF`), or the B-minus-A decoder difference for crosscoder latents. A call matches a truth row when the **absolute** cosine of their directions is ≥ 0.8 (or the case's threshold; signs differ between modes, e.g. a diff latent for a deletion points the opposite way to the deleted feature) and the types are compatible (`DIFF` matches any type; others must agree). Calls that match a `dont_care` row are excluded from scoring. Only `FILTER=PASS` rows count as calls. Precision and recall are reported per mode and per type, and **recall is computed only over the types a mode can call** (`same-dict`: `SHIFT`, `DEL`; `diff-sae`: all; Phase 2b `match`: `SHIFT`; crosscoder and Phase 4 `match`: all).
- **Calibration**, per mode: every **tested** row (not just `PASS` rows) is labeled correct if it matches an `expected` truth row and incorrect otherwise, excluding rows matching `dont_care`. Rows are binned by QUAL; report the error rate per bin, and the **observed false discovery rate among `PASS` rows**, with confidence intervals from a hierarchical bootstrap (resample cases, then rows within cases). Results are conditional on the package and are labeled with its name and version.
- **Circuit cases:** a feature with flag `K` maps to a circuit node when its activation correlates with that node's high-level variable at ≥ 0.8 (Pearson) on the case's inputs. Precision is the fraction of `K` features that map to some node; recall is the fraction of nodes with at least one mapped feature.
- **Annotation and knockouts** are scored only on cases that include `labels.parquet` or `effects.parquet`.
- **Baselines:** every result is reported alongside the baselines named in the case (e.g. random dictionary, PCA directions, random feature sets for KL recovery).

#### B.12.3 Results file
A `bench-results` output (manifest §B.5) containing the package name and version, tool name and version, per-case metrics, aggregate metrics, baseline metrics, and the scorer version.

#### B.12.4 Synthetic generators (`toy-v0`)
A `generator/` directory holds `generator.json` and `embedding.safetensors`, and fully determines the activations, so any tool can reproduce them:
- `generator.json`, a hashed object (§B.3, rule `json.hashed-object`) with exactly these keys: `n_features`, `d` (the activation dimension), `n_samples`, and `samples_per_document` (consecutive samples grouped into a pseudo-document, so document-level rules apply), each an integer of at least 1; `seed`, an integer of at least 0; `noise_std`, the standard deviation of the Gaussian noise added to each activation value, a number of at least 0; and `magnitude`, the distribution of active values, an object that is either `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`. Integers are written as rule `json.integer` says; other numbers are any JSON number, read as the nearest f64. A `kind` other than these two is unsupported. `rule:synth.config`
- `embedding.safetensors`: exactly two tensors, both `F32`: `E` `[n_features, d]`, the ground-truth feature directions (also written to `truth/features.parquet`); and `sparsity` `[n_features]`, each feature's probability of being active in a sample. `rule:synth.tensors` Each row of `E` has unit norm, and each value in `sparsity` is from 0 to 1. `rule:synth.values`
- **Operation `synth.check`** (§B.13): the input is an object with exactly two keys: `text`, a string holding `generator.json`'s text; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON, breaks rule `json.canonical`, or breaks rule `synth.config` other than by an unsupported key or `kind`; otherwise `{"outcome": "reject", "reason": "unsupported"}` when it holds a key or a `kind` this appendix doesn't define (rule `json.hashed-object`); otherwise `{"outcome": "reject", "reason": "malformed"}` when the tensors break rule `synth.tensors`; otherwise `{"outcome": "accept"}`.
- **Sampling:** the random number generator is ChaCha8 (as in the `rand_chacha` crate) seeded from `seed`. For each sample, in order: for each feature `i` in index order, draw a uniform number to decide whether it's active, with probability `sparsity[i]`, then, if active, draw its magnitude; then draw `d` Gaussian noise values. The activation is `x = Σ mᵢ·E[i] + noise`. Token IDs are null, and positions are zero-based sample indices within the pseudo-document. The activations are stored at layer 0, hook `synthetic` (§B.4.4).

### B.13 Conformance

- **Rules:** a requirement that has an ID ends with it in a code span, after the prefix `rule:`. IDs are added section by section; `cargo xtask trace` lists the sections that have them. An ID is two or more segments joined by `.`; each segment is lowercase ASCII letters and digits, with single hyphens between words, as in `version.syntax`. IDs are names, not section numbers, so renumbering doesn't change them; a rule whose requirement changes gets a new ID. Statements about how this appendix itself changes carry no ID.
- **Test vectors:** `formats/testdata/` holds vector files. A vector file is UTF-8 JSON, without a byte-order mark, with no duplicate keys, no unpaired surrogates in strings, no number other than an integer (§B.3, rule `json.integer`), and no value nested more than 32 deep, counting the top-level object as depth 1. It is an object with exactly two keys: `op`, the operation its vectors exercise, and `vectors`, a non-empty array. Each vector is an object with `id`, a string unique in its file; `rules`, a non-empty array of the IDs it tests; `input`, valid input for the operation; `expected`; optionally `note`, a string; and no other keys. Both implementations reject a file that breaks any of this. `formats/invalid-vectors/` holds examples, each with one defect, named `<reason>--<name>.json`. The reasons are `json` (not UTF-8 JSON as above: a byte-order mark, an unpaired surrogate, or text that isn't JSON), `duplicate-key`, `number`, `depth`, `shape` (keys or value types that break the rules above, including a rule ID's form), `duplicate-id`, `op` (an operation this appendix doesn't define) and `input` (an `input` that isn't valid input for the operation). Each operation is defined next to the rules it tests, as `version.check` is in §B.2. Validating a file is an operation too: each format's validation vectors give an input and the expected outcome.
- **Every rule has a vector**, except the rules listed in `formats/pending.json`, each with the reason it has none yet.
- **Two implementations:** a vector belongs to the conformance suite only when two independent implementations, written in different languages, compute its `expected` value: `brightfield-formats` and a reference implementation.
- **Matching:** a result matches `expected` when the two are the same JSON value. Vectors check what an operation returns; the wording of error messages is tested by `brightfield-formats`' own tests.
- **Vectors win:** when this text and a vector in the suite disagree, the vector is authoritative, and the next version of this appendix corrects the text.
- **Schemas:** `formats/schemas/` holds a JSON Schema for each hashed object (§B.3). A schema checks an object's structure, but not every rule: JSON Schema's `integer` accepts `1.0`, which rule `json.integer` rejects. So the validator decides, and every object a schema rejects, the validator rejects too.
- **Validator:** the `brightfield-formats` crate provides readers, writers, and validators with no dependency on models or GPUs.
- **Examples:** the model references, dictionary IDs and dictionary references this spec gives as examples are computed from the fixtures in `formats/spec-examples.json`, whose Hub revisions are made up.
- **Conformant implementation:** one whose result matches `expected` for every vector in the suite, and whose outputs pass the validator.

### B.14 Changelog

**0.8** — Composed identifiers and references, with operations that test them (§B.13).
- §B.4: a hash scheme's version, in an identifier, is a number. A planted model's directory is no longer among the names, since its name is fixed (§B.4.1).
- §B.4.1: a planted-difference case has three models, the local model directories `a`, `b` and `sham`, and the rule no longer says where their training is recorded. Since that changes what the rule requires, its ID changes too: `id.planted-case-models` replaces `id.planted-model`. A synthetic model's `model_repo` names its package and case, and its `model_revision` is its generator hash. A Hub model's `model_repo` and `model_revision` have a rule ID, `id.hub-model`. Operation `id.model-ref` gives a model's reference, `model_repo` and `model_revision`.
- §B.4.2: a dictionary ID has a fifth part, `h<scheme>`, the hash scheme its hashes were computed with, which also covers the `rev7` of each local, planted or synthetic model in the same feature ID. Rule `id.dict-id-with-scheme` replaces rule `id.dict-id`, whose name is now an operation's. Two dictionaries collide when their IDs are the same and their weights hashes differ, and a program that has read both hashes stops with an error. Operations `id.dict-id` and `id.check-collisions`.
- §B.4.3: an FVF header and a map's `fq_replicate` name a dictionary another file holds by its dictionary reference. A short form stands for a feature of the dictionary the format binds to its field, and is malformed in a field with none; it no longer refers to the first dictionary a header lists. Operation `id.parse-feature` gives the hash scheme. Operations `id.format-feature` and `id.resolve-short`.
- §B.11: `replicates` holds dictionary references. FVF binds no dictionary to a column or `INFO` key yet, so it allows no short form (rule `id.fvf-short-forms`).
- §B.12.1: a case's `models/` holds local model directories, and no references (rule `id.case-models-local`).
- §B.13: the examples' model references, dictionary IDs and dictionary references are computed from fixtures.
- The hash scheme goes to `5` (§B.2), since dictionary and feature IDs change. Every format's version goes up: FVF to 0.11 and the others to 0.8.

**0.7** — The hash rules, with operations that test them (§B.13).
- §B.3: the file-set hash covers each file's path, as its UTF-8 bytes, byte length and SHA-256, so files can be hashed in parallel, and there is none when a file can't be read. Nothing is removed from a file read as text, not even a byte-order mark. An operation's input can give a directory.
- §B.4.1: a local model's identity files are `config.json`, `model.safetensors.index.json` and the `.safetensors` files directly in its directory whose names don't start with `.`, and its weights hash is their file-set hash; other files and subdirectories are left out, and a symbolic link counts as what it resolves to. A synthetic model's `rev7` comes from its generator hash, over `generator.json`'s canonical JSON and its tensors, so other files and formatting don't change it. A planted model is identified by the weights its package ships, its `model_repo` names the package, case and model, and its directory's name is a name (rule `id.name`).
- §B.4.2: tensor elements are hashed in row-major order.
- §B.5: a directory format's manifest records `content_hash`, the file-set hash of its files, leaving out the top-level `manifest.json` and entries whose names start with `.`; there is none when a directory under it that isn't left out can't be listed.
- §B.7: `config_hash` is the SHA-256 of the canonical JSON of the run's settings, and each input is recorded by its own identifier or hash.
- §B.9: the tokenizer hash covers one object holding the five sections, null for one `tokenizer.json` lacks, and is refused when the whole file breaks rule `json.canonical` or isn't an object. A corpus's `hash` is its content hash, or its file's SHA-256.
- §B.12.1: a case's `models/` holds one local model directory per model, or a reference.
- The hash scheme goes to `4` (§B.2), and covers the file-set, content and settings hashes. Every format's version goes up: FVF to 0.10 and the others to 0.7.

**0.6** — The schemas of the content that gets hashed, with operations that test them (§B.13).
- §B.3: a hashed object has no default values. It holds every key defined for it and no other: a reader rejects one that lacks a key, or holds a value of the wrong form, as malformed, and otherwise one with an unknown key as unsupported. Adding a key to one changes the hash scheme.
- §B.4.2: the weights hash covers the tensors and the `encoder` only; nothing else is hashed. A dictionary re-saved in another dtype gets a different hash.
- §B.4.4: in a layer with a mixture-of-experts block, `mlp_in` is what its router and experts receive, and `mlp_out` is what it adds to the residual stream. One expert's output and the router's choices have no hooks. A block whose router and experts receive different tensors isn't supported. This changes L2's hook text.
- §B.6.2: `token_pos` counts every token the model received, so a BOS is at position 0. A store that leaves positions out, as a sampled one does, keeps the others' numbers.
- §B.6.3: a dictionary holds exactly the tensors its `arch` and `objective` require, all `F32` or all `BF16`. BatchTopK's threshold is one tensor of shape `[1]`. `encoder` has the keys `arch`, `subtract_b_dec` and, for `topk`, `k`, and the manifest has no top-level `arch` key. What each `arch` computes is defined, including how TopK breaks ties; `subtract_b_dec` is true only when `d_out` equals `d_in`. There is no `input_normalization`: a scale is folded into the tensors. A dictionary is unsupported when its inputs are normalized token by token, or when `subtract_b_dec` is true and a `b_dec` was divided by a constant other than the one the inputs it is subtracted from were multiplied by. The constants folded in, BatchTopK's training `k` and how its threshold was estimated are recorded beside the training stats. Readers take no behaviour from the safetensors `__metadata__`.
- §B.9: the tokenizer hash also covers `post_processor`. Tokenization runs with truncation and padding off, and a language model without a `tokenizer.json` is refused. The per-document gate compares the token IDs the models receive, special tokens included.
- §B.12.4: each feature has its own probability of being active, in a tensor `sparsity`, and `generator.json`'s keys and values are defined. `embedding.safetensors` holds exactly two tensors, both `F32`. Sample positions are zero-based.
- §B.13: a schema doesn't decide where the validator does, and `formats/schemas/` holds one for each hashed object. The reasons an invalid vector file is rejected are listed, and each example has one defect.
- The hash scheme goes to `3` (§B.2), and covers rule `json.hashed-object`. Every format's version goes up: FVF to 0.9 and the others to 0.6.

**0.5** — JSON atoms and identifier grammars, with operations that test them (§B.13).
- §B.3: integers in JSON are limited to ±(2^53 − 1); hashed JSON is canonical as RFC 8785 defines it, and nested at most 32 deep; a value stored as an f32 is written as its exact f64 value. Vector files may hold integers (§B.13).
- §B.4: grammars for names, numbers, model references, dictionary IDs, sites, feature IDs and package references, and when a reader rejects an identifier as malformed or as unsupported. Some identifiers 0.4 allowed are malformed now, `matryoshka` is no longer an `arch`, and a default `model_short` can differ from 0.4's. A repository revision is a full git commit ID, of 40 or 64 lowercase hex characters.
- §B.4.4: hooks are defined, including `synthetic` at layer 0.
- §B.6.3: Matryoshka prefix sizes leave the hashed `encoder`.
- The hash scheme goes to `2` (§B.2), and covers §B.3's rules for hashed JSON. Every format's version goes up: FVF to 0.8 and the others to 0.5.

**0.4** — Versioning and conformance. Version strings have a syntax. Before 1.0 a reader accepts only the exact `0.x` versions it implements; from 1.0, any MINOR of a MAJOR it implements. Per-format versions are listed (§B.2) for the first time: every format is at 0.4 except FVF, which keeps its own numbering and goes to 0.7: one bump for formats 0.3's change to FVF, which didn't bump it, and for this version's. Every manifest records a hash-scheme version, `hash_scheme`, now `1`. §B.13 defines rule IDs, computed-value test vectors in a strict file format, two independent implementations, and vectors as authoritative when they disagree with the text. FVF: `COV_A` and `COV_B` come from the statistics stores, except in `DIFF` rows, and the `null` examples match §6.5.3.

**0.3** — Second review fixes: 12-character dictionary hash that also covers encoder and normalization settings, with no length fallback; alias character rule; precise local-weights hash and synthetic `rev7`; dictionary references and short forms with several dictionaries; crosscoder encoder tensors; canonical tokenizer hash plus a per-document token-ID gate; empirical p-value formula, z-test cap of 50, and the `none` test exception; ICC `k₀` formula; per-type FVF header values and new test names; FVF examples updated; planted cases include a sham model; sign-free direction matching and per-mode recall over callable types; per-mode calibration with hierarchical bootstrap and observed FDR; normative `toy-v0` generator specification (§B.12.4). Formats first exercised in Phase 4 remain provisional.

**0.2** — Review fixes: canonical weights hash with explicit length prefixes; width naming rule; `arch` split from `objective` and `origin`; model references for local and synthetic models; two-model feature IDs; sidecar manifests for single-file outputs; dictionary format (`.bfdict`) with normative tensor names and encoder settings; shard layout, capture dtype, sampling, and bf16 check for stores; knockout log, screen matrix, pan graph, and invariance report formats; nullable evidence and FQ columns with `evidence_evaluated`; total tier rule; comparability key with layer and hook lists, synthetic models, and a tokenizer rule; QUAL test types, FDR family, effect floors, and FILTER reasons; FQ defined; ICC(1) invariance; FVF 0.6 with `DIFF` rows, mode-specific headers, and new examples; truth-variant schema with don't-care rows; scoring for calibration over all tested rows and for circuit cases.

**0.1** — Initial draft (as a separate file in spec v0.10, merged into this appendix in v0.11): identifiers, common manifest, `.bfmap`, activation stores, provenance, licensing, comparability key, quality and evidence fields, FVF 0.5, truth-set packages and scoring protocol, conformance.

## Appendix C. Default values

Default values and fixed parameters that this spec states in more than one place. Each row is the reference value. `cargo xtask lint-claims` checks the mentions that the patterns in `xtask/src/claims.rs` find; it doesn't check a mention they miss, or a value derived from a default (such as `##qual_cap=41` or "seeds 43–47"). To change a value, change its row and every mention in the same commit. Values still stated inconsistently join the table in the layer of `docs/plan-spec-fixes.md` that settles them.

<!-- defaults-table -->
| Name | Value | Meaning | Defined in |
|---|---|---|---|
| `alpha` | `0.05` | FDR level for Benjamini–Hochberg | §6.5.3 |
| `min_count_firings` | `20` | Minimum firings, in at least one model, for a feature to be tested | §6.5.3 |
| `min_count_documents` | `10` | Minimum number of documents those firings come from | §6.5.3 |
| `effect_floor_log2_ratio` | `0.5` | Effect floor on the coverage log2 ratio (`same-dict`, `match`) | §6.5.3 |
| `diffsae_kl_contribution_floor` | `0.01` | Effect floor on the lower 95% bound of a `diff-sae` latent's KL contribution | §6.5.3 |
| `diffsae_seed_match_cosine` | `0.7` | Cosine a `diff-sae` latent needs with a latent of the second seed | §6.5.3 |
| `diffsae_tested_latents` | `256` | `diff-sae` latents tested (top `N`) | §6.5.3 |
| `diffsae_null_size` | `12800` | Pooled `diff-sae` null values (256 latents × 50 patches) | §6.5.3 |
| `samedict_bootstrap_replicates` | `2000` | Paired document bootstrap replicates for `same-dict` | §6.5.3 |
| `samedict_qual_cap` | `50` | QUAL cap for the bootstrap z-test | §6.5.3 |
| `match_null_replicates` | `5` | Minimum seed replicates of A for the `match` null | §6.5.3 |
| `basic_match_cosine` | `0.7` | Decoder-cosine threshold of Phase 1's basic matching | §6.2 |
| `split_merge_r2` | `0.8` | `R²` a many-to-one decoder fit needs for `SPLIT`/`MERGE` | §6.5.2 |
| `kl_random_sets` | `100` | Random feature sets in the KL-recovery baseline | §6.5.4 |
| `fq_cap` | `40` | Cap on FQ | §10.2 |
| `stats_store_documents` | `20000` | Documents in a statistics store | §6.1 |
| `eval_store_documents` | `500` | Documents in an evaluation store | §6.1 |
| `planted_pairs` | `30` | Minimum model pairs in `planted-v1` | §10.3 |
| `planted_variants` | `200` | Minimum planted variants in `planted-v1` | §10.3 |
| `flag_a_comparison` | `≥` | How flag `A`'s detection score is compared with its threshold | §10.1 |
| `flag_p_comparison` | `≥` | How flag `P`'s AUROC is compared with its threshold | §10.1 |
| `gemma2_2b_training_tokens` | `50–100M` | Minimum tokens for training a dictionary on Gemma-2-2B | §13 |
