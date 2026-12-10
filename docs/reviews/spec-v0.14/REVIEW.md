# SPEC.md v0.14 review — 2026-12-09

Reviewed: SPEC.md v0.14 (formats Draft 0.3, 1,200 lines), committed verbatim at the repo root in the same change as this file. Line numbers refer to that version.

In this document, `scripts/…` means the review's own script folder. It is kept outside the repo, because §5.4 allows Python only in the repo's `scripts/`, and only for justified uses. It is not the repo's `scripts/` directory.

## How it was searched

There were five independent reviewers, each with one class of defect. None of them was told what the others, or the earlier read-through, had found.

| Reviewer | Class | Method | What the method can't see |
|---|---|---|---|
| Consistency | The same thing stated differently in two places; stale text; broken references | Built lists with scripts: every number and threshold, CLI flag, enum value and backticked name, all 294 `§` cross-references, every phase mention, and every "recorded" statement, then compared them. Also checked changelog items v0.12–0.14 against the body | Conflicts worded in vocabulary it didn't search for; values that are consistent everywhere but wrong. It missed the toy-v0 0.7/0.9 threshold conflict, which the methods reviewer found |
| Formats | Could two independent implementations of Appendix B produce different bytes, IDs, hashes or validator results? | Implemented each rule two or more plausible ways (weights hash, tokenizer hash, local hash, generator, FVF parsing, ID grammars) and showed the outputs differ | Whether the list of plausible readings is complete; whether the formats are a good design |
| Statistics | Validity of tests, nulls, FDR, QUAL, ICC, KL recovery, calibration, go/no-go | Recomputed every number; pure-Python simulations (numpy and scipy aren't installed) under stated assumptions | Anything that depends on measured distributions (null shapes, firing rates, plant effects). Simulations show that a mechanism exists, not how big it is on real models |
| Methods & plan | ML soundness, arithmetic, phase dependencies, whether acceptance criteria can be checked | Read against cited practice (some papers fetched, some from memory, as marked); recomputed §13; finite-difference check of KL gradients; read candle-mi 0.2.3 source | Real throughput, VRAM and convergence (no code exists) |
| External facts | Claims about candle-mi, models, papers, crates | Listed about 60 claims, then checked them against candle-mi 0.2.3 source, the HF API, config and tokenizer files, arXiv, and the CellGemma report and card. Ran HF `tokenizers` on the card's examples | Runtime behaviour (read the source, ran nothing); paraphrased claims in papers (grep) |

**What I added afterwards:**
- I checked 17 findings against the spec text myself (marked ✓ below). All 17 hold. Findings that rest on simulations, candle-mi source or external sources were not rechecked. Their evidence is the reviewers' scripts in `scripts/`.
- I measured one thing myself: the SmolLM2-135M and -Instruct `tokenizer.json` files are identical in every section B.9 hashes, and also in `post_processor` (`scripts/smollm2_tokenizer_compare.py`). So the tokenizer-hash gaps below don't affect the Phase 2 pair.

**Calibration of the method:**
- All four issues from my earlier single read were found independently: canonical JSON, 3 vs 5 replicates, the COV store, and the stale `null` examples.
- Overlaps:
  - The COV-store mismatch and the FILTER row at 1142 were each found by four reviewers.
  - `within_set_p` was found by three.
  - Short-form resolution was found by two.
- Two earlier changes didn't hold up when tested:
  - **Hash rules.** The formats 0.3 changelog says the local-weights hash and the synthetic rev7 were made "precise", and that the dictionary hash now covers encoder settings. Implementing each rule two ways still produces different hashes.
  - **Statistics.** The statistics reviewer's count: 15 of its 32 findings are in text that v0.13's fixes introduced.

**What this does not establish:** that the spec is otherwise sound. Each reviewer made one pass over one class of defect. Classes nobody was assigned are unexamined. This includes:
- security or threat modelling beyond secrets handling;
- UX of the CLI;
- licensing beyond what the external reviewer checked;
- Appendix A beyond the facts checked.

Severity labels are the reviewers'. Where reviewers disagreed, the higher one is kept.
Tags:
- `meas` = backed by a script or computation;
- `judg` = judgment;
- `needs-meas` = can only be settled by Phase 0–2a numbers.

---

## Phase 0 — Appendix B identifiers, hashes, manifest (blocks `brightfield-formats`)

These matter first. Phase 0 test vectors freeze whatever the code does, and IDs are meant to be stable forever (§14).

- **P0-1 [Critical][meas] ✓** `encoder` and `input_normalization` have no schema (no key names, types or number forms), yet their canonical JSON is hashed into every dictionary ID (887, 973–974). Three spellings of the same TopK settings gave three different hash12 values (`scripts/formats/weights_hash.py`).
- **P0-2 [Major][meas] ✓** "Canonical JSON (keys sorted, no whitespace)" doesn't fix how numbers are written or how strings are escaped (887, 1026). Python gives `{"a":1e-07,"b":"\u00e9"}`; serde_json gives `{"a":1e-7,"b":"é"}`. Fix: cite RFC 8785 (JCS).
- **P0-3 [Major][meas]** Weights hash: it's unclear whether `encoder` and `input_normalization` are one JSON value or two, and how they're wrapped. Four readings gave four hash12 values (887).
- **P0-4 [Major][meas]** Weights hash: which tensors are required is unstated; whether extra tensors are allowed is unstated (if allowed, they go unhashed); raw-bytes element order is unstated (968). `origin` and the training stats have no keys.
- **P0-5 [Major][meas] ✓** `encoder` doesn't record whether `b_dec` is subtracted from the input. SAELens configs set this both ways, and candle-mi honours it (`src/sae/mod.rs:721`). So two dictionaries that behave differently can share an ID (973).
- **P0-6 [Major][meas] ✓** Tokenizer hash:
  - how the four sections are combined, whether null sections are kept, and what happens with no `tokenizer.json` are all unstated (8 readings gave 8 hashes);
  - it excludes `post_processor`, which does change tokenization: gemma-4-E4B adds `<bos>` and CellGemma doesn't.

  Doesn't affect the SmolLM2 pair (measured). See A-4 (1026, 1033).
- **P0-7 [Major][meas]** Local weights hash: the pattern for "index files" is unnamed; recursion, symlinks, path length in bytes vs characters, and Unicode normalization are all unstated (877).
- **P0-8 [Major][meas]** Synthetic rev7 hashes `generator/` byte for byte. A `.DS_Store` file or a pretty-printed `generator.json` changes the model reference (878).
- **P0-9 [Major][judg]** `matryoshka` is listed as an `arch`/activation type, but it's a training scheme over an inner activation. The same dictionary could be named `matryoshka-…` or `batchtopk-…`. The inner activation is never specified (882, 198).
- **P0-10 [Major][meas]** Width rule: "`k` suffix only when an exact multiple of 1,024" makes both `16384` and `16k` valid. It needs "if and only if" (883).
- **P0-11 [Major][meas] ✓** `kind` is a required manifest field, but no values are defined anywhere (904). The choice between `comparability` and `_a`/`_b` is undefined for bench outputs and for the `.bfdict` training-store key. The hub-alias field has no name.
- **P0-12 [Major][meas]** Provenance fields have no types (992–1000). What `config_hash` is computed over is undefined, and so is how a directory input such as a store is hashed.
- **P0-13 [Major][meas]** Comparability:
  - the `corpus.hash` input, the shape of `sampling`, and the `quantization` names are undefined (1025–1027);
  - `model_repo` for synthetic and planted models is undefined (1022 vs 877–878);
  - `case_id` has no grammar, though it becomes `model_short`.
- **P0-14 [Major][meas] ✓** Versioning contradicts itself:
  - "Readers MUST accept any MINOR" (857) vs "any 0.x change may be breaking" (860).
  - No table of per-format versions.
  - FVF stayed at 0.6 although formats 0.3 changed it (1104, 1196).
- **P0-15 [Major][judg]** B.13 test vectors carry only a valid/invalid outcome. There are no input→expected-value vectors for hashes, rev7 or IDs, and nothing says whether the validator or the text wins when they disagree (1188–1192).
- **P0-16 [Minor][meas]** Hub revisions are git commit hashes, not SHA-256 (866 vs 876). The SHA-1 length point is the reviewer's judgment.
- **P0-17 [Minor][meas]** Seed, layer and index have no canonical decimal form (`s042` vs `s42`) (884, 892).
- **P0-18 [Minor]** The collision check has no stated scope (885).
- **P0-19 [Minor][meas]** The same example hash12 `3f9a1c08b2d4` is used for two different dictionaries (330, 890, 1106).
- **P0-20 [Minor]** The §7.2 summary says hash12 comes from the weights only, which is out of date with B.4.2 (328).

## Phase 0 — candle-mi capability checklist (facts that change its outcome)

From candle-mi 0.2.3 source (read, not run). Paths are inside the crate.

- **C-1 SAE loading.** SAELens `cfg.json` + safetensors loading exists, so the checklist's "may be NPZ only" (555) is wrong. But:
  - only `standard`, `jumprelu` and `topk` are accepted;
  - `normalize_activations` is parsed and never applied, and other modes silently become None (`src/sae/mod.rs` ~197–199, 705–752);
  - the NPZ loader hardcodes `hook_resid_post` (L492).

  Fix: encode in `brightfield-dict`, and make the checklist compare encoded activations, not just loading (methods + external).
- **C-2 Start-from-layer forward.** Not public: `forward_layer_range` is private (`src/transformer/mod.rs` L237). The spec's fallback works. A small upstream PR is possible (§6.6, 554).
- **C-3 bf16.** `MIModel::from_pretrained` always uses F32. bf16 needs `GenericTransformer::load(…, DType::BF16, …)`. Gemma-2-2B is stored as F32 shards on the Hub (134, 553, 558).
- **C-4 Hooks.** The mapping is `resid_pre→ResidPre`, `resid_post→ResidPost`, `attn_out→AttnOut`, `mlp_out→MlpOut`, `mlp_in→MlpPre`. `MlpPre` is the post-norm MLP input; TransformerLens `hook_mlp_in` is the un-normalized resid_mid. candle-mi's string names reuse TransformerLens names for different tensors, so SAELens export needs a Brightfield-owned name map (117–122).
- **C-5 Trainable backbones.**
  - `GenericTransformer` has gradients but no seeded init.
  - The only seeded ChaCha8 init is `OthelloGpt`, which needs the `diffusion` feature, is GPT-2-style, and has `causal: false` by default.
  - There is no `GenericTransformer` backward test.

  §10.3 (483) depends on this, and Phase 3 trains through it, yet the differentiability check is scheduled for Phase 4 (600). Move that check to Phase 0.
- **C-6 InterpBench.**
  - Licenses: models CC-BY-4.0, code MIT.
  - Of 86 cases, 84 have no normalization, all use learned positions, and 50 have d_model 4. Neither candle-mi backend fits, so converting the files won't make the test load succeed; a custom backend is needed.
  - The `anamnesis` crate can parse `.pth` in Rust, which could remove the §5.4 Python row (159, 486, 559).
- **C-7 Secrets.** candle-mi's downloader also reads `HUGGING_FACE_HUB_TOKEN` and the `hf auth login` token file, so a token stored on disk is used silently (§7.4, 337).
- **C-8 Training.** SAE training isn't provided; there's only CLT training, and no training loop ships. §16's "SAE/transcoder loading and training" overstates it (695). The Phase 1 trainer is Brightfield's own work.
- **C-9 Metal.** The `metal` feature exists, but `from_pretrained` picks CUDA or CPU only. Note: the development machine in this session is an arm64 Mac.

## Phase 1

- **P1-1 [Major][meas] ✓** toy-v0 recall uses a fixed threshold of 0.7 (567); B.12.2's feature-recovery default is 0.9 (1172). The gate's recall ≥ 0.8 (542) can pass at one threshold and fail at the other.
- **P1-2 [Major][meas]** The toy-v0 generator isn't reproducible across tools (1183–1186). Unspecified:
  - how `seed` becomes a ChaCha8 key;
  - how uniform floats are formed;
  - the uniform, exponential and Gaussian samplers;
  - dtype and summation order;
  - `doc_id`.

  Under different choices, a fixed stand-in stream gives different active sets (`scripts/formats/generator.py`).
- **P1-3 [Major][meas]** `sparsity` is a scalar, so every feature has the same frequency. The gate's "features above a minimum frequency" then includes either all features or none. No toy-v0 configs are pinned (1184, 542).
- **P1-4 [Major][meas]** Synthetic stores have no layer or hook, so store tensor names and feature IDs are undefined (957, 892).
- **P1-5 [Major][meas] ✓** Loss recovered has no formula, ablation baseline or evaluation corpus. It is undefined for diff-SAEs and crosscoders, but required in every `.bfdict` manifest (202, 411, 976).
- **P1-6 [Major][meas]** Input normalization for Brightfield's own trainer is unspecified. So is which normalization constant A's dictionary uses on h_B in `same-dict`, and the §6.5.4 Δ terms don't account for normalization (196–204, 282–292, 306).
- **P1-7 [Major][meas]** BatchTopK inference: the paper uses one global scalar θ. The spec says "per-token threshold" with no shape, estimation method or tensor slot. candle-mi's loader has no BatchTopK (973).
- **P1-8 [Major][judg]** No training recipe (L1 variant, k/coefficient choice, dead-latent mitigation, LR, tokens). Architectures are compared without matched L0 (198–199).
- **P1-9 [Major][meas] ✓** No maximum sequence length or chunking rule (no hits in the spec). Evaluation stores need "every position of each document" (188, 281).
- **P1-10 [Major][meas]** Corpora `data/pile-sample`, `heldout`, `stats` and `eval` are never defined: no source, size, license or disjointness requirement. The HF Pile repo is a 25 kB stub with license "other". The corpus license decides redistributability, because `examples.parquet` stores text (353–372).
- **P1-11 [Major][meas]** These acceptance terms aren't checkable as written:
  - "within tolerance" (561);
  - "sensible" and "low" (569);
  - "reproduce published activation behavior" (604).

  The Phase 2 gate passes on a single PASS variant.
- **P1-12 [Major][meas]** Thresholds with no default:
  - dense, dead, positional MI, unigram (208–209);
  - flag A (438);
  - "usable" annotation (414);
  - validity drop (242);
  - "token type" (525).
- **P1-13 [Major][meas]** Store `index.parquet`:
  - columns have no types;
  - `doc_id` is undefined;
  - how `shard` maps to a filename is undefined;
  - `shuffled` has no field for its seed (952–959).
- **P1-14 [Major][meas]** `.bfmap` tables have no types, and nullability is ambiguous. `evidence_flags` has no order. `examples.parquet` doesn't record where the activating token sits in the context (925–946).
- **P1-15 [Major]** Logit effects are computed (207) and sent to the explainer (214), but `.bfmap` has nowhere to store them.
- **P1-16 [Minor][meas]** "PCA directions of the same count" is impossible when n_features > d (493).
- **P1-17 [Minor][judg]** The Phase 1 gate checks recall only, not precision (542).
- **P1-18 [Minor]** `brightfield stats` is never defined. Residual magnitude is assigned to `stats` (564) but stored in the map manifest (925).
- **P1-19 [Minor][judg]** Excluding BOS is given only as an example, not a default (193).
- **P1-20 [Minor]** Paulo & Belrose's 0.7 cutoff uses encoder and decoder cosine; the spec's basic matching uses decoder only (199). Match rates aren't comparable.
- **P1-21 [Minor]** These are said to be "recorded" but have no field:
  - shuffle buffer size (192);
  - enrichment top-N (222);
  - annotation sampling settings (224);
  - Hungarian vs greedy (247).

## Phase 2a — annotation, `same-dict`, knockouts, FVF

- **P2a-1 [Major] ✓** The review-checkpoint premise is false. Line 579 says "Phases 0–2a don't depend on the variant statistics", but 2a builds `same-dict` "with the statistics of §6.5.3" and FVF (574–575). Both are in the checkpoint's own scope (580).
- **P2a-2 [Major][meas, needs-meas]** The `same-dict` bootstrap z-test is anti-conservative near the minimum count. Simulated, with about 24 firings in 12 documents, it rejects 0.0087 at nominal 0.001, and the effect floor removes almost none of that. The cap rationale fails too: 2,000 replicates can only check the tail down to about 5e-4 (258, 263, 267; `scripts/stats/samedict_null_floor.py`).
- **P2a-3 [Major][meas, judg premise]** Median background correction turns unchanged features into calls when about half the features shift (275–276; `scripts/stats/misc.py`).
- **P2a-4 [Major][meas, surrogate]** The KL-recovery criterion can pass with no diff information. On a quadratic surrogate, the top 50 features by A's coverage alone recover 0.58, against a random-set 95th percentile of 0.17 (294, 543; `scripts/stats/klbase.py`).
- **P2a-5 [Major][meas] ✓** `COV_A`/`COV_B` are defined "on the evaluation corpus" (1093, also 243), but coverage tests use statistics stores (257). The example's LOG2R values equal log2(COV_B/COV_A), so they must come from the same store.
- **P2a-6 [Major][meas] ✓** FILTER for the example row at 1142 is `unstable` only, but the row also fails `kl_contrib_lower95>=0.01`. It's undefined whether every failing reason is listed, and which floor component maps to `unstable` (1060, 1137).
- **P2a-7 [Major][meas] ✓** Short forms resolve to "the first [dictionary] listed" (894). In `match` files that makes `FEATURE_B` resolve to A's dictionary. `NEAREST_A=:2210` (1141) resolves to a diff latent, and the diff-sae header names no A dictionary.
- **P2a-8 [Major][meas]** "Dictionary ID" vs "dictionary reference": `replicates` (1075 vs 893); `fq_replicate` (462 vs 925).
- **P2a-9 [Major][meas]** Paired stores with a different corpus or sampling are "rejected" in §6.1 (191), but B.9 says "warn and record" (344, 1034).
- **P2a-10 [Major][meas]** FVF header values have no grammar (e.g. which `=` to split on), and floor names don't match INFO keys. There's no INFO key registry (1072–1082).
- **P2a-11 [Major][meas]** No escaping rule for LABEL (written by an LLM) or INFO. A tab, newline or `;` breaks parsing (1094–1095; `scripts/formats/fvf.py`).
- **P2a-12 [Major][meas]** Number formats and rounding for QUAL, QVAL and COV are unstated. The example writes `qual_cap=41` where the exact value is 41.07 (1058, 1134).
- **P2a-13 [Major][judg]** The Phase 2 base-vs-Instruct diff corpus has no chat data; Minder et al. used web+chat. A failed gate could then reflect the corpus rather than the method (353, 543).
- **P2a-14 [Major][meas]** Knockout log columns have no types. `positions` is "rule or list" in a single column (979).
- **P2a-15 [Minor]** The `same-dict` DEL KL term drops a^B, which isn't necessarily 0 on the evaluation store (288).
- **P2a-16 [Minor]** FILTER reason order and the formatting of `q>α` are unstated (1060).
- **P2a-17 [Minor]** Sidecar naming: `<file>.json` (910) vs `<file>.fvf.json` (1069, 333).
- **P2a-18 [Minor]** Flags A and P: "≥ threshold" (438–439) vs "above threshold" (1043–1044).
- **P2a-19 [Minor]** Phase 2a has no go/no-go check, yet §12 requires one in its report (539, 616–617).
- **P2a-20 [Minor][judg]** Undefined: how B(x) is computed and in which dtype; how G≈0 is guarded; whether BH uses capped or raw p; the resolution sentence at 276 is wrong for some sizes (269, 276, 281, 294, 1059).
- **P2a-21 [Minor][judg]** Knockouts: the mean-ablation definition, the random-direction magnitude and the 2a prompt panel are unspecified. Annotation sample counts, quantiles and negatives are unspecified (207–214, 304, 312).

## Phase 2b — `diff-sae`, `match`

- **P2b-1 [Major][meas]** Diff-SAE input: a difference store (187, 200) vs "two paired stores" (197, 243).
- **P2b-2 [Major][meas]** "Training refuses bf16 inputs" (200) vs the `--allow-bf16-diff` exception (187). B.6.2 doesn't carry the pass threshold or say which fields it relaxes (960).
- **P2b-3 [Major][meas]** In `match` mode the match score includes the activation correlation r, and r falls as coverage changes (r ≈ 2^(−|L|/2)). So large shifts are never matched and never tested as SHIFT (246, 249, 268).
- **P2b-4 [Major][meas]** r_ij is computed on the 500-document evaluation store, where sparse features often never fire, giving 0/0 (246, 188–189).
- **P2b-5 [Major][meas]** The BIC rule doesn't detect bimodality: two components beat one on three unimodal samples (248; `scripts/stats/gmm.py`). The equal-posterior equation can have two roots, and the fallback τ is on the cosine scale.
- **P2b-6 [Major][judg, needs-meas]** The `match` null's noise structure differs from the observed comparison's: A and B both use seed 42, and all null comparisons share A-s42 (268, 355, 362).
- **P2b-7 [Major][meas, needs-meas]** The `diff-sae` pooled-null resolution assumes every latent's null has the same shape; skewed nulls distort it (269, 276; `scripts/stats/diffsae_pool.py`).
- **P2b-8 [Major][judg, needs-meas]** The `diff-sae` null draws raw h_B − h_A directions, which are dominated by the mean shift and can include the latent's own direction. The per-patch rule is unspecified (269, 274, 282).
- **P2b-9 [Minor][judg]** A TopK diff-SAE fires k latents at every position, so "firing rate" and the minimum count lose meaning (383, 274).
- **P2b-10 [Minor]** Undefined: two-sided empirical p, deciles of which distribution, one- or two-sided lower 95%, and the minimum count for diff latents (258, 268, 269).
- **P2b-11 [Minor][meas] ✓** §9 says at least 3 replicates (416); §6.5.3 and §11 say at least 5 (268, 586). With 5 replicates, A alone costs 6×, not "3–5×".
- **P2b-12 [Minor][meas] ✓** B.11.1's `null` examples are the pre-v0.13 names and sizes (1077). §10.2 still says "random directions for diff-sae" (459).
- **P2b-13 [Minor][meas]** §13 omits the diff-sae null's compute (B_rest runs). The fp32 path totals 4× a bf16 store, not 2×. "Crosscoders use h_B − h_A directly" (188) is wrong. §12 restates the fp32 rule too narrowly (627).

## Phase 3 — truth sets and calibration

- **P3-1 [Critical][meas] ✓** A truth direction is a dense mean difference (480), but a call is a single decoder vector that must reach |cos| ≥ 0.8 (1173). If a mechanism is spread over m equal-weight features, the best possible cosine is 1/√m: 0.71 for m=2, 0.58 for m=3. Correct calls then score as false positives, and plants as misses.
- **P3-2 [Major][judg]** Nothing checks that each plant actually took effect. The SHIFT `effect` computation is undefined. SHIFT changes training frequency, but it is measured on a shared corpus (478–480, 1169).
- **P3-3 [Major][judg]** A `same-dict` DEL needs exactly zero firings in B, and the call type must agree with the truth row. So a weakened mechanism can't be recalled as a DEL (267, 1173).
- **P3-4 [Major][meas]** Don't-care regions:
  - the number of PCs is uncapped;
  - centered vs uncentered PCA gives different sets (`scripts/stats/pca.py`);
  - there's no precedence rule between expected and dont_care rows;
  - "matched non-trigger positions" is undefined (480–481, 1173).
- **P3-5 [Major][judg]** Planted-diff matching isn't one-to-one and ignores sign, so duplicates and wrong-direction SHIFTs count as correct (1172–1174).
- **P3-6 [Major][judg, needs-meas]** Observed FDR counts collateral real changes as incorrect, so it can't check BH. Add a calibration on null pairs only (A vs A, A vs a replicate, the sham) (465–468, 544, 1174).
- **P3-7 [Major][meas]** FQ v1 can't be fit on any truth set as specified: the features it adds need text models, and ground-truth features exist only in toy-v0 (463, 1186).
- **P3-8 [Major][meas]** `case.json` has no field for "the case's threshold" or the baselines. The truth-package files and bench-results have no schemas (1156, 1172–1180).
- **P3-9 [Major][meas, assumptions stated]** No estimate exists for running the bench on CPU. The `diff-sae` null alone needs 13,057 B_rest runs per pair, which is 0.04–38 days for 30 pairs under the assumptions stated (476, 593, 623).
- **P3-10 [Minor][meas]** The hierarchical bootstrap (cases, then rows) overstates the spread at 1.16×; resampling cases only gives 0.94× (467, 1174; `scripts/stats/hboot.py`).
- **P3-11 [Minor]** The gate doesn't say whether it uses point estimates or CI bounds (544). `fq_calibration`'s `<package>@<version>` is ambiguous, since package names already carry versions (469, 490, 936, 1152).
- **P3-12 [Minor]** "Regenerated exactly" (483) vs GPU non-determinism (338). FQ's pseudocount depends on corpus size, and its L2 strength is unstated (461).
- **P3-13 [Minor]** The time box can't apply to Phases 4–5, which have no estimates. The per-change bench rule starts in Phase 1, but there's no diff benchmark until Phase 3 (540, 623).

## Phase 4–5 and Appendix A

- **A-1 [contradicted]** CellGemma's parent model. The technical report §M.1.2 says "fine-tuned from a Gemma 4 instruction-tuned checkpoint", and the card's YAML `base_model` is `google/gemma-4-E4B-it`. The spec says to use `gemma-4-E4B`, not `-it` (812–814, 733). Training was continued pretraining on about 500B tokens plus SFT, not a "clean" fine-tune.
- **A-2 [contradicted][meas]** "Before the first gene token" is not just the preamble and perturbation description. The 20,256 gene tokens are non-special and match inside strings:
  - in the Panobinostat SMILES, the first gene token is at position 22;
  - in the MYC knockdown example, at position 4;
  - a prompt can hold up to about 2,000 gene tokens (825).
- **A-3 [partly]** "Unified keys and values" doesn't match `attention_k_eq_v: false`. Also `num_kv_shared_layers: 18`: layers 24–41 reuse K/V from layers 22 and 23, so B_rest(h) is not a function of h alone after layer 22 (819, 280).
- **A-4 [contradicted][meas]** The tokenizer hash excludes `post_processor`. The base model prepends `<bos>` and CellGemma doesn't, so the per-document token-ID gate rejects every document (1026, 1033). See P0-6.
- **A-5 [Major][meas]** AtP triage on KL is degenerate: the gradient is zero at the unmodified model (`scripts/methods/klgrad.py`). The triage metric is never named (509).
- **A-6 [Major]** AtP*'s saturation fix applies to attention queries and keys, with no stated analogue for SAE features. GradDrop costs L extra backward passes, not "a few" (509).
- **A-7 [Major][meas]** SPLIT/MERGE is satisfied by a single child (uncentered R² = cos²). There's no minimum child count, R² definition, search method or overlap measure (252).
- **A-8 [Major]** Per-feature criteria are missing for flags P (concept, pooling), R ("most" and "some" runs), C (SVCCA is a whole-space score) and K ("reproducible") (439–442, 504, 513, 517).
- **A-9 [Major][meas]** Excluding all-inactive sets drives ICC to about 0 for concept-selective features. With them included, ICC is 0.91 (421, 423, 1065).
- **A-10 [Major][meas]** `surface_form` is unreachable for sparse features under mean pooling (Popoviciu's bound) (420, 424).
- **A-11 [Major][meas] ✓** `within_set_p` appears only at 988 and 1065 and is never defined.
- **A-12 [Major]** The screen format lacks the top-token columns and the control marker that §10.5 requires (513 vs 982).
- **A-13 [Major][judg]** Crosscoder FVF: `test=none` still requires `null`, `qual_cap` and the other test keys, and no key names the stability criteria (1060, 1075–1080).
- **A-14 [Minor]** The crosscoder ρ uses the same 0.1/0.9 cutoffs as Minder et al.'s Δnorm but is a different statistic. The phase for the crosscoder null is Phase 3 (683) vs Phase 4 (272).
- **A-15 [Minor]** "~1B" fp32 ceiling (684): 12 GB holds about 2–3B parameters of fp32 weights. The exact screen's cost and the panel size are not given (682).
- **A-16 [Minor]** Lan et al. tested only models sharing a tokenizer, so §10.6's cross-family span alignment is untested by that source (517). SAEBench "primarily supports Pythia and Gemma", and SmolLM2 isn't excluded (415).
- **A-17 [Minor]** A transcoder needs two hooks, but `<layer>.<hook>` holds one. The pan, invariance and truth tables have no types (892, 979–988, 1160–1169).
- **A-18 [Minor]** candle-mi's `AttributionGraph` is not circuit-tracer-style, so graph construction is Brightfield's own work (317).

## Editorial and citations

- **E-1** The circuit-tracer URL now redirects (301) to `decoderesearch/circuit-tracer` (696).
- **E-2** arXiv 2602.11729 is "Cross-Architecture Model Diffing with Crosscoders"; the phrase "model 'diff' tool" isn't in it (701).
- **E-3** "Follow-up diff-SAE results" has no citation, and 2504.02922 has no diff-SAE content (700). Could not verify.
- **E-4** bf16 has about 2.4 significant digits, not 3 (187).
- **E-5** The §5 tree omits `panels/`, `invariance/`, `bench/` and `cases/` (84–107).
- **E-6** §7.3's "with a full example" doesn't resolve (333). B.10 should point to §9 (1039). §17 v0.6's `COV_RATIO_ADJ` was renamed `LOG2R_ADJ` without a changelog entry (768).
- **E-7** Example row 1122 has a single space where a tab is meant. B.1 says to ignore unknown keys, but the rule for non-`x-` keys and for column order is unstated (852, 1082, 1084).

## Verified (no action)

- SmolLM2-135M and -Instruct: Apache-2.0, not gated, Llama architecture, d_model 576, 30 layers, tied embeddings. Their tokenizers match in every hashed section.
- Gemma-2-2B: gated, 2,614,341,888 params, d_model 2304, 26 layers.
- candle-mi 0.2.3: latest release, rust-version 1.95, default features `cuda` + `transformer`. Covers Llama, Mistral, Qwen, Phi and Gemma 1/2; no Gemma 3/4; no ROCm.
- All eight arXiv IDs match their titles and authors.
- All 19 named crates exist.
- The 4070 Ti has 12 GB; the Ti Super has 16 GB.
- Gemma Scope is NPZ, CC-BY-4.0.
- The LessWrong critique exists (2026-12-07) and the quoted claims appear in it.
- The §13 arithmetic matches within rounding.

## Scripts

The review's script folder (outside the repo; see the note at the top) has a `scripts/<reviewer>/` subfolder for each reviewer, holding copies of that reviewer's scripts and inventories from the session scratchpad. They were written to run from there, so some hard-code scratchpad or spec paths and may need path edits before re-running. Run Python ones with `python3 -I`. The downloaded candle-mi source, papers and tokenizer files were not copied.
