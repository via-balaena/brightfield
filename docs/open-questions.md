# Open questions

Each entry gives:
- the question;
- where it came from: review finding IDs from `docs/reviews/spec-v0.14/REVIEW.md`, or the N and Cy items defined in `docs/reviews/spec-v0.14/dependency-analysis.md`, or the owner, with a date;
- what settles it, and when.

When an entry is settled, record the outcome and its referent (vector, test, measurement) under it, and keep the entry.

The open questions of `goodhart-gate` (GQ-numbered) are in §10 of its own `SPEC.md`, in its repository (github.com/via-balaena/goodhart-gate), not here.

## Decided

- **N1. Who computes the expected values in conformance vectors?**
  Decided 2026-12-09: `brightfield-formats` and an independent Python reference in `scripts/conformance/`. A vector counts only when both agree. Recorded in CLAUDE.md (decision 2) and SPEC.md §5.4; the first vectors arrived in L1 (`formats/testdata/`).
- **N3. May dictionary and feature IDs change before formats 1.0?**
  Decided 2026-12-09: yes. IDs record a hash-scheme version, and a pre-1.0 formats bump may change them, with vectors updated in the same PR. Stable from 1.0. Recorded in CLAUDE.md (decision 5). L1 records the scheme version in every manifest (`hash_scheme`, rule `version.hash-scheme-recorded`); the ID strings record it from L5. L2's dictionary-ID grammar (§B.4.2) didn't hold it; L5 adds it, under a new rule ID (§B.13): rule `id.dict-id-with-scheme`, in the form the owner chose at L5 (below; the rule ID and the §B.13 reason are Claude's). The owner confirmed on 2026-12-09 that decision 5 means the ID strings.
- **N2. How are rules named, so a script can link every normative rule to its vectors?**
  Decided 2026-12-09: semantic slugs, such as `version.syntax`, written next to the rule. Recorded in SPEC.md §B.13; checked by `cargo xtask trace`.
- **P0-15. When the spec text and a conformance vector disagree, which wins?**
  Decided 2026-12-09: the vector, when the Rust and Python implementations agree on it; the text is corrected with a version bump. Recorded in SPEC.md §B.13.
- **P2a-1. Where does the statistics review checkpoint go?**
  Decided 2026-12-09: two checkpoints. One at the end of Phase 1 covers the statistics Phase 2a uses; the one before Phase 2b covers the rest. Recorded in SPEC.md §11.
- **P2a-19. What does Phase 2a's go/no-go test?**
  Decided 2026-12-09: calibration only. A versus A on disjoint document halves stays within a bound registered before the run (S1), and the KL-recovery sanity test passes. Calls on SmolLM2 vs Instruct are reported, not gated. Recorded in SPEC.md §11.
- **P0-2. Canonical JSON: cite RFC 8785, or write a custom rule?**
  Decided 2026-12-10: RFC 8785, the JSON Canonicalization Scheme. Recorded in SPEC.md §B.3 (rule `json.canonical`), with vectors in `formats/testdata/json/`.
- **N5. How are numbers that RFC 8785 can't hold exactly written in hashed JSON?**
  Decided 2026-12-10: a value stored as an f32 is written as its exact f64 value, so 0.1 stored as an f32 is written `0.10000000149011612`. Integers are within ±(2^53−1), so a seed is at most 2^53−1. A hashed setting whose value is an array is stored as a tensor, not in JSON. The number rules are recorded in SPEC.md §B.3 (rules `json.integer`, `json.f32-exact`); L3 decides which settings are arrays and which are f32.
- **P0-10, P0-17. How are numbers spelled in dictionary and feature IDs?**
  Decided 2026-12-10: a width has the `k` suffix if and only if it is an exact multiple of 1,024, so 16,384 is only `16k`. Seed, layer, width and index are written in ASCII digits with no leading zero, so seed 42 is only `s42`. Recorded in SPEC.md §B.4 (rules `id.number`, `id.width`), with vectors in `formats/testdata/id/`.
- **P0-9. Is Matryoshka an `arch`, or a training scheme over an inner activation?**
  Decided 2026-12-10: a training scheme. `arch` names how the encoder computes: `relu`, `topk`, `batchtopk` or `jumprelu`. Matryoshka's prefix sizes are recorded in the dictionary's manifest, outside the hashed `encoder` (L3, P0-1). Recorded in SPEC.md §B.4.2 (rule `id.arch`), §B.6.3 and §6.2.
- **N6. What does each hook name mean? In particular, is `mlp_in` the pre-norm or the post-norm tensor?**
  Decided 2026-12-10: post-norm. `mlp_in` is the tensor the MLP's first layer receives, which candle-mi 0.2.3 captures as `MlpPre` (`src/transformer/mod.rs`, after the pre-MLP norm). If the pre-norm residual is ever needed, it gets its own name, `resid_mid`. Appendix B defines every hook name. Recorded in SPEC.md §B.4.4 and §5.1. The five model hook rules wait in `formats/pending.json` for I-9 in `docs/plan-spec-fixes.md` (L7), and `hook.synthetic` for the store format's schema (L8).
- **P1-4. What layer and hook do synthetic stores have?**
  Decided 2026-12-10: layer `0` and hook `synthetic`, which only synthetic stores and their dictionaries use. Recorded in SPEC.md §B.4.3 (rule `id.site`), §B.4.4, §B.6.2 and §B.12.4.
- **A-17a. Reserve an ID form for dictionaries that read one hook and write another, before core 1.0?**
  Decided 2026-12-10: yes, broadly. A non-empty site segment that isn't `<layer>.<hook>` but uses only `[a-z0-9._-]` is reserved: readers reject it as unsupported, not malformed. Phase 5 chooses the form for transcoders and cross-layer transcoders. Recorded in SPEC.md §B.4.3 (rule `id.site-reserved`).
- **C-9. Is the arm64 Mac a supported development target?**
  Decided 2026-12-11 by the owner: yes, and the primary one. Apple Metal on an Apple M4 Pro is the primary backend, CUDA on the RTX 4070 Ti the second, and if heavy optimization comes, it targets Metal first. Recorded in SPEC.md v0.20, §5.2. The review's note on C-9 still holds for candle-mi 0.2.3: `from_pretrained` chooses its device with `Device::cuda_if_available(0)` (`src/backend.rs`), so it never chooses Metal. L7's checklist settles how Brightfield builds a model on a Metal device.
- **Is the end of Phase 3 a hard checkpoint?**
  Decided 2026-12-12 by the owner: yes, a hard gate and a third independent review, checkpoint 3, before Phase 4. Recorded in SPEC.md v0.23, §3, §11 and §12.
  - When a mode's false discovery rate check fails, its QUAL may still ship labeled uncalibrated, at formats 0.x, but Phase 3 isn't accepted. Checkpoint 3 and core formats 1.0 wait for a passing run. Phase 4 waits for one run, on the code after checkpoint 3's fixes, in which both modes, `same-dict` and `diff-sae`, meet both bars.
  - A reassessment may change the approach and rerun. Changing the check itself, including dropping a mode, is the owner's alone, in a spec PR before the rerun. The check is both bars with α's value, `planted-v1`'s cases and don't-care rule, the modes and the variant types each can call, and the rule for estimates that L12 sets. This binds every change after Phase 3's first run, from a reassessment or from checkpoint 3; before that, L12 defines the check in its own PR. A mode's other defaults, such as its effect floor, are part of the approach.
  - Checkpoint 3 reviews the whole core (every section Phases 0–3 built) against Phases 0–3's results, and the sections Phase 4 builds first. It is the review the core formats get before 1.0.
  Claude's details: SPEC names Phase 4's sections by pointing to Phase 4's bullets in §11, not by the list of six items the owner was shown, which didn't cover all of them (for example §6.4's annotation work, or the formats Phase 3 leaves provisional). Phase 3's milestone report records the passing go/no-go before checkpoint 3 runs. SPEC points to S14, S22 and S23.
- **L3's decisions (2026-12-11).** The owner decided the entries below at the start of L3. Claude made a recommendation for each; a fresh Claude Fable 5.2 agent, which hadn't seen those recommendations, answered the same questions; Claude merged the two answers, and the owner accepted the merged set. Where the two answers differed, the merge took Fable's for N4 and N1, and parts of each for P0-6a and N8. Details marked "Claude's choice" or "Claude's details" were not part of the owner's decision.
- **P0-1, P0-5. What are the hashed `encoder` settings, and do they record whether `b_dec` is subtracted from the input?**
  Decided 2026-12-11: `encoder` has three keys:
  - `arch`, one of §B.4.2's values; `arch` lives only inside `encoder`, and the manifest's separate top-level copy goes;
  - `subtract_b_dec`, a boolean: whether `b_dec` is subtracted from the input before encoding;
  - `k`, an integer, present if and only if `arch` is `topk`.

  BatchTopK's training `k` isn't needed to run the encoder, so it is recorded with the training statistics, outside the hash. A TopK encoder keeps exactly `k` pre-activations, with ties going to the lower feature index. A ReLU then applies to the kept values (Claude's choice, matching OpenAI's `sparse_autoencoder/model.py` and SAELens's `sae_lens/saes/topk_sae.py`, both read on 2026-12-11). candle-mi 0.2.3 applies no ReLU in its TopK, and its CPU and GPU paths keep different values when pre-activations tie (`src/sae/mod.rs`, `topk_cpu` and `topk_gpu`).
  Claude's detail: plan row I-16 (L6) lists what is open about `arch` outside `encoder`.
- **P1-6a. How does Brightfield's trainer normalize its inputs, and how does a dictionary record it?**
  Decided 2026-12-11: the format records no input normalization. A trainer that scales its inputs by a constant `c` writes `W_enc·c`, `W_dec/c` and `b_dec/c`, so the dictionary acts on the model's own activations, and its `decoder_unit_norm` is false. A dictionary imported with a per-token method, which can't be folded this way, is refused as unsupported. This removes P1-6b's question of which constant A's dictionary applies to h_B (L10), and §6.6's step that undoes the normalization.
  Claude's details, in SPEC v0.22: a crosscoder's or transcoder's inputs and targets may each have their own constant, and each is folded where it applies; when `subtract_b_dec` is true, a `b_dec` and the inputs it is subtracted from need the same constant, and `d_out` must equal `d_in` (rule `dict.subtract-b-dec-dims`).
- **P1-7. BatchTopK's θ: its shape, and where it is stored.**
  Decided 2026-12-11: one θ per dictionary, stored as the tensor `threshold` of shape `[1]`. A feature is active when its pre-activation is above θ. How θ is estimated is part of the training recipe (L9); a dictionary's ID is computed once θ is fixed.
- **P0-4a. Extra tensors in a dictionary file: rejected, or hashed?**
  Decided 2026-12-11: rejected. A dictionary file holds exactly the tensors its `arch` and `objective` require. The safetensors header's `__metadata__` isn't hashed, and readers take no behaviour from it.
- **N14. Should the weights hash include each tensor's dtype?**
  Decided 2026-12-11: yes, as §B.4.2 says. Dictionary tensors are `F32` or `BF16`, one dtype per file. Re-saving from F32 to BF16 changes the tensors' bytes, so it changes the ID whether or not the dtype name is hashed.
- **N4. In hashed JSON, are keys at their default value omitted or written out?**
  Decided 2026-12-11: hashed JSON has no defaults. Every key defined for the object is written out, and a reader rejects a hashed object that holds a key it doesn't define, rather than ignoring it as §B.1 says of other fields. Adding a key to a hashed object changes the hash scheme (§B.2). So before 1.0, the revisit of P0-14 under Expected revisits doesn't arise: readers accept only the exact `0.x` versions they implement, and decision 5 lets IDs change. What a key added after 1.0 does is open (Expected revisits).
- **P1-3a. Does `generator.json` give each feature its own sparsity?**
  Decided 2026-12-11: yes. Each feature's probability of being active is a value in an F32 tensor of shape `[n_features]`, in the generator's safetensors file, and the scalar `sparsity` leaves `generator.json`.
- **P0-6a, N8. Which sections of `tokenizer.json` does the tokenizer hash cover? Where does `token_pos` start, and do special tokens count?**
  Decided 2026-12-11:
  - The tokenizer hash covers `model`, `normalizer`, `pre_tokenizer`, `added_tokens` and `post_processor`.
  - Tokenization runs with the tokenizer's truncation and padding off.
  - A model without a `tokenizer.json` is refused.
  - `token_pos` 0 is the first token the model receives, so a BOS, when there is one, is position 0.
  - The per-document gate compares the full token-ID sequences both models receive, special tokens included.

  Whether Brightfield or the tokenizer's post-processor adds BOS is decided with P1-19 (L6).
  Claude's detail, in SPEC v0.22 (§B.9, rule `comparability.tokenizer-settings`): the refusal applies to a language model.
- **Schemas and validators. When a schema in `formats/schemas/` and `brightfield-formats`' validator disagree, which decides?**
  Decided 2026-12-11: the validator. The hand-written validators are normative, and the schemas are checked only in `xtask`. JSON Schema's `integer` accepts `1.0` (JSON Schema 2020-12), which rule `json.integer` rejects.
- **N1, revisited at the start of L3. How is the Python reference made independent of Claude's reading of the text, and are L1–L2 redone that way?**
  Decided 2026-12-11: a blind writer, a fresh agent given only Appendix B, writes the Python reference. It writes its list of readings before its code, and computes the vectors from inputs without expected values (`cargo xtask inputs`). The PR records how many vectors it first disagreed on. Before that, a pilot pre-registered in `docs/pilots/n1-pilot.md` re-implemented `id.model-short` blind: L1–L2 would be redone only if a blind writer named the grapheme reading. Both runs did, so L1–L2's operations are redone blind. The pilot also showed that the readings lists find readings that a disagreement between runners doesn't, so each listed reading needs a vector that separates it.
  Status, 2026-12-12: three runs of the blind writer on Claude models were stopped by a safety classifier before writing a file: two on Fable 5.2, with no category shown, and one on Opus 5.5, whose stop named `reasoning_extraction`. What set them off isn't known. The owner then ran the writer on Gemini 4 Carbon at thinking level High, in Antigravity, for L1–L3 at once. Its `check.py` is now `scripts/conformance/check.py`. On its first run it disagreed with the Rust on 0 of 385 vectors and misjudged 0 of 58 invalid files. Its readings found two bugs in the Rust conformance harness, and its points became vectors or are listed as having none. The layer's fresh review then found four defects in its `check.py`, Python mistakes where the text is clear: a regex's `$` matched before a final newline, and a list where a string was expected crashed it. Claude patched them, with the owner's approval (2026-12-12). `docs/blind-reference/README.md` records the run and the patch.
  Status, L4 (2026-12-12): the owner chose a Claude subagent as the writer for L4's five operations. It was stopped at its first step, reading the brief, and wrote nothing; what set it off isn't known. The owner then ran the writer on Gemini 4 Carbon at High in Antigravity. Its `l4.py`, unchanged, is now `scripts/conformance/l4.py`, which `check.py` loads. It disagreed with the Rust on 0 of L4's 85 vectors; its 52 points led to 31 vectors, 12 invalid-input files, a corrected vector and one sentence of §B.5. `docs/blind-reference/l4/README.md` records the run.
  The measurements from PR #5's review that led here:
  - On the `id.model-short` vectors as they stood when PR #4's second review found L2's Major (`86a2b49`), no input holds a code point that joins a grapheme, so reading "character" as a grapheme agrees on all 23. That reviewer found the Major by running its own readings on inputs it generated.
  - Each vector holds its input and `expected` in one object, and `check.py` requires `expected`. 82 of the 274 vectors have a `note`, and some state the expected value (`combining-accent`).
  - `check.py` is organised by operation, not by rule. Where Appendix B hashes JSON, it hashes the canonical form (§B.3), which `check.py` computes with `canonical()`; the hash rules arrive in L4.
- **T3, its part in L3.** No content that L3 hashes names a model's precision, so L3 adds no dtype name for NVFP4. T3 itself is decided in L6.
- **P0-7. Which files define a local model's identity?**
  Decided 2026-12-12 (owner), the option "Loader's files": "config.json plus the top-level *.safetensors files and model.safetensors.index.json, as raw bytes, with no subdirectories. Other formats are converted to safetensors first (§5.4). config.json is included because the same weights with another config (e.g. rope_theta) compute something else. The cost: re-saving config.json changes rev7, so tools refuse to compare instead of comparing two different models without noticing."
  Claude's details, in SPEC v0.24 (§B.3 and §B.4.1, rules `hash.file-set`, `id.local-files` and `id.local-weights-hash`):
  - The hash covers each file's name, byte length and SHA-256, not every byte in one stream. On a directory of 79.6 GB (the plan's L4 timing), one stream took 28 s, at one core's SHA-256 rate, and a SHA-256 per file on 4 threads took 16 s, within about 6% of reading the files alone.
  - A name starting with `.` isn't an identity file, so the `._` files macOS writes on volumes without extended attributes are left out. Every other top-level `.safetensors` file is one, including a file a loader doesn't read, such as a Mistral release's `consolidated.safetensors` beside its shards.
  - The identity files are found by listing the directory, and names are compared as UTF-8 bytes, with no Unicode normalization and no case folding, even where the filesystem ignores case.
  - A symbolic link counts as what it resolves to, as in a Hugging Face cache.
  - The hash is refused when the identity files lack `config.json` or a `.safetensors` file, or when an identity file's name resolves to anything but a file.
  - A release only in GGUF or another format is refused as a local model until it is converted; whether a quantized release has an identity of its own is T3 (L6).
- **P0-8. Does the synthetic `rev7` hash raw bytes with an allowlist, or canonical content?**
  Decided 2026-12-12 (owner), the option "Canonical content": "Hash generator.json's canonical JSON (§B.3) and embedding.safetensors' two tensors the way the dictionary weights hash does (name, dtype, shape, bytes). Other files are ignored. Whitespace, key order and the safetensors header layout don't change rev7."
  Claude's details, in SPEC v0.24 (§B.4.1, rule `id.generator-hash`):
  - The generator hash is §B.4.2's weights hash of the tensors, with `generator.json`'s canonical JSON in place of the `encoder`'s.
  - Operation `id.generator-hash` checks neither `synth.config` nor `synth.tensors`, as `dict.weights-hash` doesn't check `dict.encoder`.
- **N9. Is a planted tiny model identified by its shipped weights or by its recipe, and what is its `model_repo`?**
  Decided 2026-12-12 (owner), the option "Shipped weights": "rev7 and model_revision come from the local weights hash of the case's shipped model files (P0-7's rule), so identity holds whether or not training repeats. model_repo names the package, case and model, e.g. bench:planted-v1@1.0/<case_id>/b, and the recipe goes in provenance."
  Claude's details, in SPEC v0.24 (§B.4.1, rule `id.planted-model`, pending until L5 composes identifiers):
  - `<model>` is the name of the model's directory in `models/`, which is a name (rule `id.name`), and `model_short` is `<case_id>-<model>`.
  - The recipe is recorded in the package manifest's `provenance` (§B.7).
  - P3-12a stays open with the rule (Left open by L4). L7's repeatability measurement can reopen N9 (Expected revisits).
  Changed in L5 (SPEC v0.25): the directories are named `a`, `b` and `sham` (the owner's decision below). Claude's, in the same version: the rule no longer says where the recipe is recorded, since §B.7 has no field for it, and that question is now with T2; since the rule's requirement changed, its ID did too: `id.planted-case-models` (§B.13).
- **N10. How are directory inputs (stores, corpora) hashed, given that manifests contain `created`?**
  Decided 2026-12-12 (owner), the option "Data files, not manifest": "Hash the directory's files except manifest.json, the same way as the local weights hash (sorted paths, lengths, bytes). The writer records the value in its manifest; whoever reads the directory copies it and can recompute it. Inputs that have their own ID keep it: dictionaries their weights hash, models their revision."
  Claude's details, in SPEC v0.24 (§B.5, §B.7 and §B.9, rules `output.content-hash`, `provenance.input-hash` and `comparability.corpus-hash`):
  - "The same way" is the file-set hash, so each file contributes its SHA-256 rather than its bytes (P0-7's timing). Paths are their UTF-8 bytes, names joined by `/`, with no Unicode normalization.
  - Only the top-level `manifest.json` is left out, with everything under it; one in a subdirectory is hashed. Entries whose names start with `.`, at any depth, are left out too, with everything under them.
  - A link counts as the file it resolves to; a link to a directory, a link that resolves to nothing (its target doesn't exist or can't be reached), or an entry that is neither a file nor a directory is refused. There is no hash when a file can't be read, or when a directory under it that isn't left out can't be listed.
  - The manifest field is `content_hash`, in directory formats only. A single file is recorded by its SHA-256.
  - With P0-12a: `config_hash` is the SHA-256 of the canonical JSON of the run's settings, an object; which settings each command records is defined with the command. The settings aren't a hashed object: rule `json.hashed-object` names two, the `encoder` and `generator.json`.
- **L5's decisions (2026-12-12).** The owner decided the four entries below at the start of L5, each by choosing the option Claude recommended in one dialog. The option texts are Claude's, quoted as the owner saw them.
- **N3, its second half. Where in the ID strings is the hash-scheme version written?**
  Decided 2026-12-12 (owner), the option "Part of the dict ID": "`<arch>-<width>-s<seed>-h<scheme>-<hash12>`, e.g. `topk-16k-s42-h5-3f9a1c08b2d4`. Feature IDs and dictionary references carry it inside their dictionary ID. It also names the scheme of a local, planted or synthetic model's rev7 in the same ID. A model reference on its own has no mark: its file's manifest records hash_scheme, and a Hub rev7 doesn't depend on the scheme."
  Claude's details, in SPEC v0.25 (§B.4.2, rules `id.dict-id-with-scheme` and `id.scheme-mark`):
  - The hash scheme goes from 4 to 5, since the ID strings change.
  - Operation `id.parse-feature` accepts any scheme number and gives it as `hash_scheme`. What a reader does with a scheme it doesn't implement is left to L6, where it is decided with P2a-9 for a manifest's `hash_scheme` (Left open by L5).
  - The option's example hash is the one P0-19 found used for two dictionaries. SPEC's examples are now computed from fixtures (`formats/spec-examples.json`, checked by `cargo xtask examples`).
- **§B.12.1. May a case's `models/` give a model by reference?**
  Decided 2026-12-12 (owner), the option "Only shipped models": "Drop 'or a reference' for now: every model of a planted-diff case ships as a local model directory. Tiny models (2–4 layers) are small enough to ship. Cases that share one A each ship a copy, with the same model_revision. A case built on a Hub model (§10.3's later fine-tuned language models) gets a by-reference form when it is planned, recorded as an open question for L12."
  "Small enough to ship" is Claude's judgment, not a measurement. Claude's detail: the tree's comment drops the reference for every case type, not only planted-diff cases (Left open by L5).
- **N9's names. How are a planted case's models named, so that no two models share a `model_short`?**
  Decided 2026-12-12 (owner), the option "Fixed: a, b, sham": "A planted-diff case's models/ holds exactly `a`, `b` and `sham` (§10.3's A, B and B′). Then no two models share a model_short, case.json needs no list of names, and model_repo reads e.g. `bench:planted-v1@1.0/<case_id>/sham`."
- **N1 for L5. Who writes the Python reference for L5's operations?**
  Decided 2026-12-12 (owner), the option "Gemini route again": "I prepare a folder outside the repo with BRIEF.md and the Appendix B text, and you run Gemini 4 Carbon (High) in Antigravity on it, as in L3 and L4. Readings first, then code. I then run the counts chosen in advance and merge its file into check.py."
- **L5's other choices (Claude's, 2026-12-12).** Claude listed these to the owner before the dialog; they aren't the owner's decisions.
  - P2a-8: an FVF header and a map's `fq_replicate` (§B.6.1) name a dictionary another file holds by its dictionary reference (rule `id.dict-ref-across-files`), so FVF goes to 0.11.
  - P0-18: two dictionaries collide when their IDs are the same and their weights hashes differ, and a program that has read both hashes, among one command's inputs or in one file or directory, stops with an error (rule `id.collision`). Its scope has no vector yet (Left open by L5).
  - P2a-7a: a short form stands for a feature of the dictionary the format binds to its field, and is malformed in a field with none (rule `id.short-form`). FVF binds no dictionary yet; P2a-7b binds them in L10.
  - A synthetic model's `model_repo` is `bench:<package>@<version>/<case_id>`, and its `model_revision` its generator hash (rule `id.synthetic-model`), following N9's form for planted models.
- **Cy1–Cy4**, four of the dependency analysis's cycles, are resolved by the order of `docs/plan-spec-fixes.md`, not yet by referents:
  - Cy1 by stating the short-form rule abstractly in L5 and binding it to FVF fields in L10 (P2a-7b);
  - Cy2 by N3 above together with N4 (L3);
  - Cy3 by N3 above;
  - Cy4 by deciding N8 in L3.

## Owner decisions, asked at the start of the layer that makes them

The plan points here. With the Decided section above, this table holds every "Owner decides" item of the dependency analysis's L0–L5 and F (this plan's L1–L7). N4 is one of its L0 items; this plan decides it in L3 (see Expected revisits). Later layers add their rows when they are planned in detail.

| ID | Question | Layer |
|---|---|---|
| T2 | Does provenance record a model's ancestry? | L6 |
| T3 | Is a model run at the quantized precision it was released in its own model, or a quantized capture of its 16-bit version? | L6 |
| P0-11 | The manifest `kind` values, and the name of the hub-alias field | L6 |
| P1-9 | The maximum sequence length, and how longer texts are chunked | L6 |
| N7 | When long texts are split into chunks, is a chunk a "document" for bootstraps and for joining paired stores? | L6 |
| P2a-9 | On a corpus mismatch between compared runs, reject or warn? | L6 |
| P1-19 | Is BOS prepended by default? | L6 |
| P1-10a | How a corpus is identified | L6 |
| C-7 | Allow or block the Hugging Face token stored on disk by `hf auth login`, which candle-mi's downloader reads | L6 |
| U2 | Does provenance record every run, so that repeated attempts can be counted? | L6 |
| C-6 | Keep InterpBench with a custom backend, or drop it | L7 |
| S22 | Should `toy-v0` and `planted-v1` hold back cases that development never runs? | L9 (`toy-v0`), L12 (`planted-v1`) |
| K1 | Which kernels have a base version, and how a fast version is graded against it (SPEC §5.2) | L9 |
| H4 | May a later layer change sections that a review checkpoint has reviewed, with no checkpoint reviewing the change before the phase that builds them? | L9 |
| H6 | Do checkpoints 1 and 2, and fixing their Critical and Major findings, count toward a phase's time box, and if so which phase's? | L9 |
| U3 | What must a report state when a diff makes no calls, and must it give no verdict or single score? | L10, with detection rates from L12 |
| U4 | What do Brightfield's documentation and interfaces say about using knockout to remove a behaviour, and does an agent interface expose steering? | L10, the interface's part with U1 at L13 |
| N12 | The evidence-flag criteria (P, K, R, C) arrive in Phase 4. `.bfmap` could reach 1.0 at the end of Phase 3. Fix the criteria first, or keep those fields provisional? | L12 |
| N13 | Is a call one feature per FVF row, or a set of features? Depends on S9. | L12 |
| H1 | Does checkpoint 3 run again if the approach changes after it? | L12 |
| H2 | Once Phase 4 has started, does a change that makes a mode fail one of Phase 3's bars reopen the hard gate? | L12 |
| H3 | Which sections are "every section Phases 0–3 implement", which checkpoint 3 reviews? | L12 |
| H5 | Do checkpoint 3, fixing its Critical and Major findings, and the run after those fixes count toward Phase 3's time box? | L12 |
| U1 | Is there an agent interface (a skill, then `brightfield mcp`) that returns flags and §10.7's wording, not bare numbers? | L13 |

## Target models (owner, 2026-12-10)

Spec v0.18 (§3) says Brightfield is built for large open-weight models such as Flint and Ripple-65B Preview.

- **T1.** §B.4.4 defines hooks for layers that apply attention and then an MLP. A mixture-of-experts layer has a router and several experts, sometimes with a shared expert, where that definition expects one MLP. Do `mlp_in` and `mlp_out` apply to it, and do one expert's output and the router's choices get hooks of their own? A router's choice of experts isn't a tensor of `d_model` values per position, and one expert's output exists only at the positions routed to it, so hooks for either would change §B.4.4's definition of a hook and §B.6.2's store shape.
  - Settled by: the owner's decision. The hook rules get vectors once I-9 decides how, and leave `formats/pending.json` then.
  - When: L3 for the decision, through L2's version bump; the vectors at L7 with I-9.
  - Decided 2026-12-11 by the owner: a mixture-of-experts block is the layer's MLP sublayer. `mlp_in` is the tensor its router and experts receive, and `mlp_out` is the tensor it adds to the residual stream. One expert's output and the router's choices get no hooks yet.
  Claude's details, in SPEC v0.22: a block whose router and experts receive different tensors isn't supported until its hooks are defined. Whether Flint's router receives the same tensor as its experts hasn't been checked.
- **T2.** A release can be a base model, a post-training of one, a quantization of either, or the next generation of an earlier model, and one release can be several of these: Flint's NVFP4 model was trained with its 16-bit model as teacher. Does provenance record that ancestry, and from what source (a model card's metadata, or the user)? This is not §6.5.1's "fine-tune lineage", which is a structural requirement for diffing.
  - Settled by: the owner's decision, then provenance vectors.
  - When: L6.
  - From L5 (Claude's): N9's option puts a planted model's recipe in provenance, and §B.7 has no field for it. Rule `id.planted-case-models`, which replaced `id.planted-model`, no longer says where it goes; it is decided with T2, since a planted B and B′ are continued training of A.
- **T3.** Flint and Ripple-65B Preview are released in NVFP4 as well as BF16. §13 says quantized capture changes activations and is never mixed with unquantized results, and §B.9 marks outputs whose `quantization` differs. Is a model run at the precision it was released in its own model, with its own identity, or a quantized capture of its 16-bit version? Whether the schemas need a dtype name for NVFP4 follows.
  - Settled by: the owner's decision, then comparability vectors.
  - When: L6. Its effect on dtype names was settled in L3: no content L3 hashes names a model's precision, so no NVFP4 name is added (Decided, above).
  - From L4 (P0-7): a local model's identity covers only `config.json` and safetensors files, so a release only in GGUF is refused as a local model until it is converted.

## Statistics and truth-set design: settled by experiment (decision 4)

The reviewers' simulations used their own stated assumptions. They show that a mechanism exists, not how large it is on real models.

- **S1 (P2a-2).** Is `same-dict`'s `doc_bootstrap_z` calibrated near the minimum count (20 firings, 10 documents)? The review's simulation found a rejection rate of 0.0087 at nominal 0.001 with about 24 firings in 12 documents. And the Phase 2a go/no-go compares two disjoint halves of one store, which have no paired documents: how does the bootstrap run there?
  - Settled by: a Rust simulation kept as a regression test, plus A versus A on disjoint document halves of a SmolLM2 statistics store, against a pass bound registered before the run. How the bootstrap resamples two halves that have no paired documents is not designed yet; it is designed when L10 is planned in detail, before the bound is registered.
  - When: Phase 2a (L10).
- **S2 (P2a-3).** Does subtracting the median log ratio turn unchanged features into calls when many features shift?
  - Settled by: measuring the fraction of shifted features on SmolLM2 vs -Instruct, then comparing with the sham pair's trend.
  - When: Phase 2a (L10), re-checked in Phase 3.
- **S3 (P2a-4).** Does KL recovery against random feature sets separate real calls from a selection by coverage alone? A reviewer's quadratic surrogate says it may not.
  - Settled by: a baseline matched on activation-change mass, computed on SmolLM2.
  - When: Phase 2a (L10).
- **S4 (N11).** SmolLM2 has no pair of models with no change between them, so a null for continued training exists only with Phase 3's sham pairs. Until then, Phase 2b's milestone report records its go/no-go result as provisional.
  - Settled by: re-running the Phase 2b go/no-go statistics on sham pairs.
  - When: Phase 3 (L12).
- **S5 (P2b-3, P2b-4).** The `match` score includes the activation correlation r. Does r fall as coverage changes, so that large shifts are never matched? And is r undefined (0/0) for sparse features on the 500-document evaluation store?
  - Settled by: firing counts from Phase 1 maps, and a simulation comparing alternatives such as decoder cosine alone or correlation over positions where both features are active.
  - When: L11.
- **S6 (P2b-5).** Does the BIC rule detect whether best-match scores are bimodal? In the review, two components beat one on three unimodal samples.
  - Settled by: replicate match-score distributions from Phase 1, with candidate tests (dip test, bootstrap likelihood ratio) checked by simulation.
  - When: L11.
- **S7 (P2b-6).** Does the `match` null share the observed comparison's noise? A and B both use seed 42, and every null comparison shares A-s42.
  - Settled by: holding out one replicate of A as "B" in Phase 2b.
  - When: L11.
- **S8 (P2b-7, P2b-8).** For the `diff-sae` null: is pooling standardized nulls valid when null shapes differ between latents? And do raw h_B − h_A directions mostly carry the mean shift, or include the latent's own direction?
  - Settled by: null shapes measured in Phase 2b, plus simulation.
  - When: L11.
- **S9 (P3-1, N13).** Can a single-feature call reach |cos| ≥ 0.8 with a truth direction that is a mean difference? If a mechanism is spread evenly over m orthogonal features, the best single-feature cosine is 1/√m.
  - Settled by: a pilot planted pair, measuring how many features carry each planted mechanism.
  - When: Phase 3 (L12), before the rest of the truth-set design.
- **S10 (P3-2, P3-3, P3-5).** Did each plant take effect? How is the SHIFT `effect` computed? A `same-dict` DEL needs zero firings, so a weakened mechanism is never a DEL. Planted-diff matching is neither one-to-one nor sign-aware.
  - Settled by: a per-plant behavioural check in the pilot.
  - When: L12.
- **S11 (P3-4).** Don't-care regions: how many principal components, centred or not, and which wins when a call matches both an expected row and a don't-care row?
  - Settled by: the pilot's sham.
  - When: L12.
- **S12 (P3-6).** Can the observed false discovery rate on truth sets check Benjamini–Hochberg, when real collateral changes count as incorrect?
  - Settled by: a calibration on null pairs only (A vs A, A vs a replicate, the sham).
  - When: L12.
- **S13 (P3-9).** How long does the bench take on CPU?
  - Settled by: the Phase 0 throughput of a tiny transformer, and the Phase 2b null sizes.
  - When: L12.
- **S14 (P3-10, P3-11).** Which bootstrap gives the calibration confidence intervals, and does the gate use point estimates or interval bounds?
  - Settled by: a coverage simulation.
  - When: L12.
- **S15 (A-5, A-6).** Which metric does attribution-patching triage use? (A reviewer found KL's gradient is zero at the unmodified model.) And what is the saturation fix for feature nodes?
  - Settled by: not designed yet; designed when L13 is planned in detail.
  - When: Phase 4 (L13).
- **S16 (A-9, A-10).** Does ICC need to keep sets where the feature is never active? Is `surface_form` reachable under mean pooling?
  - Settled by: not designed yet; designed when L13 is planned in detail.
  - When: Phase 4 (L13).
- **S17 (A-7).** A single child currently satisfies the SPLIT/MERGE criterion. What is the minimum number of children, and the R² definition?
  - Settled by: not designed yet; designed when L13 is planned in detail.
  - When: Phase 4 (L13).
- **S18 (A-14).** The crosscoder's `ρ_j = ‖W_dec^B[j]‖ / (‖W_dec^A[j]‖ + ‖W_dec^B[j]‖)` uses 0.1 and 0.9 as cutoffs, the values Minder et al. use for a different statistic, Δnorm. They don't mark the same norm ratios: `ρ < 0.1` means ‖B‖/‖A‖ < 1/9, while Δnorm < 0.1 means ‖B‖/‖A‖ < 0.2. Use Δnorm with its cutoffs, or keep ρ and choose its own?
  - Settled by: not designed yet; decided on Phase 4 truth sets with the crosscoder null (SPEC.md §6.5.3).
  - When: Phase 4 (L13).
- **S19 (A-15).** What does an exact screen cost, and how large is the prompt panel?
  - Settled by: measuring a screen of one map on Gemma-2-2B.
  - When: Phase 4 (L13).
- **S20 (A-2, A-3).** CellGemma's shared token prefix ends at or before the first gene token, which in the model card's two examples falls inside the perturbation description; and its layers 24–41 reuse keys and values computed at layers 22 and 23. Is the prefix long enough for experiment 1 to say anything, and does KL recovery stop at layer 22, or recompute the shared keys and values from the patched stream?
  - Settled by: the prefix-length distribution over the experiment's corpus, measured by a script under L6's rule for BOS tokens (A-4), and a check that `B_rest(h)` reproduces B's logits at a few layers on both sides of 22.
  - When: Phase 4 (L13), before experiment 1.
- **S21 (A-15).** What is the largest model whose fp32 captures and diff-SAE training fit on the 12 GB GPU, and on the M4 Pro? On the M4 Pro this needs the GPU's share of the unified memory, which Phase 0 measures; how it is measured (a limit an API reports, an allocation probe, or a system setting) isn't fixed.
  - Settled by: peak GPU memory measured during Phase 2b's first fp32 captures and diff-SAE training, then on Gemma-2-2B.
  - When: Phase 2b (L11).
- **S22 (owner, 2026-12-10).** Brightfield builds the benchmark packages its go/no-go criteria score: `toy-v0` (Phase 1) from its own seeded generators (§B.12.4), and `planted-v1` (Phase 3) from tiny transformers that `brightfield-bench` trains (§10.3). Phase 1 picks its provisional default architecture partly on `toy-v0` recall (§6.2), and its go/no-go is `toy-v0` recall. Should each package hold back cases that development never runs? If so: how many; whether the go/no-go is decided on the held-back cases, the development cases or both; whether held-back cases are retired once a failed go/no-go has seen them; and how §12's re-run of `brightfield bench` after every change leaves them out.
  - Settled by: the owner's decision, asked at the start of the layer (see the owner table).
  - When: Phase 1 (L9) for `toy-v0`; Phase 3 (L12) for `planted-v1`.
- **S23 (from P1-11 and S14; owner, 2026-12-10).** These §11 bars have no number yet: Phase 0's logit tolerance (L7); Phase 1's "sensible" loss recovered and "low" dead-feature fraction (L9); the tolerance of Phase 2a's KL-recovery sanity test (§6.5.4, L10); and Phase 4's "reproduce published activation behavior" (L13). Phase 3's gate has no rule yet for point estimates or interval bounds (S14, L12). Nor does §11 say how often a failed go/no-go may be re-run "after a reasonable effort", or how the failed runs are reported.
  - Settled by: each layer that owns a go/no-go commits a pre-registration file, with its hash, before any run, as L9 already plans. The file holds the numbers, the rule for estimates and how many runs the gate allows.
  - When: L7, L9, L10, L11, L12 and L13.

## Agent interface and community use (owner, 2026-12-10)

The proposals behind these are in `docs/agent-interface.md`.

- **U1.** Is there an agent interface? The proposal is a skill (a SKILL.md that drives the CLI) first, then an MCP server, `brightfield mcp`. Goose, DeepSeek Harness and Claude Code all load SKILL.md files and MCP servers, but no default skills folder is scanned by all three, so the SKILL.md is installed in each harness's folder. Its results carry their flags and §10.7's wording, not bare numbers.
  - Settled by: the owner's decision, after testing the skill in each harness in the note's table, starting with Goose and then DSH.
  - When: L13.
- **U2.** Does provenance record every run, including runs whose outputs are discarded, so that repeated attempts at a diff or a go/no-go can be counted? Open within it: who counts, what a count is keyed on, and where the record lives, since provenance belongs to each output (§B.7). Counting repeated go/no-go runs overlaps S23.
  - Settled by: the owner's decision, then provenance vectors.
  - When: L6.
- **U3.** A report that a diff made no calls could be read as "safe". What must such a report state, and must it give no verdict or single score? Open within it:
  - Which rate goes next to "no calls". One candidate: recall per variant type the mode can call, measured on held-back `planted-v1` cases (S22), with §10.2's note that real-model error rates may differ, and naming the types the mode can't call (`same-dict` can't call `INS`, §6.5).
  - Which unexplained part: a map's residual (§10.8), `same-dict`'s validity value (§6.5.1), or what the `PASS` variants leave of the KL divergence (§6.5.4).
  - What "no calls" means (no rows, or no `FILTER=PASS` rows), and what the rule forbids: a pass/fail statement about a model only, or also the per-row `FILTER` and the per-mode KL recovery SPEC already reports.
  - What a report says before any rate is measured, between L10 and L12.
  - Settled by: the owner's decision on the wording rule; the rates come from `planted-v1`. Depends on S22.
  - When: L10 for the rule, before Phase 2a reports its first calls; L12 for the rates.
- **U4.** Knockout ablates and steers features (§6.6) and is built in Phase 2a. A search of SPEC.md found none of the terms listed in the note's Dual use section. What do Brightfield's documentation and interfaces say about using knockout to remove a behaviour such as refusal, and does an agent interface expose steering?
  - Settled by: the owner's decision.
  - When: L10, before knockout is built; the agent interface's part with U1 at L13.

## Base and fast versions (owner, 2026-12-11)

SPEC v0.20 (§5.2) gives each numerical kernel of Brightfield's a base version, plain Rust on the CPU and never removed, and grades its fast versions against it, after CortenForge's soft-body code (`sim/L0/soft-explicit` and `sim/L0/gpu` in that repository). PR #9's review found the readings below, and the owner chose to decide them at L9 rather than in v0.20.

- **K1.** Which kernels have a base version, and how is a fast version graded against it? Undecided:
  - Which kernels: those Brightfield implements, or every kernel its results depend on. candle-mi 0.2.3 already has SAE encoding and decoding, TopK, AdamW and interventions, and attribution patching, which Brightfield implements, uses candle-mi's gradients (SPEC §11, Phase 4). Matching, the generator samplers, bootstrap resampling and `brightfield-formats`' hashing are also undecided; `brightfield-formats` may depend on no other Brightfield crate (§12). Phase 0's benchmark training step comes before `brightfield-kernels` exists.
  - What a fast output is compared with: the base version at f32 or at f64; and whether each phase starts from the base version's input or from the fast version's own earlier outputs. CortenForge's GPU test runs each executor's phases in order and compares the GPU at f32 with its CPU executor at f32 (`sim/L0/gpu/src/soft/tests/conformance.rs`).
  - The bar: a floor per kernel or per output, and an absolute or a relative distance. CortenForge's distance is relative (`sim/L0/gpu/src/soft/tests.rs`), and its bar of the larger of 1e-5 and twice the CPU's own distance between f32 and f64 applies only to contact outputs (`sim/L0/gpu/src/soft/tests/conformance.rs`). Also the bars for outputs that are indices or counts, and for fast versions below f32 such as bf16.
  - Whether the base version runs at both f64 and f32, and whether it shares code with its fast versions, such as a trait or the loop that runs a step's phases in order. CortenForge writes once the physics its CPU and GPU executors share (`sim/L0/soft-explicit/src/lib.rs`).
  - What a phase is for kernels that aren't training steps, such as encoding and statistics.
  - Which fixtures: whether some are held back from tuning, and how (compare S22).
  - Which backends a fast version must pass on, and how a change to one is checked when CI skips GPU tests (SPEC §12).
  - Where a fast version ends and a different method, graded by `brightfield bench`, begins: an approximate top-k, or faster but less exact arithmetic.
  - Which dependencies `brightfield-kernels` may have (candle, candle-mi, GPU crates, a thread pool), and a CI check of them.
  - Settled by: the owner's decision, on a recommendation, at the start of L9, with its numbers pre-registered alongside S23's.
  - When: Phase 1 (L9).

## Phase 3's hard gate and the review checkpoints (2026-12-12)

SPEC v0.23 (§11) makes Phase 3's go/no-go a hard gate and adds review checkpoint 3 (see the Decided entry above). PR #12's review found the readings below, which neither the text nor the owner's answers in that PR decide.

- **H1.** Does checkpoint 3 run again if the approach changes after it? Phase 4 waits for one run, on the code after checkpoint 3's fixes, in which both modes meet both bars. If that run fails, a reassessment may change the approach and rerun. §11 doesn't say whether checkpoint 3 reviews the changed code before Phase 4 starts, or whether a passing rerun is enough.
  - Settled by: the owner's decision, asked at the start of L12 (see the owner table).
  - When: L12.
- **H2.** Once Phase 4 has started, does a change that makes a mode fail one of Phase 3's bars on `planted-v1` reopen the hard gate? From Phase 3 on, §12 has every change to diffing or scoring re-run against `brightfield bench`, and says not to merge a change that reduces benchmark precision or recall without an explanation. §11 doesn't say whether the gate still applies once it has opened Phase 4.
  - Settled by: the owner's decision, asked at the start of L12 (see the owner table).
  - When: L12.
- **H3.** Which sections are "every section Phases 0–3 implement", which checkpoint 3 reviews (§11)? The phrase doesn't say whether, for example, §1–§4, §12–§16, Appendix C or `goodhart-gate`'s spec are in.
  - 2026-12-17 (SPEC v0.26; not from PR #12's review): until then the last example was `crates/goodhart-gate/SPEC.md`, a file of this repository. The gate's spec is now in the gate's own repository. Whether it is still a candidate is part of this question.
  - Settled by: the owner's decision, asked at the start of L12 (see the owner table).
  - When: L12.
- **H4.** May a later layer change sections that a review checkpoint has reviewed, with no checkpoint reviewing the change before the phase that builds them? §11 says "each part is reviewed before the first phase that builds it". `docs/plan-spec-fixes.md` runs checkpoint 1 at the end of L9, and L10 (Phase 2a statistics) then changes sections it reviewed; checkpoint 2 at the end of L10, and L11 (Phase 2b statistics) and L12 (truth sets) then change sections it reviewed; checkpoint 3 at the end of L12, and L13 (Phases 4–5) then changes Phase 4's sections, which it reviewed. Claude widened this question from PR #12's finding A12, which named checkpoints 3 and 1.
  - Settled by: the owner's decision, asked at the start of L9 (see the owner table).
  - When: L9, before checkpoint 1.
- **H5.** Do checkpoint 3, fixing its Critical and Major findings, and the run after those fixes count toward Phase 3's time box? Phase 3's estimate is weeks 16–21, and a phase that takes more than twice its estimate pauses and is re-scoped (§11). §11 places checkpoint 3 "at the end of Phase 3", and core formats 1.0, which waits for it, is one of Phase 3's bullets; Phase 3's acceptance names neither.
  - Settled by: the owner's decision, asked at the start of L12 (see the owner table).
  - When: L12.
- **H6.** Do checkpoints 1 and 2, and fixing their Critical and Major findings, count toward a phase's time box, and if so which phase's? §11 runs checkpoint 1 before Phase 2a, at the end of Phase 1 in P2a-1's decision, and checkpoint 2 before Phase 2b. Phase 1's estimate is weeks 3–7 and Phase 2a's is weeks 8–11; a phase that takes more than twice its estimate pauses and is re-scoped (§11). H5 asks the same for checkpoint 3. PR #13's review raised this one (finding R5).
  - Settled by: the owner's decision, asked at the start of L9 (see the owner table).
  - When: L9, before checkpoint 1.

## Left open by L4

- **P0-4b (L4). Tensor elements are hashed in row-major order (rule `dict.weights-hash`), but no vector can test it: operation `dict.weights-hash` takes each tensor's data as bytes, already in an order.**
  - Settled by: a test of the code that writes a dictionary, which hashes one whose tensor is held transposed in memory and compares the hash with the one recomputed from the written file.
  - When: Phase 1 (L9), when that code is written.
- **Identifiers that L5 composes (L4's two reviews).** Settled in L5 (SPEC v0.25), except where the training is recorded:
  - P3-12a: rule `id.planted-case-models`, which replaced `id.planted-model`, has vectors (`formats/testdata/id/model-ref.json`, the `planted-` vectors), and a planted model's `model_revision` is its shipped weights' hash.
  - The `model_short` collision between two planted models: a case's models are `a`, `b` and `sham` (L5's decisions, above); vector `planted-model-with-hyphen`. Other models can still share one (Left open by L5).
  - A model by reference: `models/` holds local model directories only (L5's decisions, above).
  - Where the training is recorded: with T2, in L6.
  - A synthetic model's `model_repo` and `model_revision`: rule `id.synthetic-model`, the `synthetic` vectors of `formats/testdata/id/model-ref.json`.

## Left open by L5

- **Rule `id.dict-ref-across-files` (P2a-8) has no vector.** Its vectors would validate the dictionaries an FVF header and a map manifest's `fq_replicate` name.
  - Settled by: vectors over FVF headers and map manifests' `fq_replicate` (`formats/pending.json` lists the rule).
  - When: L6 for map manifests, L10 for FVF headers.
- **§B.11.3's examples use short forms, which rule `id.fvf-short-forms` doesn't allow (L5's review, G6).**
  - Settled by: P2a-7b's bindings, which make them valid, or examples without short forms; the rule's vectors.
  - When: L10.
- **What a reader does with an ID whose hash scheme it doesn't implement.** Operation `id.parse-feature` gives the scheme's number and accepts any. Nor does rule `id.scheme-mark` say whether a writer recomputes a model's `rev7` under its own scheme or copies one computed under an older scheme.
  - Settled by: a decision, made with the one for a manifest's `hash_scheme` (with P2a-9), and its vectors.
  - When: L6.
- **A case built on a Hub model.** The owner's L5 option gives such a case a by-reference form when it is planned.
  - Settled by: the owner's decision when the case is planned, then vectors.
  - When: L12, with `planted-v1`.
- **The models of a circuit case, or of a feature-recovery case that isn't synthetic.** §B.12.1 gives every case's models as local model directories. Rules `id.planted-case-models` and `id.synthetic-model` derive the `model_short` and `model_repo` of a planted-difference case's models and of a synthetic case's generator from the package and case; no rule does so for other cases' models.
  - Settled by: a rule and its vectors.
  - When: L12 for feature-recovery cases, L13 for Phase 4's circuit cases.
- **P0-18's scope (rule `id.collision`).** What counts as one command's inputs, or one file or directory, has no vector: no code reads dictionary files yet.
  - Settled by: tests of the commands that read two dictionaries, `brightfield validate` and seed-replicate matching, each given two that collide.
  - When: Phase 1 (L9), when those commands are written.
- **What a planted case's `models/` may hold.** Rule `id.planted-case-models` gives a case three models, `a`, `b` and `sham`; no vector says whether all three are required, or whether other entries are allowed beside them, since nothing reads `models/` yet.
  - Settled by: vectors over case directories, with the package reader.
  - When: L12, with `planted-v1`.
- **Two models of different cases can share a `model_short`.** A synthetic case `c-a` and a planted case `c`'s model `a` both have `model_short` `c-a`, and so do two packages' planted cases with one case ID (§B.4.1). The owner's L5 option says no two models share one, which holds among one package's planted models. Whether a shared `model_short` matters isn't stated.
  - Settled by: the owner's decision, then vectors.
  - When: L12, with `planted-v1`.

## Expected revisits

Places where a later layer can reopen an earlier one. When one happens, the change goes through the earlier layer's vectors and version bump, inside the later PR.

- **N4 and P0-14, after 1.0.** N4 was decided in L3 (Decided, above): hashed JSON has no defaults, and adding a key to a hashed object changes the hash scheme. Before 1.0 that is allowed (decision 5). From 1.0 a scheme change is a MAJOR change of every format (§B.2), so a key added to a hashed object after 1.0 would need another rule: for example, that the key is left out when it has the value that reproduces the old behaviour. No vector can test such a rule until such a key exists.
- **Cy5.** If a statistics fix needs whole documents resampled, the chunking rule (L6) changes.
- **Cy6.** The normalization chosen for h_B (L10) changes what loss recovered on B means (L8). Resolved at L3: a dictionary holds no input normalization (P1-6a), so none is chosen for h_B.
- **Cy7.** If S9 leads to truths that are subspaces, calls may need several features, which reopens the FVF row model.
- **Cy8.** Phase 3 can change statistics defaults and FVF test and null names, so that vocabulary has to stay extensible within a MAJOR version.
- **Cy9.** Changing the `match` score (S5) reopens the evidence for Phase 1's default architecture and for FQ v0.
- **Cy10.** The measured cost of a `B_rest` run (review C-2) may force a redesign of the null, which changes the FVF `null` key and S13.
- **Cy11.** Whether the Phase 2b go/no-go is valid can only be checked at L12 (S4).
- **N9 and P3-12, from L7.** The dependency analysis ties P3-12a with N9 (L4), and P3-12b, to v0.14's determinism rule (its line 338). SPEC v0.20's §7.4 replaces that rule with a measurement in Phase 0 (L7), so L4 decided N9 before the measurement (Decided, above), and L7's result can reopen it. Also from L7: if a CPU result depends on its thread count, provenance (§B.7) doesn't record the thread count yet.
