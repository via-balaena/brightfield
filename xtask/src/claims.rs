//! `cargo xtask lint-claims`: the mentions of each default that its patterns find state the
//! value SPEC.md's defaults table gives, and no retired sentence's old wording reappears.
//! Changelogs are skipped: they record old values on purpose. A mention no pattern finds, a
//! value derived from a default, and a retired claim in new words all pass unchecked.

use std::collections::BTreeMap;

use regex::Regex;

use crate::spec::Spec;

/// A default from the table in SPEC.md, and the patterns that find its other mentions.
/// Each pattern captures the stated value in group 1.
pub struct Default {
    pub name: &'static str,
    pub patterns: &'static [&'static str],
}

/// A sentence that a review finding or an owner decision removed. The pattern finds its old
/// wording if that comes back; it doesn't find the same claim reworded.
pub struct Retired {
    /// The review finding, or the owner decision with its date, that removed the sentence;
    /// otherwise the reason, with the PR and date.
    pub finding: &'static str,
    pub pattern: &'static str,
    /// The last spec version whose text contains `was`. Nothing checks this value.
    pub version: &'static str,
    /// The text the pattern was written from. A test checks that the pattern matches it.
    pub was: &'static str,
}

pub const DEFAULTS: &[Default] = &[
    Default {
        name: "alpha",
        patterns: &[r#"(?:α` \(default |at α = |##alpha=|q>)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "min_count_firings",
        patterns: &[r#"(?:fires at least |min_count=)(\d+)(?: times|_firings)"#],
    },
    Default {
        name: "min_count_documents",
        patterns: &[r#"(?:in at least |_firings,)(\d+)(?: different documents|_documents)"#],
    },
    Default {
        name: "effect_floor_log2_ratio",
        patterns: &[r#"(?:\|log2 ratio\| ≥ |abs_log2_ratio>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_kl_contribution_floor",
        patterns: &[r#"(?:bound on `c_j` is ≥ |kl_contrib_lower95>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_seed_match_cosine",
        patterns: &[r#"(?:match with cosine ≥ |seed_match>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_tested_latents",
        patterns: &[r#"(?:top `N` \(default |pooled across tested latents \()(\d+)"#],
    },
    Default {
        name: "diffsae_null_size",
        patterns: &[
            r#"pooled across tested latents \(\d+ × \d+ = (\d[\d,]*)\)"#,
            r#"directions:(\d[\d,]*)"#,
        ],
    },
    Default {
        name: "samedict_bootstrap_replicates",
        patterns: &[
            r#"statistics store \((\d[\d,]*) replicates"#,
            r#"bootstrap:(\d[\d,]*)"#,
        ],
    },
    Default {
        name: "samedict_qual_cap",
        patterns: &[
            r#"and at \*\*(\d+)\*\* for the bootstrap z-test"#,
            r#"z-test is capped at (\d+)"#,
        ],
    },
    Default {
        name: "match_null_replicates",
        patterns: &[
            r#"(?i)at least (\d+) seed replicates of A"#,
            r#"\(A and (\d+) replicates\)"#,
        ],
    },
    Default {
        name: "basic_match_cosine",
        patterns: &[r#"one-to-one \(Hungarian or greedy\), fixed threshold (\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "split_merge_r2",
        patterns: &[r#"R² ≥ (\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "kl_random_sets",
        patterns: &[r#"(?:those |: )(\d+) (?:random )?(?:feature )?sets"#],
    },
    Default {
        name: "fq_cap",
        patterns: &[r#"P\(real\)\)`, capped at (\d+)"#],
    },
    Default {
        name: "stats_store_documents",
        patterns: &[
            r#"(?:statistics stores\*\* \([^)]*default |--documents )(\d[\d,]*)"#,
            r#"default: (\d[\d,]*) documents"#,
        ],
    },
    Default {
        name: "eval_store_documents",
        patterns: &[
            r#"evaluation corpus \(default (\d[\d,]*) documents"#,
            r#"At (\d[\d,]*) documents this is cheap"#,
        ],
    },
    Default {
        name: "planted_pairs",
        patterns: &[r#"at least \**(\d+)(?: model)? pairs"#],
    },
    Default {
        name: "planted_variants",
        patterns: &[r#"(\d+) planted variants"#],
    },
    Default {
        name: "flag_a_comparison",
        patterns: &[r#"detection score (?:on held-out data )?(≥|above) threshold"#],
    },
    Default {
        name: "flag_p_comparison",
        patterns: &[r#"AUROC (≥|above) threshold"#],
    },
    Default {
        name: "gemma2_2b_training_tokens",
        patterns: &[r#"Gemma-2-2B[^.]*? at least (\d+–\d+M) tokens"#],
    },
];

pub const RETIRED: &[Retired] = &[
    Retired {
        finding: "P0-16",
        pattern: r#"\*\*Hashes:\*\* SHA-256"#,
        version: "v0.16",
        was: r#"- **Hashes:** SHA-256, written as lowercase hex. Short forms use a prefix of the full hash"#,
    },
    Retired {
        finding: "P0-14",
        pattern: r#"any `?0\.x`? change may be breaking"#,
        version: "v0.15",
        was: r#"all formats are `0.x`, and any `0.x` change may be breaking."#,
    },
    Retired {
        finding: "P0-14",
        pattern: r#"MUST accept any MINOR version of a MAJOR they support"#,
        version: "v0.15",
        was: r#"treat as unknown). Readers MUST accept any MINOR version of a MAJOR they support."#,
    },
    Retired {
        finding: "P0-14",
        pattern: r#"fvf_version=0\.6\b"#,
        version: "v0.15",
        was: r#"##fvf_version=0.6"#,
    },
    Retired {
        finding: "P0-20",
        pattern: r#"different weights always get different IDs"#,
        version: "v0.15",
        was: r#"the dictionary weights, so different weights always get different IDs (§B.4). Local models without"#,
    },
    Retired {
        finding: "P0-20",
        pattern: r#"canonical hash of the dictionary weights, so"#,
        version: "v0.15",
        was: r#"and `hash12` comes from a canonical hash of the dictionary weights, so different weights always"#,
    },
    Retired {
        finding: "P2a-1",
        pattern: r#"0–2a don't depend on the variant statistics"#,
        version: "v0.15",
        was: r#"before Phase 2b.** Phases 0–2a don't depend on the variant statistics, but Phase 2b and Phase 3"#,
    },
    Retired {
        finding: "P2a-1",
        pattern: r#"Stop after Phase 2a"#,
        version: "v0.15",
        was: r#"- **Stop after Phase 2a.** Don't start Phase 2b until"#,
    },
    Retired {
        finding: "P2a-5",
        pattern: r#"(?i)coverage on the evaluation corpus"#,
        version: "v0.15",
        was: r#"| `COV_A`, `COV_B` | Coverage on the evaluation corpus; comma-separated in the same"#,
    },
    Retired {
        finding: "P2a-5",
        pattern: r#"evaluation stores\*\* \(§6\.1\) for statistics and KL recovery"#,
        version: "v0.15",
        was: r#"dictionaries, and paired **evaluation stores** (§6.1) for statistics and KL recovery."#,
    },
    Retired {
        finding: "P2a-18",
        pattern: r#"(detection score|AUROC) above threshold"#,
        version: "v0.15",
        was: r#"annotation holds up (held-out detection score above threshold)."#,
    },
    Retired {
        finding: "P2b-11",
        pattern: r#"at least (3|three) (seed )?replicates"#,
        version: "v0.15",
        was: r#"to it. `match` mode needs at least 3 replicates for its null (§6.5.3), and"#,
    },
    Retired {
        finding: "P2b-11",
        pattern: r#"3–5×"#,
        version: "v0.15",
        was: r#"model and layer by roughly 3–5×. Budget for it, and reuse"#,
    },
    Retired {
        finding: "P2b-12",
        pattern: r#"random directions for `diff-sae`"#,
        version: "v0.15",
        was: r#"dictionary seeds for `match`, random directions for `diff-sae`."#,
    },
    Retired {
        finding: "P2b-12",
        pattern: r#"bootstrap:1000|matched_random_directions"#,
        version: "v0.15",
        was: r#"used and its size (e.g. `bootstrap:1000`, `matched_random_directions:5120`)"#,
    },
    Retired {
        finding: "P3-13",
        pattern: r#"training, matching, diffing, or scoring must be re-run"#,
        version: "v0.15",
        was: r#"any change to dictionary training, matching, diffing, or scoring must be re-run against `brightfield bench`,"#,
    },
    Retired {
        finding: "A-1",
        pattern: r#"the pretrained model the CellGemma model card names"#,
        version: "v0.15",
        was: r#"`google/gemma-4-E4B` (A), the pretrained model the CellGemma model card names. Don't use the instruction-tuned"#,
    },
    Retired {
        finding: "A-1",
        pattern: r#"Don't use the instruction-tuned"#,
        version: "v0.15",
        was: r#"CellGemma model card names. Don't use the instruction-tuned `google/gemma-4-E4B-it`:"#,
    },
    Retired {
        finding: "A-2",
        pattern: r#"about 1,000 gene tokens the base model"#,
        version: "v0.15",
        was: r#"genes?** Every prompt contains about 1,000 gene tokens the base model never learned, and in a causal"#,
    },
    Retired {
        finding: "A-2",
        pattern: r#"\*\*before the first (gene|added) token\*\*"#,
        version: "v0.15",
        was: r#"`--shared-prefix`, only the positions **before the first added token** in each document, reporting"#,
    },
    Retired {
        finding: "A-3",
        pattern: r#"(?i)use unified keys and values"#,
        version: "v0.15",
        was: r#"its global attention layers use unified keys and values. Confirm where residual-stream"#,
    },
    Retired {
        finding: "A-14",
        pattern: r#"crosscoder null is deliberately left open"#,
        version: "v0.15",
        was: r#"may change as a result. The crosscoder null is deliberately left open until then."#,
    },
    Retired {
        finding: "A-15",
        pattern: r#"larger than ~1B"#,
        version: "v0.15",
        was: r#"diffs:** diff-SAEs on models larger than ~1B need fp32 captures that don't"#,
    },
    Retired {
        finding: "E-1",
        pattern: r#"safety-research/circuit-tracer"#,
        version: "v0.15",
        was: r#"tracing (Anthropic; github.com/safety-research/circuit-tracer) | Attribution graphs on"#,
    },
    Retired {
        finding: "E-2",
        pattern: r#"model \"diff\" tool"#,
        version: "v0.15",
        was: r#"| Anthropic model "diff" tool / dedicated feature crosscoders"#,
    },
    Retired {
        finding: "E-3",
        pattern: r#"and follow-up diff-SAE results"#,
        version: "v0.15",
        was: r#"artifacts (arXiv 2504.02922) and follow-up diff-SAE results | BatchTopK crosscoders;"#,
    },
    Retired {
        finding: "E-4",
        pattern: r#"about 3 significant digits"#,
        version: "v0.15",
        was: r#"size, and bf16 keeps only about 3 significant digits. Storing in fp32 isn't enough"#,
    },
    Retired {
        finding: "E-6",
        pattern: r#"with a full example\)"#,
        version: "v0.15",
        was: r#"comparability keys (§B.11, with a full example)."#,
    },
    Retired {
        finding: "owner, 2026-12-10",
        pattern: r#"Cloud GPUs for occasional large jobs"#,
        version: "v0.17",
        was: r#"**Target hardware:** NVIDIA RTX 4070 Ti (12 GB VRAM; the Ti Super has 16 GB) via CUDA, with CPU fallback. Cloud GPUs for occasional large jobs; ROCm and other backends optional later (§5.2)."#,
    },
    Retired {
        finding: "owner, 2026-12-10",
        pattern: r#"design targets a single consumer GPU"#,
        version: "v0.17",
        was: r#"The design targets a single consumer GPU, so the full core pipeline runs on a desktop."#,
    },
    Retired {
        finding: "owner, 2026-12-10",
        pattern: r#"Runs on a single 12 GB consumer GPU for models up to"#,
        version: "v0.17",
        was: r#"- Runs on a single 12 GB consumer GPU for models up to ~2–3B parameters at bf16 (MVP: SmolLM2-135M and truth-set models). Larger models (e.g. 8B) run on rented cloud GPUs with the same code."#,
    },
    Retired {
        finding: "owner, 2026-12-10",
        pattern: r#"\*\*Target hardware:\*\*"#,
        version: "v0.17",
        was: r#"**Target hardware:** NVIDIA RTX 4070 Ti (12 GB VRAM; the Ti Super has 16 GB) via CUDA, with CPU fallback. Cloud GPUs for occasional large jobs; ROCm and other backends optional later (§5.2)."#,
    },
    Retired {
        finding: "owner, 2026-12-10",
        pattern: r#"A 16 GB card or larger hardware later removes most of this"#,
        version: "v0.17",
        was: r#"- **VRAM ceiling:** 12 GB limits local work to ~2–3B models and makes screens tight. Mitigations: bf16, paired stores, small batches, and cloud GPUs for the rest. A 16 GB card or larger hardware later removes most of this."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"\*\*Primary: CUDA\*\*"#,
        version: "v0.19",
        was: r#"- **Primary: CUDA** through candle-mi, on an RTX 4070 Ti (Ada architecture, supports bf16). No custom GPU code is needed for the core product."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"\*\*Development hardware:\*\* NVIDIA RTX 4070 Ti"#,
        version: "v0.19",
        was: r#"**Development hardware:** NVIDIA RTX 4070 Ti (12 GB VRAM; the Ti Super has 16 GB) via CUDA, with CPU fallback. Cloud GPUs for the target models and for jobs that don't fit; ROCm and other backends optional later (§5.2)."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"run on one 12 GB consumer GPU or on CPU"#,
        version: "v0.19",
        was: r#"- Developed on small models: development, tests and CI run on one 12 GB consumer GPU or on CPU, with models up to ~2–3B parameters at bf16 (MVP: SmolLM2-135M) and the tiny models Brightfield trains for its truth sets (§10.3). The target models are meant to run on rented cloud GPUs with the same code (§5.2)."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"Brightfield exposes its own `cuda` feature that turns on"#,
        version: "v0.19",
        was: r#"- **Build flags:** candle-mi enables `cuda` by default, which breaks builds on machines without CUDA (CPU-only CI, contributors without NVIDIA GPUs). Depend on it with `default-features = false` and list features explicitly, e.g. `["transformer", "sae", "mmap"]`, plus `clt`/`training` when needed. Brightfield exposes its own `cuda` feature that turns on candle-mi's `cuda`; enable it on the dev machine (e.g. a cargo alias or `.cargo/config.toml`), and leave it off in CI."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"or Apple Metal\. candle-mi has Metal support but no ROCm path"#,
        version: "v0.19",
        was: r#"- **Later, optional:** ROCm (e.g. an AMD Ryzen AI Halo box) or Apple Metal. candle-mi has Metal support but no ROCm path, so ROCm would mean contributing upstream. Not part of Phases 0–3."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"gated behind the `cuda` feature and skipped in CI"#,
        version: "v0.19",
        was: r#"- GPU-dependent tests are gated behind the `cuda` feature and skipped in CI. Load models in bf16 on GPU by default; use fp32 where a test needs it and for difference-store captures (§6.1)."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"Hardware budget \(RTX 4070 Ti"#,
        version: "v0.19",
        was: r#"## 13. Hardware budget (RTX 4070 Ti, 12 GB VRAM)"#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"\*\*VRAM ceiling:\*\*"#,
        version: "v0.19",
        was: r#"- **VRAM ceiling:** 12 GB limits development to ~2–3B models and makes screens tight. Mitigations: bf16, paired stores, small batches, and cloud GPUs for the rest."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"\*\*Single backend:\*\*"#,
        version: "v0.19",
        was: r#"- **Single backend:** relying on CUDA via candle-mi keeps Phase 0–3 simple, but ROCm support would require upstream work if AMD hardware is adopted later."#,
    },
    Retired {
        finding: "no measurement behind it (PR #9, 2026-12-11)",
        pattern: r#"not bit-for-bit deterministic"#,
        version: "v0.19",
        was: r#"- **Reproducibility:** GPU kernels are not bit-for-bit deterministic, so reruns are expected to match within documented numerical tolerances, not exactly. CPU runs with fixed seeds should be deterministic, in which case an identical retrain produces identical weights and therefore the same dictionary ID, which is correct."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"No custom GPU code is needed for the core product"#,
        version: "v0.19",
        was: r#"- **Primary: CUDA** through candle-mi, on an RTX 4070 Ti (Ada architecture, supports bf16). No custom GPU code is needed for the core product."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"Development runs on a single consumer GPU"#,
        version: "v0.19",
        was: r#"Rust is chosen for fast, memory-safe processing of very large activation datasets and single-binary distribution. Development runs on a single consumer GPU, where the full core pipeline runs on small models; the same code is meant to run the target models of §3 on rented GPUs."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"contributors without NVIDIA GPUs can run tests"#,
        version: "v0.19",
        was: r#"- **Fallback: CPU.** Always works, so CI and contributors without NVIDIA GPUs can run tests. Fine for truth-set models and small fixtures; too slow for real capture on 2B models."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"jobs that exceed 12 GB VRAM"#,
        version: "v0.19",
        was: r#"- **Cloud NVIDIA GPUs** for the target models (§3) and for jobs that exceed 12 GB VRAM or take too long locally (8B models, full screens, large replicate sets). Same binary and configs. Running a model whose weights, at the dtype a job needs, don't fit on one GPU isn't specified yet."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"on both CUDA and CPU"#,
        version: "v0.19",
        was: r#"**Phase 0 benchmark task:** a SmolLM2-135M forward pass with hooks and one SAE training step at 16k width, on both CUDA and CPU, plus a Gemma-2-2B bf16 forward pass on CUDA to confirm it fits in VRAM. Record results in `docs/backend-benchmarks.md`."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"two models into VRAM at once"#,
        version: "v0.19",
        was: r#"- **Paired stores for diffing:** diff methods that need both models' activations on the same tokens (`diff-sae`, `crosscoder`, KL recovery) read from two stores captured separately on the same corpus with the same tokenization and sampling. Stores record a corpus/sampling hash, and paired reads are joined on `(doc_id, token_pos)`; mismatched stores are rejected. This avoids loading two models into VRAM at once."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"On a 12 GB GPU, local models"#,
        version: "v0.19",
        was: r#"- **LLM backend is pluggable:** the Claude API or a local model served through an OpenAI-compatible endpoint (e.g. llama.cpp or vLLM). On a 12 GB GPU, local models are limited to roughly 7–8B quantized, which is fine for a scorer but weak as an explainer. Default: Claude API as explainer; a small local model or the API as scorer. Don't run a local LLM on the same GPU during capture or training jobs."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"on CUDA and CPU with logits matching"#,
        version: "v0.19",
        was: r#"- **Phase 0:** candle-mi runs SmolLM2-135M (or the documented substitute) on CUDA and CPU with logits matching the reference. If not, evaluate using candle-transformers directly for the model layer before going further."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"Backend benchmarks on CUDA and CPU"#,
        version: "v0.19",
        was: r#"- Backend benchmarks on CUDA and CPU (§5.2), including **TopK and BatchTopK** training steps (BatchTopK needs a top-k over the whole batch × width on the GPU)."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"forward pass fits in VRAM"#,
        version: "v0.19",
        was: r#"- Gemma-2-2B access: `HF_TOKEN` read from the environment (§7.4), model loads, and a bf16 forward pass fits in VRAM."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"within tolerance on CUDA and CPU"#,
        version: "v0.19",
        was: r#"- Acceptance: `brightfield-formats` passes its test vectors and builds without candle; every checklist item is confirmed or has a documented workaround; SmolLM2-135M logits match the reference fixtures within tolerance on CUDA and CPU; tests prove secrets never reach logs or provenance; re-saving an identical dictionary reproduces its ID, and changing any weight, encoder setting, or normalization setting changes the weights hash (checked with test vectors)."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"if VRAM requires"#,
        version: "v0.19",
        was: r#"- Acceptance: imported Gemma Scope features reproduce published activation behavior on sample features; a full screen of one 16k-feature map on Gemma-2-2B completes (locally, or on a cloud GPU if VRAM requires) with a reported false-negative bound; reports follow the active / annotated / causal language of §10.7."#,
    },
    Retired {
        finding: "owner, 2026-12-11",
        pattern: r#"\*\*VRAM:\*\*"#,
        version: "v0.19",
        was: r#"- **VRAM:**"#,
    },
    Retired {
        finding: "P1-6a, owner 2026-12-11",
        pattern: r#"input_normalization"#,
        version: "v0.21",
        was: r#"  - `input_normalization`: method and constants, or null;"#,
    },
    Retired {
        finding: "P1-6a, owner 2026-12-11",
        pattern: r#"normalized inputs"#,
        version: "v0.21",
        was: r#"The dictionary's reconstruction error stays in `h'` untouched, so every measured effect comes from the targeted feature, not from swapping in an approximate reconstruction. Tests verify this for every dictionary architecture, including non-unit-norm decoders and normalized inputs."#,
    },
    Retired {
        finding: "P1-6a, owner 2026-12-11",
        pattern: r#"scale the correction back"#,
        version: "v0.21",
        was: r#"**Input normalization:** if the dictionary was trained on normalized activations (e.g. scaled to a fixed norm), compute `a_i` on the normalized input and scale the correction back to the model's activation space before applying it. The dictionary manifest records the normalization so this is automatic."#,
    },
    Retired {
        finding: "P0-1, owner 2026-12-11",
        pattern: r#"per-token threshold"#,
        version: "v0.21",
        was: r#"  - `encoder`: everything needed to run the encoder exactly: activation function; `k` for TopK; for BatchTopK, the batch-level `k` used in training and the per-token threshold used at inference; JumpReLU threshold handling;"#,
    },
    Retired {
        finding: "P0-6a, owner 2026-12-11",
        pattern: r#"`pre_tokenizer`, and `added_tokens` sections"#,
        version: "v0.21",
        was: r#"| `tokenizer_hash` | SHA-256 of the canonical JSON (§B.3) of the tokenizer's `model` (vocabulary and merges), `normalizer`, `pre_tokenizer`, and `added_tokens` sections from `tokenizer.json`. Chat templates and other configuration are excluded, since they don't change how text is tokenized. Null for synthetic models. |"#,
    },
    Retired {
        finding: "P1-3a, owner 2026-12-11",
        pattern: r#"`sparsity` \(each feature"#,
        version: "v0.21",
        was: r#"- `generator.json`: `n_features`, `d` (activation dimension), `sparsity` (each feature's independent probability of being active per sample), `magnitude` (distribution of active values: `{"kind": "uniform", "low", "high"}` or `{"kind": "exponential", "mean"}`), `noise_std` (Gaussian noise added to each activation), `n_samples`, `samples_per_document` (consecutive samples grouped into a pseudo-document, so document-level rules apply), and `seed`."#,
    },
    Retired {
        finding: "I-6",
        pattern: r#"Tensor names\*\* \(normative\)"#,
        version: "v0.21",
        was: r#"- **Tensor names** (normative): `W_enc` `[d_in, width]`, `b_enc` `[width]`, `W_dec` `[width, d_out]`, `b_dec` `[d_out]`; plus `threshold` `[width]` for `jumprelu`. Crosscoders read the concatenation `[h_A; h_B]`, so their encoder is `W_enc` `[2·d_in, width]` with `b_enc` `[width]`, and they store per-model decoders as `W_dec.A`, `W_dec.B`, `b_dec.A`, `b_dec.B`. The weights hash (§B.4.2) is computed over exactly these tensors."#,
    },
    Retired {
        finding: "owner 2026-12-11 (schemas and validators)",
        pattern: r#"checks any output against the schemas"#,
        version: "v0.21",
        was: r#"- **Conformance:** `formats/` holds the conformance vectors and the JSON Schemas (§B.13). `brightfield validate <path>` checks any output against the schemas."#,
    },
    Retired {
        finding: "owner, 2026-12-12 (Phase 3 hard gate)",
        pattern: r#"only started once the core is solid"#,
        version: "v0.22",
        was: r#"- **Extensions: Phases 4–5.** Valuable, but only started once the core is solid."#,
    },
    Retired {
        finding: "owner, 2026-12-12 (Phase 3 hard gate)",
        pattern: r#"go/no-go passes \(or QUAL ships labeled uncalibrated\)"#,
        version: "v0.22",
        was: r#"- Acceptance: the Phase 3 go/no-go passes (or QUAL ships labeled uncalibrated); `brightfield bench` runs end-to-end on CPU; results are checked into `docs/bench/`."#,
    },
    Retired {
        finding: "owner, 2026-12-12 (Phase 3 hard gate)",
        pattern: r#"and don't start Phase 2b until checkpoint 2 has\. "#,
        version: "v0.22",
        was: r#"- **Stop at the review checkpoints.** Don't start Phase 2a until checkpoint 1 in §11 has been run and its Critical and Major findings are fixed in the spec, and don't start Phase 2b until checkpoint 2 has. Say so in the milestone report of the phase before each."#,
    },
    Retired {
        finding: "owner, 2026-12-12 (Phase 3 hard gate)",
        pattern: r#"ships labeled uncalibrated and its defaults are revisited"#,
        version: "v0.22",
        was: r#"- **Phase 3:** on `planted-v1`, for `same-dict` and `diff-sae` separately, over the variant types each mode can call (`same-dict`: `SHIFT`, `DEL`; `diff-sae`: all), excluding don't-care regions: recall ≥ 0.7 among `PASS` calls, **and** the observed false discovery rate among `PASS` calls is at most 2α. If the false discovery rate check fails for a mode, that mode's QUAL ships labeled uncalibrated and its defaults are revisited."#,
    },
    Retired {
        finding: "P0-7, owner 2026-12-12",
        pattern: r#"`\*\.bin`, `\*\.pth`, `\*\.pt`, `\*\.gguf`"#,
        version: "v0.23",
        was: r#"- **Local models:** `--model-name` is required and becomes `model_short`. `rev7` is the first 7 hex characters of the **local weights hash**: SHA-256 over the model's weight files (`*.safetensors`, `*.bin`, `*.pth`, `*.pt`, `*.gguf`, and their index files) in the model directory, using paths relative to that directory with `/` as the separator, sorted by their UTF-8 bytes. Each file contributes its path length (u64 little-endian), its path, its byte length (u64 little-endian), and its bytes. The comparability key records `model_repo: "local:<model-name>"` and the full hash as `model_revision`."#,
    },
    Retired {
        finding: "P0-8, owner 2026-12-12",
        pattern: r#"applied to the case's `generator/` directory \(all files in it\)"#,
        version: "v0.23",
        was: r#"- **Synthetic models** (truth-set generators): `model_short` is the case ID, and `rev7` comes from the local weights hash rule applied to the case's `generator/` directory (all files in it)."#,
    },
    Retired {
        finding: "P0-6b",
        pattern: r#"canonical JSON \(§B\.3\) of the tokenizer's `model`"#,
        version: "v0.23",
        was: r#"| `tokenizer_hash` | SHA-256 of the canonical JSON (§B.3) of the tokenizer's `model` (vocabulary and merges), `normalizer`, `pre_tokenizer`, `added_tokens` and `post_processor` sections from `tokenizer.json`. `rule:comparability.tokenizer-sections` Its `decoder`, `truncation` and `padding`, chat templates and other configuration are excluded: decoding doesn't change the token IDs a model receives, and truncation and padding are off (below). Null for synthetic models. |"#,
    },
    Retired {
        finding: "P0-12a",
        pattern: r#"^- `config_hash`;$"#,
        version: "v0.23",
        was: r#"- `config_hash`;"#,
    },
    Retired {
        finding: "P0-12a, N10 owner 2026-12-12",
        pattern: r#"each input file or model with its hash or revision"#,
        version: "v0.23",
        was: r#"- `inputs`: each input file or model with its hash or revision;"#,
    },
    Retired {
        finding: "P0-7, owner 2026-12-12 (L4's fresh review)",
        pattern: r#"content hash of their weight files"#,
        version: "v0.23",
        was: r#"Local models without a repository revision use a content hash of their weight files plus a `--model-name` alias; dictionaries trained on two models (diff-SAEs, crosscoders) use both model references (§B.4.3)."#,
    },
    Retired {
        finding: "N10, owner 2026-12-12 (L4's fresh review)",
        pattern: r#"corpus/sampling hash"#,
        version: "v0.23",
        was: r#"Stores record a corpus/sampling hash, and paired reads are joined on `(doc_id, token_pos)`; mismatched stores are rejected."#,
    },
    Retired {
        finding: "P0-12a (L4's fresh review): the run's settings are hashed too",
        pattern: r#"the objects whose contents this appendix hashes"#,
        version: "v0.23",
        was: r#"- **Hashed objects:** the objects whose contents this appendix hashes, the `encoder` of a dictionary (§B.6.3) and a synthetic generator's `generator.json` (§B.12.4), have no default values:"#,
    },
    Retired {
        finding: "P2a-7",
        pattern: r#"the short form refers to the \*\*first\*\* one listed"#,
        version: "v0.24",
        was: r#"- **Short form** `:<index>` MAY be used inside a file whose header or manifest names the dictionary it refers to. When a header lists several dictionaries (e.g. two diff-SAE seeds), the short form refers to the **first** one listed."#,
    },
    Retired {
        finding: "N3, owner 2026-12-09 (decision 5): the ID strings record the hash scheme",
        pattern: r#"four parts joined by `-`"#,
        version: "v0.24",
        was: r#"`<arch>-<width>-s<seed>-<hash12>`: four parts joined by `-`, where `hash12` is 12 lowercase hex characters. `rule:id.dict-id`"#,
    },
    Retired {
        finding: "P2a-8",
        pattern: r#"comma-separated dictionary IDs"#,
        version: "v0.24",
        was: r#"- what was compared, by mode: `same-dict`: `map_a` and `model_b`; `match`: `map_a`, `map_b`, and `replicates` (comma-separated dictionary IDs); `diff-sae`: `diff_dicts` (comma-separated, two or more seeds), `model_a`, and `model_b`; `crosscoder`: `diff_dicts`, `model_a`, and `model_b`"#,
    },
    Retired {
        finding: "P2a-8",
        pattern: r#"the replicate's dictionary ID is recorded as"#,
        version: "v0.24",
        was: r#"  - **FQ v0 (Phase 3)** uses only inputs that exist by then and on synthetic models: the feature's best match score in a seed replicate (the replicate's dictionary ID is recorded as `fq_replicate`), log coverage, and the dead and dense flags."#,
    },
    Retired {
        finding: "P0-18",
        pattern: r#"the validator still checks the full hash and reports a collision"#,
        version: "v0.24",
        was: r#"- `hash12`: the first 12 hex characters (48 bits) of the **weights hash**. The full hash is in the dictionary manifest. `rule:id.hash12` Collisions are improbable at any realistic number of dictionaries; the validator still checks the full hash and reports a collision as an error rather than changing the ID."#,
    },
    Retired {
        finding: "owner, 2026-12-12 (L5: only shipped models)",
        pattern: r#"per model, or a reference"#,
        version: "v0.24",
        was: r#"        ├── models/              # one local model directory (§B.4.1) per model, or a reference; planted-diff cases include A, B, and the sham B′"#,
    },
    Retired {
        finding: "owner, 2026-12-12 (L5: models a, b and sham)",
        pattern: r#"`<model>`, a name \(§B\.4\), is the name of the model's directory"#,
        version: "v0.24",
        was: r#"- **Planted models** (the models of a planted-difference case, §10.3): each is a local model directory in its case's `models/` (§B.12.1), and its `model_revision` is that directory's local weights hash, whose first 7 hex characters are its `rev7`, so a package's models are identified by the weights it ships, whether or not training them again would give the same weights (§7.4). Its `model_short` is `<case_id>-<model>` and its `model_repo` is `bench:<package>@<version>/<case_id>/<model>`, where `<package>@<version>` is the package's reference (§B.4.5) and `<model>`, a name (§B.4), is the name of the model's directory. How the models were trained is recorded in the package manifest's `provenance` (§B.7). `rule:id.planted-model`"#,
    },
    Retired {
        finding: "L5, 2026-12-12: §B.7 has no field for the training; open with T2",
        pattern: r#"How the models were trained is recorded in the package manifest's `provenance`"#,
        version: "v0.24",
        was: r#"- **Planted models** (the models of a planted-difference case, §10.3): each is a local model directory in its case's `models/` (§B.12.1), and its `model_revision` is that directory's local weights hash, whose first 7 hex characters are its `rev7`, so a package's models are identified by the weights it ships, whether or not training them again would give the same weights (§7.4). Its `model_short` is `<case_id>-<model>` and its `model_repo` is `bench:<package>@<version>/<case_id>/<model>`, where `<package>@<version>` is the package's reference (§B.4.5) and `<model>`, a name (§B.4), is the name of the model's directory. How the models were trained is recorded in the package manifest's `provenance` (§B.7). `rule:id.planted-model`"#,
    },
    Retired {
        finding: "P2a-7",
        pattern: r#"Feature IDs \(short form allowed\)"#,
        version: "v0.24",
        was: r#"| `FEATURE_A`, `FEATURE_B` | Feature IDs (short form allowed); `.` if absent; comma-separated for the multi-feature side of `SPLIT` / `MERGE`. In `same-dict` files both columns hold the same A-dictionary feature. In `DIFF` rows, `FEATURE_A` is `.` and `FEATURE_B` is the diff latent's ID (§B.4.3). |"#,
    },
    Retired {
        finding: "owner, 2026-12-17 (goodhart-gate moved to its own repository)",
        pattern: r#"── goodhart-gate/"#,
        version: "v0.25",
        was: r#"│   ├── goodhart-gate/         # a gate between an optimizer and its held-out evaluations; its own spec and version (§5.5)"#,
    },
    Retired {
        finding: "owner, 2026-12-17 (goodhart-gate moved to its own repository)",
        pattern: r#"Independent reference for `goodhart-gate`"#,
        version: "v0.25",
        was: r#"| Independent reference for `goodhart-gate`'s conformance vectors (`crates/goodhart-gate/SPEC.md`, GQ8): a vector counts only when this reference and the crate agree on it | Decided 2026-12-11 (GQ8), for the reason of the row above. For example, Python's `json` accepts `NaN`, a repeated key and an unpaired surrogate by default, and the gate's contract refuses all three (its §3.2) | Before L3 |"#,
    },
    Retired {
        finding: "owner, 2026-12-17 (goodhart-gate moved to its own repository)",
        pattern: r#"(crates|scripts)/goodhart-gate"#,
        version: "v0.25",
        was: r#"- **`goodhart-gate` stands apart too** (owner, 2026-12-11). It is meant to be the only way that an agent which changes models, and keeps the changes that score better, learns how they score on held-out evaluations. Whether it is depends on how it is deployed. It answers with coarse decisions, counts and caps the submissions, and logs everything for people. It has its own spec and version, `crates/goodhart-gate/SPEC.md`, and depends on no Brightfield crate, so that it can move to its own repository. Its code is in the same crate, and an independent Python reference, `scripts/goodhart-gate/check.py` (§5.4), checks its conformance vectors."#,
    },
];

/// Values compare as written, except that a comma between digits is a thousands separator
/// (`12,800` is `12800`) and trailing zeros after a decimal point don't count (`0.50` is `0.5`).
fn same_value(a: &str, b: &str) -> bool {
    let plain = |s: &str| -> String {
        let chars: Vec<char> = s.chars().collect();
        chars
            .iter()
            .enumerate()
            .filter(|&(i, &c)| {
                !(c == ','
                    && i > 0
                    && chars[i - 1].is_ascii_digit()
                    && chars.get(i + 1).is_some_and(char::is_ascii_digit))
            })
            .map(|(_, &c)| c)
            .collect()
    };
    let decimal = |s: String| -> String {
        let is_decimal = s.matches('.').count() == 1
            && s.chars().all(|c| c.is_ascii_digit() || c == '.')
            && s.len() > 1;
        if is_decimal {
            s.trim_end_matches('0').trim_end_matches('.').to_owned()
        } else {
            s
        }
    };
    decimal(plain(a)) == decimal(plain(b))
}

const TABLE_MARKER: &str = "<!-- defaults-table -->";

/// Rows of the defaults table: name → (value, line).
type Rows = BTreeMap<String, (String, usize)>;

/// The defaults table's rows, and the 0-based line range from its marker to its last row.
fn table(spec: &Spec) -> Result<(Rows, std::ops::Range<usize>), String> {
    let start = spec
        .lines
        .iter()
        .position(|l| l.trim() == TABLE_MARKER)
        .ok_or_else(|| format!("SPEC.md has no line {TABLE_MARKER}"))?;
    let rows_start = start + 1;
    let rows_end = spec.lines[rows_start..]
        .iter()
        .position(|l| !l.trim_start().starts_with('|'))
        .map_or(spec.lines.len(), |p| rows_start + p);
    let code = Regex::new(r"^`([^`]+)`$").unwrap();
    let mut rows = BTreeMap::new();
    // Skip the header row and the separator row.
    for index in rows_start + 2..rows_end {
        let cells: Vec<&str> = spec.lines[index].split('|').map(str::trim).collect();
        let (Some(name), Some(value)) = (
            cells.get(1).and_then(|c| code.captures(c)),
            cells.get(2).and_then(|c| code.captures(c)),
        ) else {
            return Err(format!(
                "SPEC.md:{}: a defaults row needs `name` and `value` in its first two cells",
                index + 1
            ));
        };
        rows.insert(name[1].to_owned(), (value[1].to_owned(), index + 1));
    }
    if rows.is_empty() {
        return Err(format!(
            "SPEC.md:{}: the defaults table has no rows",
            start + 1
        ));
    }
    Ok((rows, start..rows_end))
}

pub fn run(spec: &Spec) -> Vec<String> {
    check(spec, DEFAULTS, RETIRED)
}

pub fn check(spec: &Spec, defaults: &[Default], retired_claims: &[Retired]) -> Vec<String> {
    let mut errors = Vec::new();
    // A broken table is reported, and the retired wording is still checked.
    let (rows, table_lines) = match table(spec) {
        Ok(t) => t,
        Err(e) => {
            errors.push(e);
            (Rows::new(), 0..0)
        }
    };
    let in_table = |line: usize| table_lines.contains(&(line - 1));

    let listed: BTreeMap<&str, &Default> = defaults.iter().map(|d| (d.name, d)).collect();
    for (name, (_, line)) in &rows {
        if !listed.contains_key(name.as_str()) {
            errors.push(format!(
                "SPEC.md:{line}: default {name} has no patterns in xtask/src/claims.rs"
            ));
        }
    }
    let mut mentions = 0;
    for default in defaults.iter().filter(|_| !rows.is_empty()) {
        let Some((value, _)) = rows.get(default.name) else {
            errors.push(format!(
                "xtask/src/claims.rs: default {} is not in the SPEC.md defaults table",
                default.name
            ));
            continue;
        };
        for pattern in default.patterns {
            let re = match Regex::new(pattern) {
                Ok(re) => re,
                Err(e) => {
                    errors.push(format!("{}: bad pattern {pattern}: {e}", default.name));
                    continue;
                }
            };
            let mut found = 0;
            for (line, text) in spec.current().filter(|(l, _)| !in_table(*l)) {
                for cap in re.captures_iter(text) {
                    found += 1;
                    if std::env::var_os("XTASK_VERBOSE").is_some() {
                        println!("  {} SPEC.md:{line}: {:?}", default.name, &cap[0]);
                    }
                    match cap.get(1) {
                        Some(stated) if same_value(stated.as_str(), value) => {}
                        Some(stated) => errors.push(format!(
                            "SPEC.md:{line}: {} is {value} in the defaults table, but this line says {}",
                            default.name,
                            stated.as_str()
                        )),
                        None => errors.push(format!(
                            "{}: pattern {pattern} has no group 1",
                            default.name
                        )),
                    }
                }
            }
            if found == 0 {
                errors.push(format!(
                    "{}: pattern {pattern} matches nothing in SPEC.md; remove or fix it",
                    default.name
                ));
            }
            mentions += found;
        }
    }

    let mut retired_present = 0;
    for retired in retired_claims {
        let re = match Regex::new(retired.pattern) {
            Ok(re) => re,
            Err(e) => {
                errors.push(format!("{}: bad pattern: {e}", retired.finding));
                continue;
            }
        };
        for (line, text) in spec.current() {
            if let Some(m) = re.find(text) {
                retired_present += 1;
                errors.push(format!(
                    "SPEC.md:{line}: retired wording ({}) is back: {:?}, from {}'s {:?}",
                    retired.finding,
                    m.as_str(),
                    retired.version,
                    retired.was
                ));
            }
        }
    }
    println!(
        "lint-claims: {} defaults, {mentions} mentions checked; {} retired sentences, {retired_present} lines with one",
        rows.len(),
        retired_claims.len()
    );
    errors
}
