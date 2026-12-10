<!-- Record, not maintained: the dependency analysis of the v0.14 review's findings, written by a
planning agent on 2026-12-09. Committed with two kinds of edit: each local path of a review script
became its path in the review's script folder, followed by "(the review's script folder, outside
the repo)"; and a closing list of local file paths, with its heading, was removed.
docs/plan-spec-fixes.md is built on it; its N and Cy IDs are defined here. SPEC line numbers
refer to v0.14. "REVIEW l.N" refers to REVIEW.md before its repo-path note was added (one
line earlier than in the committed copy). Its L0–L5 are the plan's L1–L6, its facts track F is
part of the plan's L7, and its L6–L11 are the plan's L8–L13. -->

# Dependency analysis of the 122 SPEC v0.14 review findings

**Notation**
- `X ← A, B` means A and B must be settled before X can be fixed correctly.
- Numbers in parentheses are SPEC.md line numbers that back the edge. `judgment` marks an edge that is my inference, not something I can point to in the text.
- `a`/`b` marks a finding split in two because its halves belong to different layers.
- N1–N14 are decisions that no finding captures. They are defined first because the layers cite them.

**Order:** L0, then L1 through L11. The facts track F runs in parallel during Phase 0. L0–L5 can all be pinned on paper in Phase 0, but only if about 20 items filed under later phases are pulled forward (see the table after L11).

## Decisions no finding captures (N1–N14)
- **N1** Who computes the expected values in test vectors. If `brightfield-formats` produces them, the vectors just freeze the code (REVIEW l.48). A Python reference would need a new §5.4 row (165).
- **N2** Rule-to-vector traceability. B.13 (1188–1192) never links a rule to a vector, so your test for "finished" can't be checked by a script.
- **N3** Hash-scheme version. IDs carry no scheme marker (881) yet are promised stable (664). Every hash fix before 1.0 re-mints IDs.
- **N4** Absent or default keys in hashed JSON: omit them or write them out. If written out, a MINOR "additive" field (857) changes every new hash (887) and every `config_hash` (995). `judgment`
- **N5** Numbers in hashed JSON. RFC 8785 numbers are IEEE doubles, so u64 seeds above 2^53 and constants that start as f32 (the BatchTopK threshold θ, normalization scales) need a rule. The alternative is to store numeric settings as tensors, which are hashed as raw bytes. `judgment`
- **N6** Hook semantics stated normatively in Appendix B. Hook names are part of every feature ID (892), but what they mean exists only in §5.1's "verify" table (115–122).
- **N7** The document unit when long texts are chunked: is a chunk a "document" for bootstraps (256) and for paired joins (191)? `judgment`
- **N8** Where `token_pos` starts, and special tokens. Is BOS position 0? Does the per-document gate (1033) compare token IDs with or without the tokens the post-processor adds?
- **N9** Identity of the planted tiny models: the local hash of the shipped weights (1157) or the recipe (483)? And what is their `model_repo` (1022)?
- **N10** How directory inputs (stores, corpora) are hashed for `inputs` (998) and `corpus.hash` (1027). Manifests contain `created` (905), so hashing the whole directory never reproduces.
- **N11** SmolLM2 has no pair of models with no change between them. The first real null calibration for `same-dict` and `diff-sae` is therefore the Phase 3 sham (479), which comes after the Phase 2 gate (543) has already been run on those modes.
- **N12** The P/K/R/C flag criteria (A-8) arrive in Phase 4, after `.bfmap` freezes at core 1.0 (592) under the rule that a field may not change meaning within a MAJOR version (859).
- **N13** The unit of a call: one feature per FVF row (1090), or a set of features if P3-1 is fixed with subspace truths.
- **N14** The weights hash includes the dtype (887), so re-saving a dictionary from F32 to BF16 gives it a new ID. Confirm this is intended. `judgment`

