# Plan: fix the SPEC v0.14 review findings, most foundational layer first

When the plan changes, this file changes in the same PR as the work that changed it.

Where everything else lives:
- **`CLAUDE.md`:** the decisions behind this plan, when a layer counts as finished, and the working method.
- **`docs/open-questions.md`:** the owner decisions each layer starts with, the statistics and truth-set questions (S-numbered), the agent-interface questions (U-numbered), the target-model questions (T-numbered), and the places where a later layer can reopen an earlier one.
- **`docs/reviews/spec-v0.14/REVIEW.md`:** the 122 findings. Of these, 2 are Critical, 68 Major and 32 Minor, and 20 carry no severity (facts and editorial).
- **`docs/reviews/spec-v0.14/dependency-analysis.md`:** how the findings depend on each other, which sets the order below. It also defines the N, Cy and a/b IDs. Its header maps its layer numbers to this file's.

**Target models.** Spec v0.18 (§3) says Brightfield is built for large open-weight models such as Flint and Ripple-65B Preview: mixture-of-experts models, mixed attention, long contexts, quantized releases, and models built largely by automated AI research. Running weights that don't fit on one GPU isn't specified yet (§5.2). From L3 on, each layer checks its rules against these models; the layers where this adds work (L3, L4, L6, L7 and L12) have a **Target models** line. Development and tests still run on small models, and L12 adds tiny mixture-of-experts models to `planted-v1`.

**Before L3: `goodhart-gate`** (owner, 2026-12-11). It is a gate between an optimizer and its held-out evaluations (`SPEC.md` §5.5). It comes in two pull requests, its contract and then its code, and L3 starts after both. Its contract, rules and open questions (GQ-numbered) are in `crates/goodhart-gate/SPEC.md`, not in this plan, so that it can move to its own repository.
- **Its first end-to-end test, after the code** (owner, 2026-12-11): CLM's own fine-tuning loop (github.com/Contrastive-LM/CLM, `docs/FINETUNING.md`), run through the gate, with `evaluation/bon_eval.py` as the scorer. CLM's encoder is Qwen3-8B, whose weights alone are about 16 GB at bf16, so the test needs a cloud GPU or a quantized encoder; whether CLM runs with one isn't checked. Whether the test produces useful cases is unknown. L3 doesn't wait for it; that was chosen with the code, not by the owner.

## Phase 0 layers

### L0 — Setup (closes no findings)
- **Records.** SPEC.md v0.14 is committed unchanged, and REVIEW.md with only its notes on where the spec and the review's scripts are rewritten for the repo. Then SPEC v0.15, which adds a §5.4 row for the Python conformance reference.
- **Docs.** CLAUDE.md, this plan, `docs/open-questions.md`, and the dependency analysis as a record.
- **Workspace.** `crates/brightfield-cli` (`src/main.rs` moved there) and an empty `crates/brightfield-formats`.
- **Quality Gate.** A step that checks `brightfield-formats`' dependency tree against a list of crate names, which the workflow comment gives.
- **Not yet.** What later layers need arrives with the first layer that gives it content:
  - `xtask`, `formats/testdata/`, `scripts/conformance/`, `scripts/README.md` and their CI steps, in L1 (which needed vectors for its own rules);
  - `formats/schemas/`, in L3.

### L1 — Meta: conformance, versioning, traceability, plan rules
- **Findings:**
  - P0-15: computed-value vectors, and whether the spec text or the vector wins. (N1, who computes the vectors, is decided.)
  - N2: rule IDs, plus `xtask trace`, which fails when a rule has no vector or a vector names no rule.
  - P0-14: the MINOR rule vs "any 0.x change may break"; a table of per-format versions; a hash-scheme version, recorded in every manifest; the ID strings record it from L5. (N3 is decided: IDs may change before 1.0.)
  - P2a-1, P2a-19: two statistics review checkpoints, before Phase 2a and before Phase 2b, and a Phase 2a go/no-go.
  - P3-13: the time box and the bench rule.
- **Contradictions where one side is out of date.** The rules these fixes change get their IDs and vectors in the layers that own them, which list them:
  - P2b-11: 3 vs 5 replicates, and the cost multiplier.
  - P2b-12: the `null` examples, and the §10.2 wording.
  - P2a-5: coverage statistics come from the statistics stores.
  - P0-20, P2a-18, A-14 (the phase of the crosscoder null), A-15, E-1…E-6.
  - Appendix A facts A-1…A-3, each referenced to its source.
