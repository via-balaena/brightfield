# Blind Reference Implementation Report

## Files Read
Pre-existing files read: `BRIEF.md`, `appendix-b.md` (no other pre-existing files or directories on this machine were opened, listed, or searched). During testing and verification, Python also read the files written below (`check.py`, `build_tests.py`, `readings/*.md`, `REPORT.md`, and `my-tests/`).

## Files Written
- Readings: `readings/B.2.md`, `readings/B.3.md`, `readings/B.4.md`, `readings/B.6.md`, `readings/B.12.md`, `readings/B.13.md`, `readings/later.md`.
- Implementation and test generator: `check.py`, `build_tests.py`, `REPORT.md`.
- Valid vectors (`my-tests/valid/`): `version-check.json`, `json-canonicalize.json`, `json-format-number.json`, `json-read-integer.json`, `id-model-short.json`, `id-rev7.json`, `dict-weights-hash.json`, `id-parse-feature.json`, `id-parse-package-ref.json`, `dict-check-tensors.json`, `dict-check-encoder.json`, `dict-encode.json`, `synth-check.json`.
- Invalid vectors (`my-tests/invalid/`): `depth--33.json`, `duplicate-id--same-id.json`, `duplicate-key--escaped.json`, `duplicate-key--top-level.json`, `input--bad-implemented.json`, `input--uppercase-bits.json`, `json--bad-utf8.json`, `json--trailing-comma.json`, `json--unpaired-surrogate.json`, `json--utf8-bom.json`, `number--float-one-point-zero.json`, `number--minus-zero.json`, `number--overflow.json`, `op--unknown.json`, `shape--bad-rule-id.json`, `shape--empty-vectors.json`, `shape--extra-key.json`. (A temporary `my-tests/compute/sample-version-check.json` file was also written and removed while testing `--compute`.)

## Readings Count by Rule and Operation
Counts below list reading points (each contrasting 2–3 interpretations):
- **§B.2:** `version.syntax`: 2; `version.zero-major-exact`: 1; `version.same-major-any-minor`: 1; `version.reject-unsupported`: 1; `version.hash-scheme-recorded`: 0; `version.check`: 3.
- **§B.3:** `json.integer`: 2; `json.canonical`: 5; `json.f32-exact`: 1; `json.hashed-object`: 2; `json.canonicalize`: 1; `json.format-number`: 2; `json.read-integer`: 1.
- **§B.4:** `id.name`: 1; `id.number`: 1; `id.model-ref`: 1; `id.model-short-from-repo`: 1; `id.model-short`: 1; `id.rev7-from-revision` / `id.rev7`: 1; `id.dict-id`: 1; `id.arch`: 1; `id.width`: 2; `id.hash12`: 1; `dict.weights-hash` (rule and op): 4; `id.feature`: 2 (including 1 in `later.md`); `id.site` / `id.site-reserved` / `hook.synthetic`: 4; `hook.resid-pre`, `hook.attn-out`, `hook.mlp-in`, `hook.mlp-out`, `hook.resid-post`, `hook.moe-block`: 0; `id.index`: 1; `id.parse-feature`: 1; `id.package-ref` / `id.parse-package-ref`: 2.
- **§B.6:** `dict.tensors` / `dict.check-tensors`: 3; `dict.encoder` / `dict.check-encoder`: 2; `dict.pre-activation`: 0; `dict.encode-relu`: 0; `dict.encode-topk`: 1; `dict.encode-jumprelu` / `dict.encode-batchtopk`: 2; `dict.encode`: 2; unexercised manifest/store rules: 0.
- **§B.12:** `synth.config`: 5; `synth.tensors`: 1; `synth.values`: 0; `synth.check`: 1.
- **§B.13 & CLI:** vector-file validation and matching: 10; `--compute` parsing: 1 (`later.md`).

## Unimplementable Items or Baseless Guesses
Nothing in the specification required for the 13 operations or §B.13 vector-file conformance was unimplementable, and nothing required a baseless guess. Every ambiguity had textual evidence supporting a reading (the closest calls being whether unknown keys inside `generator.json`'s nested `magnitude` object yield `unsupported` vs `malformed`, and whether §B.13 `shape` enforces the §B.13 rule-ID grammar on `rules` entries, both grounded in §B.3, §B.12.4, and §B.13).