## L0 Meta: conformance, versioning, process (all on paper)
- **P0-15** ← N1, N2. Defines what "pinned" means for L1–L6. Today's vectors are valid/invalid only (1190).
- **P0-14** ← N3, N4. Must come before any hash fix, because fixes re-mint IDs (857–860, 664). The per-format version table also fixes FVF still being 0.6 (1104, 1196).
- **P2a-1** ← owner. Phase 2a already runs the §6.5.3 statistics (574), so the statistics review has to move ahead of 2a (579).
- **P2a-19** ← P2a-1. Adds a Phase 2a go/no-go (539 vs 616).
- **P3-13** ← nothing. Plan rules (540, 623); a free-standing leaf.
- **Referent:** B.13 rewritten as input→expected-value vectors, plus a traceability script (N2) that fails CI when a MUST has no vector. Consistency findings (P1-1, P2b-11, P2a-9, P2a-17, P2a-18, P0-20, A-14) get one defaults table plus a lint that flags any other mention that differs. The review's `scripts/consistency/kw.py` (the review's script folder, outside the repo) is a starting point.
- **Owner decides:** N1 (which may mean adding a §5.4 row), whether the text or the vector wins when they disagree, N3, N4, where the statistics checkpoint goes.

## F Facts track: run in Phase 0, each feeds a specific layer
- **C-1** → L2: the normalization enum must cover SAELens modes, and the `b_dec` handling. Also fixes the checklist wording (555).
- **C-4** → L1 (N6).
- **C-7** → L5: secrets policy (337) and the Phase 0 secrets test (561).
- **C-2** → L8, L9, L10: the cost of each `B_rest` call (279, 313).
- **C-3** → the Phase 0 benchmark (134, 558).
- **C-5** → L10 (483). Move the check from Phase 4 (600) to Phase 0.
- **C-6** → L10, L11 (486, 559).
- **C-8** → L7: P1-8, because the trainer is Brightfield's own work (695).
- **C-9** → L0: CI and dev hardware (627).
- **Referent:** one test or script per item, recorded in `docs/backend-benchmarks.md`. For C-1, compare encoded activations against SAELens fixtures; the §5.4 reference-fixture row (157) already covers that script.
- **Needs data:** all nine need Phase 0 runs. The reviewers read candle-mi source and ran nothing.
- **Owner decides:** keep InterpBench with a custom backend, or drop it (C-6); allow or block the HF token stored on disk (C-7); whether a Mac is a supported dev target (C-9).

## L1 Atoms: encodings, grammars, names (all on paper)
- **P0-2** ← P0-15, N5. Every JSON hash depends on it (887, 1026).
- **P0-10, P0-17, P0-16** ← nothing (883, 884, 892; 866 vs 876).
- **P0-9** ← owner. Comes before P0-1 (the encoder must name the inner activation) and P0-4 (which tensors each arch has) (882, 198).
- **C-4 / N6** ← C-4 facts. Hook names appear in feature IDs (892), in `comparability.hooks` (1023) and in SAELens export (564).
- **P1-4** ← P0-17, owner naming. A feature ID needs `<layer>.<hook>` (892), and so do store tensor names (957).
- **P0-13a** (`case_id` grammar) ← nothing. The case ID becomes `model_short` (878).
- **P3-11a** (`<package>@<version>` grammar) ← nothing (936, 490).
- **A-17a** (a transcoder ID form with two hooks) ← owner. Must be reserved before core 1.0 (592), or adding it later is a MAJOR bump.
- **Referent:** canonical-bytes vectors (JSON value → hex), including RFC 8785's published cases plus `1e-7`, `é`, `-0` and 2^53+1. Grammar vectors (string → valid/invalid plus parsed fields, e.g. `16384` and `s042` invalid).
- **Owner decides:** RFC 8785 or a custom rule; N5; "if and only if" for the width suffix; decimal forms; whether matryoshka is an arch or a training scheme; whether `mlp_in` means the pre-norm or post-norm tensor; names for synthetic layer and hook; reserving the transcoder form.

## L2 Schemas of content that gets hashed (all on paper)
- **P1-7** ← P0-9, N5, owner. θ lives in `encoder` (973), so it is hashed. How θ is estimated decides when a dictionary's ID becomes final. `judgment`
- **P1-6a** (normalization methods and constants for the trainer) ← C-1, owner. `input_normalization` is hashed (887, 974).
- **P0-5** ← C-1, encoder key names (973).
- **P0-1** ← P0-2, P0-9, P1-7, P1-6a, P0-5, C-1, N4, N5 (887, 973–974). The Phase 0 acceptance criteria require it (561).
- **P0-4a** (which tensors are required, whether extras are allowed) ← P0-9, P1-7 (tensor or JSON?), A-17a, N14 (968).
- **P1-2a / P1-3a** (`generator.json` schema: per-feature sparsity, seed type) ← owner, N5. The schema is hashed into the synthetic `rev7` (878, 1183–1184).
- **P0-6a** (which tokenizer sections; what to do when there is no `tokenizer.json`) ← owner, N8 (1026).
- **Referent:** JSON Schemas with valid and invalid instances. Equivalence vectors (the same dictionary with its JSON spelled differently → same hash). Distinction vectors (`b_dec` subtraction on or off, each normalization mode, a change in θ → a different hash). Together these make the line-561 criterion concrete; add a proptest over every schema field.
- **Owner decides:** encoder key names and enum values; θ's shape and where it lives; whether extra tensors are rejected or hashed; per-feature sparsity; whether `post_processor` is in the tokenizer hash; N14.