- **Referents:**
  - `cargo xtask check`, with tests of its own (`cargo test -p xtask`):
    - `trace`: every rule has a vector or an entry in `formats/pending.json`; every vector and rule reference names a defined rule; and every code span in a rule's namespace names a rule or an operation;
    - `lint-claims`: one table of defaults in the spec, checked against the mentions its patterns find; and the old wording of sentences that a review finding or the owner retired, if it comes back (a rewording isn't caught);
    - `claude-md`: CLAUDE.md's copy of §12;
    - `versions`: spec, formats, crate and FVF versions;
    - `layout`: the first directory of each code span that starts with a path is in the §5 tree (E-5).
  - The conformance harness, which L1 needs for B.2's rules: `version.check` vectors, run by `brightfield-formats`' tests and by `scripts/conformance/check.py`, and invalid vector files that both must reject.

### L2 — Atoms: encodings, grammars, names
- **Findings:** P0-2 with N5 (canonical JSON, and numbers it can't represent exactly; also what §B.5's `integer` admits, and how vector files carry numbers), P0-10, P0-17, P0-16, P0-9, N6 with C-4's hook semantics (what each hook name means), P1-4, P0-13a, P3-11a, A-17a.
- **Referents:**
  - Canonical-bytes vectors: RFC 8785's published cases, plus `1e-7`, `é`, `-0` and 2^53+1.
  - Grammar vectors: string → valid or invalid, with the parsed fields.
- **Code:** canonical JSON and the grammar parsers, in `brightfield-formats` and again in `scripts/conformance/check.py`.

### L3 — Schemas of the content that gets hashed
- **Findings:** P0-1, P1-6a, P0-5, P1-7, P0-4a, N4, N14, P1-2a, P1-3a, P0-6a with N8, and I-6.
- **A rule L1 changed:** §7.2's `hash12` covered the encoder and normalization settings (P0-20). It gets its ID and vectors here, and the format loses its normalization settings (P1-6a).
- **From L2:** Matryoshka's prefix sizes are recorded in the manifest, outside the hashed `encoder` (P0-9). A hashed setting whose value is an array is stored as a tensor, not in JSON, and the schemas say which settings are f32 (N5). JSON Schema's `integer` accepts `1.0`, which rule `json.integer` rejects (the 2020-12 text, and the vectors `cargo xtask schemas` lists for the `jsonschema` crate), so the validator decides (§B.13). No hashed object holds an f32 value after L3 (rules `dict.encoder` and `synth.config`).
- **Target models:** §B.4.4 defines hooks for layers that apply attention and then an MLP. It doesn't say whether a mixture-of-experts layer, with a router and several experts, is one, and no hook names one expert's output or the router's choices (question T1). The hook rules are L2's text, so they change through L2's version bump inside this layer's PR. Whether the schemas need a dtype name for NVFP4 depends on question T3. Both were decided at L3's start (`docs/open-questions.md`): T1 by rule `hook.moe-block`, and T3's part by adding no dtype name, which moves T3 to L6.
- **Questions:** T1, and T3's effect on dtype names (both decided, above).
- **Referents:**
  - JSON Schemas, with valid and invalid instances.
  - Equivalence vectors: the same dictionary written differently gives the same hash.
  - Distinction vectors: changing any one setting gives a different hash.
  - A proptest over the schema fields.

### L4 — Hash rules
- **Findings:** P0-3, P0-4b, P0-7, P0-8, P0-6b, P0-12a with N10, P3-12a with N9.
- **Target models:** P0-7's local weights hash is timed on a model directory of about 80 GB (Flint's 39.8B parameters at bf16) before its rule is fixed.
  - Timed 2026-12-12 on the M4 Pro's internal SSD: 16 files of 4.975 GB of pseudo-random bytes plus `config.json` and the index, 79.6 GB, read with the page cache off (`F_NOCACHE`), with sha2 0.11. One SHA-256 over every file's bytes, v0.14's rule, took 28.0 s and 28.2 s, the rate of one core's SHA-256 in memory (2.7–2.8 GB/s). A SHA-256 per file took 15.5 s on 12 threads and 15.7 s on 4, and reading the files without hashing took 14.8 s on 4 threads. So the rule hashes each file on its own (`hash.file-set`). Not measured: other disks, cloud storage, and a directory of one large file, which this split can't hash in parallel. The timing program isn't kept.
- **Referents:**
  - Computed-value vectors over:
    - fixture directory trees containing a `.DS_Store`, a nested directory, a symlink, an NFD file name and a pretty-printed `generator.json`;
    - `tokenizer.json` fixtures;
    - tiny dictionaries.
  - "Must not match" vectors: one for each divergent reading in the review's `weights_hash.py`, `tokenizer_hash.py` and `local_hash.py`. These scripts are not in the repo; the owner has them. L4 made them a test, `crates/brightfield-formats/tests/readings.rs`.

### L5 — Composed identifiers and references
- **Findings:**
  - Assembling model references, `dict_id` and feature IDs.
  - P2a-8.
  - P2a-7a: the short-form rule, stated abstractly. B.11 binds it to FVF fields in L10 (P2a-7b), which resolves Cy1.
  - P0-18, P0-19.
  - N3's second half: the ID strings record the hash-scheme version (decision 5). L1 records it only in manifests.
- **Referents:**
  - ID vectors: components → string → parsed back.
  - Short-form resolution vectors.
  - An `xtask` check that SPEC.md's example model references, dictionary IDs and dictionary references are computed from fixtures.

### L6 — Manifest, provenance, comparability, corpus/document/position semantics
- **Findings:** P2a-17, P1-9 with N7, P1-19, P1-10a, P1-13a, N8 applied, P0-13b, P2a-9, A-4, P0-11 (bench kinds stay provisional until L12), P0-12b, P1-21, C-7's secrets policy, and what a reader does with a `hash_scheme` it doesn't implement, in a manifest or in an ID's scheme part (decided with P2a-9). The `--shared-prefix` boundary that L1 changed in §6.5.1 (after A-2's measurement) gets its vectors here, with the per-document gate.
- **Target models:** P1-9 and N7 are decided for contexts of up to 1,048,576 tokens (Ripple-65B Preview's card).
- **Referents:**
  - Manifest JSON Schemas.
  - Comparability vectors: (key A, key B, operation) → accept, warn or refuse.
  - Per-document gate vectors.
  - The secrets-redaction test from Phase 0's acceptance criteria.
- **Open items:** I-14, I-15, I-16.
- **From L3:** manifests get schemas in `formats/schemas/`, and §B.13's sentence about that folder names them.
- **Questions:** U2, T2, T3.

### L7 — Phase 0 remainder: core, model wrapper, candle-mi facts
- **Spec first:**
  - Rewrite the Phase 0 checklist with C-1…C-9, I-3 and I-4, including C-4's Brightfield-owned TransformerLens name map. For C-4 and C-7, L7 closes the candle-mi facts. L2 wrote C-4's hook rules, which get their referents here (I-9); L6 closes C-7's spec rules.
  - Give P1-11's "within tolerance" a number, from logits on Metal, CUDA and CPU measured on inputs other than the reference fixtures it judges (S23).
  - Settle I-9, and give §B.4.4's five model hook rules the referents it chooses.
  - **Target models:** the candle-mi checklist adds mixture-of-experts layers, mixed sliding-window and full attention, and weights larger than one GPU. What candle-mi lacks is noted for upstreaming (§12).
- **Then code:**
  - `brightfield-core`: config, errors, provenance capture with secret redaction.
  - `brightfield-model`: wraps candle-mi, with `default-features = false`.
  - Each C-item becomes a test or a benchmark in `docs/backend-benchmarks.md`.
  - Reference fixtures are cross-checked against candle-transformers.
  - Repeatability is measured on each backend (SPEC §7.4). The result can reopen N9, decided in L4 (open questions, Expected revisits).
- **Where things run:** Metal and CPU items on the Apple M4 Pro, the primary development machine (SPEC v0.20, §5.2); CUDA items on the 4070 Ti machine; the Quality Gate on GitHub's ubuntu-24.04 runner. Phase 0 also measures how much of the M4 Pro's unified memory its GPU may use.
- **Reopening:** if a runtime fact contradicts an L2 or L3 decision (for example, hook tensors or normalization), that layer is reopened.
- **Ends with** the Phase 0 go/no-go and milestone report.

## Later layers (planned in detail when reached)

- **L8 — Containers, FVF syntax, metric definitions** (start of Phase 1).
  - Findings: P1-13b, P1-14, P1-15, P1-18, P2b-1, P2b-2, P1-5, P2a-14, P2a-10a, P2a-11, P2a-12, P2a-16, P2a-6a, E-7, A-13, P1-10b, P2a-13, and whether FVF's `##fvf_version` and its sidecar's `format_version` must agree.
  - Rules L1 changed, which get their IDs and vectors here: where `COV_A` and `COV_B` come from (P2a-5), and the `null` examples (P2b-12).
  - From L2: `hook.synthetic`'s vectors, with the store format's schema; I-10, I-11 and I-13.
  - From L3: I-17.
  - Referents:
    - fixture stores and maps;
    - FVF round trips with hostile LABEL and INFO text;
    - golden FVF bytes;
    - a hand-computed loss-recovered value;
    - a check that the corpora are disjoint.
- **L9 — Phase 1 measurement.**
  - Findings: P1-2b, P1-3b, P1-1, P1-17, P1-16, P1-20, P1-8, P1-12, P1-11's "sensible" loss recovered and "low" dead-feature fraction (its "within tolerance" is L7's), and I-7.
  - For P1-2b: generator samplers specified bit by bit, golden samples, and ChaCha8 keystream vectors.
  - For P1-8: a matched-L0 sweep.
  - `brightfield-kernels` first: K1 decided at the start, then Phase 1's base versions and the tests that grade their candle versions against them (SPEC §5.2), with K1's numbers pre-registered.
  - Questions: S22 (for `toy-v0`), S23, K1, H4, H6.
  - Before any run, a pre-registration file is committed, with its hash.
  - Then review checkpoint 1 (before Phase 2a).