## L3 Hash rules (all on paper)
- **P0-3** ← P0-2, P0-1 (887).
- **P0-4b** (element order) ← P0-4a. Safetensors stores tensors row-major, so this is an implementer task. `judgment`
- **P0-7** ← owner choice of which files define a model's identity (877). Recursion, symlinks and Unicode normalization can be left to the implementer.
- **P0-8** ← P0-7 (878 reuses it), the L2 generator schema, and P0-2 if `generator.json` is canonicalized. `judgment`
- **P0-6b** (how sections combine, null sections) ← P0-2, P0-6a.
- **P0-12a** (hashing directory inputs, `config_hash`) ← P0-7, P0-2, N4, N10 (995, 998). Reusing P0-7's rule is `judgment`.
- **P3-12a / N9** ← P0-7, C-5 (483 vs 338).
- **Referent:** computed-value vectors. Fixture trees (with `.DS_Store`, a nested directory, a symlink, an NFD filename, a pretty-printed `generator.json`) → full SHA-256 and `rev7`. `tokenizer.json` fixtures → `tokenizer_hash`. Tiny dictionaries → `hash12`. Two independent implementations must agree. Each reading enumerated by the review's scripts becomes a "must not match" vector:
  - `scripts/formats/weights_hash.py` (the review's script folder, outside the repo)
  - `scripts/formats/tokenizer_hash.py` (the review's script folder, outside the repo)
  - `scripts/formats/local_hash.py` (the review's script folder, outside the repo)
- **Owner decides:** the file set for local identity; whether the synthetic `rev7` hashes raw bytes with an allowlist or canonical content; N9; N10.

## L4 Composed identifiers and references (all on paper)
- Assembling `dict_id`, model reference and feature ID ← L1, L3 (876–892).
- **P2a-8** ← L4 grammar, plus a rule that references across files use dictionary references (893 vs 1075; 462 vs 925).
- **P2a-7a** ← an abstract rule only. Binding a short form to a specific column needs the FVF header keys (cycle Cy1).
- **P0-18** ← the validator's scope under P0-15 (885). `judgment`
- **P0-19, P0-20** ← L3 vectors: the spec's examples should be computed values (330, 890, 1106; 328, 322). `judgment`
- **Referent:** ID vectors (components → string, then parse back); short-form resolution vectors (header, column, `:i` → full ID); `scripts/formats/ids.py` (the review's script folder, outside the repo) re-run against every example in the spec.

## L5 Manifest, provenance, comparability, and corpus/document/position semantics (all on paper)
- **P2a-17** ← nothing (910 vs 1069).
- **P1-9** ← owner, N7. Evaluation stores need whole documents (188), and chunking decides the bootstrap unit (256, `judgment`).
- **P1-19** ← owner. Skipping BOS is a `sampling` rule (193), and `sampling` is part of the comparability key (1027).
- **P1-10a** (how a corpus is identified) ← owner (1027).
- **P1-13a** (what `doc_id` is) ← P1-9, P1-10a. It is the join key (191), the bootstrap unit (256), and appears in examples (942) and pseudo-documents (1184).
- **P0-13b** ← P1-9, P1-19, P1-10a, P1-13a, N9, N10 (1022–1027).
- **P2a-9** ← P0-13b, owner (191 vs 1034).
- **A-4** ← P0-6, P1-19, N8, and A-1 (which model is A; `judgment`) (1033).
- **P0-11** ← the format list (902) and P2b-1 (907, 976). The `kind` values for bench outputs need P3-8.
- **P0-12b** (field types) ← L3, P1-21, C-7.
- **P1-21** ← typed slots from P0-12b (192, 222, 224, 247).
- **Referent:** manifest JSON Schemas. Comparability decision-table vectors ((key A, key B, operation) → accept/warn/refuse). Per-document gate vectors (two tokenizers plus a text → pass/fail and aligned positions). The secrets-redaction test (561).
- **Owner decides:** `kind` values; the alias field name; reject vs warn on corpus mismatch; maximum length and chunking; the BOS default; how corpora are identified; N8; C-7.

## L6 Container formats, FVF syntax, metric definitions (on paper, except where noted)
- **P1-13b** (column types, shard naming, shuffle seed) ← L5 (952–959).
- **P1-14** ← L4, P1-9 (context window; `judgment`) (925–946).
- **P1-15** ← P1-14, owner (207, 214).
- **P1-18** ← owner (564 vs 925).
- **P2b-1** ← owner. Decides the `.bfdict` comparability shape (976, 907).
- **P2b-2** ← owner (960, 200).
- **P1-5** ← P1-9, P1-10 (evaluation corpus), P1-6a, P1-19 (`judgment`), owner choice of zero- or mean-ablation baseline. Must be nullable for diff-SAEs, crosscoders and synthetic dictionaries (976, 411).
- **P2a-14** ← L4, P2a-21 (definition of the mean), the positions grammar (308) (979).
- **FVF syntax** ← P0-14 only:
  - P2a-10a: grammar (e.g. which `=` to split on).
  - P2a-11: escaping.
  - P2a-12: number text and rounding; the number form from P0-2 could be reused (`judgment`).
  - P2a-16: order of FILTER reasons and the `q>α` form.
  - P2a-6a: whether every failing reason is listed.
  - E-7: unknown header keys, column order.
  - A-13: which keys are required when `test=none`.
- **P1-10b** (which corpora) and **P2a-13** ← owner, license facts (353–372, 942, 1011).
- **Referent:** tiny fixture stores and maps with expected parsed values. FVF round-trip vectors with hostile LABEL/INFO text (tab, newline, `;`, `=`). Golden FVF bytes for a fixed set of rows. A hand-computed loss-recovered vector. A corpus disjointness script (no `doc_id` shared across training, heldout, stats and eval corpora).
- **Needs data:** P2a-13 (whether chat data changes the Phase 2 result) needs Phase 2a runs on two corpora.

## L7 Phase 1 measurement
- **P1-2b** (samplers) ← the L2 generator schema; owner decides to specify by algorithm, not by crate (1186 vs 848). `rand_core`'s `seed_from_u64` expansion is crate behavior. `judgment`
- **P1-3b** ← owner (542).
- **P1-1** ← P1-3b, owner (567 vs 1172). The same 0.9 sets FQ's "real" label (461), so it reaches P3-7.
- **P1-17** ← P1-1.
- **P1-16** ← owner. Feeds B.12.2's baselines (1177) and P3-8.
- **P1-20** ← owner (199). Feeds P2b-3 and the FQ v0 input (462).
- **P1-8** ← C-8, P1-5, P1-7, P0-9.
- **P1-12** ← P1-5 and P1-6b (both via the validity drop, 242), P2a-18.
- **P1-11** ← P1-5, P1-12, C-3.
- **Referent:** generator known-answer vectors ((`generator.json`, seed) → the first N samples and the SHA-256 of the whole stream) from two implementations, plus ChaCha8 keystream test vectors. A pre-registration file (configs, minimum frequency, thresholds) committed with its hash before any run. Matching vectors (similarity matrix → assignment and recall).
- **Needs data:**
  - P1-8: a Phase 1 L0 sweep on SmolLM2.
  - P1-12 (dense, positional, unigram): Phase 1 SmolLM2 distributions.
  - P1-12 (validity drop): Phase 2a, better Phase 3 planted pairs.
  - P1-11 "within tolerance": Phase 0 measured CPU vs CUDA logits.
  - P1-11 "sensible" loss recovered: Phase 1.

## L8 Phase 2a statistics (`same-dict`, KL recovery) and their FVF vocabulary
- **P1-6b** ← P1-6a, owner (306, 282–292).
- **P2a-5** ← owner (1093 vs 257).
- **P2a-3** ← owner (275).
- **P2a-2** ← P2a-3 (the correction is recomputed inside each replicate, 267), P1-9/N7, P1-13a, P2a-20, N11 (258, 263).
- **P2a-15** ← P1-6b (288).
- **P2a-4** ← P2a-15, P1-6b, owner choice of baseline. Comes before the Phase 2 gate wording and P1-11 (294, 543).
- **P2a-20** ← owner (whether BH uses capped or raw p), the null sizes (276).
- **P2a-21** ← P1-10, P1-6, P1-21.
- **Vocabulary:** P2a-10b (INFO key registry), P2a-18, P2a-7b (binding short forms for `same-dict`).
- **Referent, in three kinds:**
  - Computed-value vectors (a tiny paired store → log2 ratio, correction, SE under a fixed bootstrap seed, BH q-values checked against R's `p.adjust`, the FILTER string).
  - Calibration simulations with a stated pass bound. Extend `scripts/stats/samedict_null_floor.py` (the review's script folder, outside the repo), `misc.py` and `klbase.py` in the same folder.
  - Named measurements.
- **Needs data:**
  - P2a-2 magnitude: firing and overdispersion from Phase 2a SmolLM2 statistics stores. True calibration only from the Phase 3 sham (N11).
  - P2a-3: the fraction of features that shift (Phase 2a).
  - P2a-4: the coverage-only baseline on SmolLM2 (Phase 2a).

## L9 Phase 2b statistics (`match`, `diff-sae`) and their FVF vocabulary
- **P2b-4** ← the evaluation store's size (188–189).
- **P2b-3** ← P2b-4, P1-20 (246). Feeds P2b-5, P2b-6, FQ v0 (462), A-7 (252) and the pan threshold (502).
- **P2b-5** ← P2b-3 (248).
- **P2b-6** ← owner (355, 362).
- **P2b-11** ← P2b-6, P2b-13.
- **P2b-9** ← P0-9, P1-8 (258, 274).
- **P2b-8** ← P2b-1, P1-6b (269, 282).
- **P2b-7** ← P2b-8.
- **P2b-10** ← P2b-7, P2b-8, P2b-9.
- **P2b-13** ← C-2, null sizes, P2b-11.
- **P2b-12** and **P2a-6b** (which floor component maps to which FILTER reason) ← null names and floors are final (1077, 1137).
- **Referent:** the first real null calibration becomes possible here: hold out one replicate of A as "B" on SmolLM2. Also the τ simulation (`scripts/stats/gmm.py` (the review's script folder, outside the repo)) and the pooled-null simulation (`diffsae_pool.py` in the same folder).
- **Needs data:**
  - P2b-4: firing counts on the 500-document store, from Phase 1 maps.
  - P2b-5: replicate match-score distributions, from Phase 1.
  - P2b-6, P2b-7, P2b-8, P2b-9: Phase 2b.
  - P2b-13: Phase 0 throughput.

## L10 Truth sets and calibration (Phase 3)
- **P3-1** ← owner, N13 (480, 1173). Comes before P3-3, P3-5, P3-6, P3-8 and the truth `direction` field (1169).
- **P3-5** ← P3-1.
- **P3-3** ← P3-1, P3-5, the `same-dict` DEL rule (267).
- **P3-2** ← P3-1 and the SHIFT effect definition (1169), which depends on P2a-3 (`judgment`).
- **P3-4** ← P3-1, owner (481).
- **P3-6** ← P3-1, P3-5, the sham (479), N11.
- **P3-10** ← owner (467).
- **P3-11b** ← P3-6, P3-10 (544).
- **P3-8** ← L4, N9, P3-1, P1-16, A-17b.
- **P3-7** ← P1-1 (461), Phase 4 truth sets.
- **P3-9** ← P2b-13, C-2.
- **P3-12b** ← C-5, the determinism rule (338).
- **Referent:** scoring-protocol vectors. A simulation of mechanisms spread over m = 1–3 features. A coverage simulation for the hierarchical bootstrap (`scripts/stats/hboot.py` (the review's script folder, outside the repo)). A pre-registered false-discovery-rate bound on null pairs. A CPU rebuild of a package giving identical hashes.
- **Needs data:**
  - P3-1, P3-2, P3-4, P3-6: a Phase 3 pilot planted pair.
  - P3-9: Phase 0 throughput of tiny transformers plus Phase 2b null sizes.
  - P3-7: Phase 4.

## L11 Extensions and leaves
- **A-1** → A-4 (`judgment`).
- **A-2** ← P1-9, A-4, the shared-prefix rule (241).
- **A-3** ← the architecture check (280).
- **A-5, A-6** ← C-5.
- **A-7** ← P2b-3.
- **A-8** ← P1-12, P2a-18, N12.
- **A-9, A-10, A-11** ← owner.
- **A-12** ← A-5.
- **A-17b** (table types) → P3-8.
- **A-14, A-15, A-16, A-18, E-1 to E-6** are leaves and can be done any time.

## Findings filed under the wrong phase
| ID | Filed | Belongs | Why |
|---|---|---|---|
| P1-7, P1-6a | 1 | L2 (Phase 0) | Hashed (887, 973–974); the Phase 0 acceptance criteria require it (561) |
| P1-2a, P1-3a | 1 | L2 | The `generator.json` content defines the synthetic `rev7` (878) |
| P1-4 | 1 | L1 | Feature ID grammar (892) |
| P1-9, P1-19, P1-10a, P1-13a | 1 | L5 | Make up the `corpus`/`sampling` key and the join key (191, 193, 1027) |
| P2a-7, P2a-8 | 2a | L4 | B.4.3 is in Phase 0's scope (548) |
| P2a-9, P2a-17 | 2a | L5 | B.9 and B.5 are in Phase 0's scope (548) |
| A-4 | App. A | L5 | Tokenizer hash and per-document gate (1033) |
| A-17a | 4–5 | L1 | Must be reserved before 1.0 (592) |
| C-4, C-1 | checklist | L1, L2 | They define hook meaning and the hashed schema, not just a capability |
| P3-11a, P3-12a | 3 | L1, L3 | Package reference grammar; model identity |
| P2b-1, P2b-2 | 2b | L6 | `.bfdict` and store manifest shape (976, 960) |
| A-13, E-7 | 4, editorial | L6 | FVF 1.0 header grammar; E-7 is normative, not editorial |
| P2a-13 | 2a | with P1-10 | A corpus choice |
| P1-12 (validity drop), P1-11 (Phase 2 gate) | 1 | L7, L8 | Need data from 2a or Phase 3 |
| P0-11, P0-12, P0-13 | 0 | partly later | Need P2b-1, P3-8, N9, N10 before they can be finished |

## Cycles and likely revisits
- **Cy1** P2a-7 (L4) and the FVF header keys need each other. The `diff-sae` header has no key naming the dictionary behind `NEAREST_A` (1141). Fix: B.4.3 says only that each format binds its own fields, and B.11 supplies the bindings.
- **Cy2** P0-1 is frozen by Phase 0 vectors (561), but the Phase 1 trainer (P1-7, P1-8, P1-6a) will find new settings, which re-mints IDs. Fix: N3 and N4, or design those settings on paper in Phase 0.
- **Cy3** P0-14 and the hash fixes need each other. Fix: declare every pre-1.0 hash unstable and record the scheme version (N3).
- **Cy4** P0-6, A-4, P1-19 and `token_pos` (P1-13) are one decision. Fixing A-4 in Phase 4 would reopen L5 and L6, so decide N8 now.
- **Cy5** If a statistics fix (P2a-2, L8) requires resampling whole documents, chunking (P1-9, L5) has to change.
- **Cy6** Choosing which normalization to apply on h_B (P1-6b, L8) changes the definition of loss recovered on B (P1-5, L6; 242).
- **Cy7** Subspace truths (P3-1, N13) may need calls of several features, which reopens the FVF row model and the Phase 2 scoring.
- **Cy8** By design, Phase 3 can change statistics defaults (683) and FVF test and null names. Keep that vocabulary extensible by MINOR versions (857) and rename any field whose meaning changes (859).
- **Cy9** Changing the match score (P2b-3) reopens the evidence for Phase 1's default architecture (199) and FQ v0 (462).
- **Cy10** The measured cost of `B_rest` (C-2, P2b-13) may force a redesign of the null, which changes the FVF `null` key and P3-9.
- **Cy11** N11: whether the Phase 2 gate is valid can only be checked at L10.

## What this analysis could not determine
- Whether the review's lists of plausible readings are complete. Rules I mark as pinnable on paper may still split when implemented a third way.
- How large any needs-measurement effect is. I read the review's scripts and did not run them.
- Whether candle-mi behaves at runtime the way the C-* findings say; the reviewers only read its source.
- Whether you intend IDs to be stable before 1.0 (664 vs 860). That decides whether Cy3 is a real cycle or just churn.
- Whether P3-1 can be fixed without changing the unit of a call (N13). That depends on how widely real plants spread across features.
- Sample sizes and power for the named measurements.
- Edges from areas no reviewer examined: security, CLI UX, licensing beyond what was checked.