- **L10 — Phase 2a statistics.**
  - Findings: P2a-2, P2a-3, P2a-4, P2a-15, P2a-20, P2a-21, P2a-10b, P2a-7b. P1-6b's question was removed at L3 by P1-6a's decision: a dictionary holds no input normalization.
  - A rule L1 changed, which gets its ID and vectors here: flag `A` uses ≥ (P2a-18).
  - §B.11.3's examples use short forms, which FVF 0.11 doesn't allow (L5's review, G6). P2a-7b's bindings make them valid, or the examples change.
  - Questions: S1–S3, S23, U3, U4.
  - Then review checkpoint 2 (before Phase 2b).
- **L11 — Phase 2b statistics.**
  - Findings: P2b-3…P2b-10, P2b-13, P2a-6b, I-1, I-5, and P1-11's note that the Phase 2b gate passes on a single `PASS` variant.
  - Rules L1 changed, which get their IDs and vectors here: `match` needs at least 5 seed replicates of A (P2b-11), and §10.2's `diff-sae` null (P2b-12).
  - Questions: S5–S8, S21, S23.
- **L12 — Truth sets (Phase 3).**
  - Findings: P3-1 first (question S9), then P3-2…P3-6, P3-8…P3-10, P3-11b and P3-12b.
  - Target models: `planted-v1` includes tiny mixture-of-experts models. Whether recall and precision on planted diffs (§B.12.2) are reported per architecture class (dense or mixture-of-experts), and how §11's Phase 3 gate pools the classes, is decided here.
  - Open items: N12, N13, I-8, I-12.
  - Questions: S4, S9–S14, S22 (for `planted-v1`), S23, U3 (its detection rates), H1, H2, H3, H5.
  - The Phase 3 check that L12 defines (its bars with α's value, `planted-v1`'s cases and don't-care rule, the modes and the variant types each can call, the rule for estimates) is the owner's alone to change after Phase 3's first run (SPEC v0.23, §11).
  - Then review checkpoint 3 (before core formats 1.0 and Phase 4), once Phase 3's go/no-go has passed in full.
- **L13 — Extensions (Phase 4–5).**
  - Findings: A-5…A-12, A-16, A-17b, A-18, P3-7, I-2, and P1-11's "reproduce published activation behavior".
  - A rule L1 changed, which gets its ID and vectors here: flag `P` uses ≥ (P2a-18).
  - Questions: S15–S20, S23, U1, U4 (the agent interface's part).

## Found after the review

L1's inventory of values the spec states in more than one place found I-1 to I-6, L1's fresh review found I-7 and I-8, L2's fresh review found I-9 to I-13, and the fresh review of the agent-interface note found I-14. No review finding names them. Each is fixed by the layer shown.

| ID | Disagreement | Layer |
|---|---|---|
| I-1 | §10.4 assigns a narrow feature's parent "above the threshold", where §6.5.2 uses `≥ τ`; and §10.4's threshold is on the cosine scale, `τ` on the match-score scale | L11 |
| I-2 | §15 sizes CellGemma's cloud GPU at ~16 GB (bf16) and twice that for fp32; Appendix A asks for at least 24 GB and 40 GB | L13 |
| I-3 | §5.2's Phase 0 benchmark trains one SAE step; §11's Phase 0 list trains TopK and BatchTopK steps | L7 |
| I-4 | §10.5 checks the differentiable forward pass before Phase 4 starts; §11 lists it as Phase 4 work (C-5 moves it to Phase 0) | L7 |
| I-5 | Diff-SAEs need "at least" two seeds (§6.2, §B.11.1) or exactly two (§9, §11, the CLI walkthrough) | L11 |
| I-6 | §B.6.3 says the weights hash is computed over exactly the listed tensors; §B.4.2 also hashes the encoder and normalization settings | L3 |
| I-7 | §8's knockout example reads `prompts/panel.jsonl`; the §5 tree keeps prompt panels in `panels/` | L9 |
| I-8 | §8's bench example writes to `bench/results`, inside the directory of truth-set packages; §11 checks results into `docs/bench/` | L12 |
| I-9 | §B.13 counts a vector only when `brightfield-formats` and the Python reference both compute it, and gives `brightfield-formats` no dependency on models or GPUs. How §B.4.4's five model hook rules get referents is open. Rule `hook.moe-block` reads two ways: if the tokens each expert is given count as a different tensor from the router's, every routed block is unsupported | L7 |
| I-10 | §B.6.1's `features.parquet` stores `index` as u32; §B.4 allows a width up to 2^53 − 1 | L8 |
| I-11 | §6.5.4 patches residual-stream hooks or the tensors components add to the residual stream; `mlp_in`, the MLP's input after its norm (§B.4.4), is neither | L8 |
| I-12 | §5, §8 and §11 name the toy package's directory `bench/toy-v0`; §B.12.1 names a package's directory `planted-v1.bench/` | L12 |
| I-13 | §B.6.2 names store tensors `L<layer>.<hook>` without saying the layer is written as a §B.4 number | L8 |
| I-14 | §7.6 warns when compared outputs differ in quantization; §13 says quantized results are never mixed with unquantized ones; §B.9 says outputs with different quantization are not merged into one aggregate without being marked | L6 |
| I-15 | P1-6a's decision makes `decoder_unit_norm` false when constants are folded into a dictionary's tensors; §B.6.3's manifest lists `decoder_unit_norm` as a bool without saying so | L6 |
| I-16 | A dictionary's `dict_id` holds its `arch` (§B.4.2), and so does its `encoder` (§B.6.3); no rule says the two agree. §B.6.3 says the manifest has no top-level `arch` key, but not what a reader does with one, or whether P0-1's decision, "`arch` lives only inside `encoder`", also rules out an `arch` key elsewhere in the manifest | L6 |
| I-17 | §B.6.1's `examples.parquet` has a `token_pos` column with no definition; rule `store.token-pos` covers activation stores only | L8 |

## Verification (each layer)

- **The Quality Gate:**
  - `cargo fmt --all --check`
  - the `brightfield-formats` dependency-tree step
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo build --workspace --all-targets --locked`
  - `cargo test --workspace --locked`
- **From L1:**
  - `cargo xtask check`.
  - `cargo test -p brightfield-formats` runs every vector and rejects every file in `formats/invalid-vectors/`.
  - `python3 -I scripts/conformance/check.py formats/testdata` recomputes every vector and fails on any mismatch; with `--invalid formats/invalid-vectors` it must reject every file there.
- **Changed rules:** a grep for every phrasing of each changed rule, requiring zero hits.
- **Readings:** the list of readings and separating vectors that CLAUDE.md's done criteria ask of each added or changed rule.
- **Fresh review:** one fresh-reviewer pass over the layer's diff, with its two numbers in the PR.
