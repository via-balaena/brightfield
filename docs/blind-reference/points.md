# The blind writer's reading points, and what each became

One row per point in `readings/`. A vector is `file/id` under `formats/testdata/`, and a file under `invalid-vectors/` is in `formats/invalid-vectors/`. Where a point gives two inputs, each is listed by its letter. Generated from the comparison's working files when the vectors were added; `cargo xtask` doesn't check it.

| File | Heading | Point | What it became |
|---|---|---|---|
| B.2 | `rule:version.syntax` | 1: Version `0.0` | new vector `version/check/zero-zero-is-well-formed` |
| B.2 | `rule:version.syntax` | 2: Leading or trailing whitespace and non-ASCII digits | already a vector with this input: `version/check/leading-space` |
| B.2 | `rule:version.zero-major-exact` | 1: Scope of "while MAJOR is `0`" for multi-version readers | new vector `version/check/zero-major-with-a-one-major-implemented` |
| B.2 | `rule:version.same-major-any-minor` | 1: Accepting both older and newer MINOR versions when MAJOR >= 1 | new vector `version/check/newer-minor-of-an-implemented-major` |
| B.2 | `rule:version.reject-unsupported` | 1: Malformed `file` when `implemented` implements no matching versions | new vector `version/check/malformed-with-nothing-implemented` |
| B.2 | Operation `version.check` | 1: Malformed version string inside `implemented` | an existing vector separates the same readings: `invalid-vectors/input--implemented-leading-zero.json` |
| B.2 | Operation `version.check` | 2: Empty `implemented` array | an existing vector separates the same readings: `version/check/nothing-implemented` |
| B.2 | Operation `version.check` | 3: Duplicate entries in `implemented` | new vector `version/check/implemented-twice` |
| B.3 | `rule:json.integer` | 1: Leading zeros and explicit plus signs | 1a: already a vector with this input: `json/read-integer/leading-zero`; 1b: already a vector with this input: `json/read-integer/plus-sign`; 1c: new vector `json/read-integer/minus-leading-zero` |
| B.3 | `rule:json.integer` | 2: Numerically integral values written with fraction or exponent | 2a: already a vector with this input: `json/read-integer/fraction`; 2b: new vector `json/read-integer/exponent-zero` |
| B.3 | `rule:json.canonical` | 1: How nesting depth is counted | 1a: new vector `json/canonicalize/scalar-at-depth-33`; 1b: new vector `json/canonicalize/empty-array-at-depth-32` |
| B.3 | `rule:json.canonical` | 2: Duplicate member names via character escapes vs Unicode normalization | 2a: already a vector with this input: `json/canonicalize/duplicate-names-one-escaped`; 2b: new vector `json/canonicalize/precomposed-and-decomposed-names` |
| B.3 | `rule:json.canonical` | 3: UTF-16 code unit sorting vs Unicode code point sorting of object keys | new vector `json/canonicalize/names-above-the-surrogates-and-beyond-the-bmp` |
| B.3 | `rule:json.canonical` | 4: Numbers that underflow to zero in `f64` | new vector `json/canonicalize/minus-underflow` |
| B.3 | `rule:json.canonical` | 5: Hex digit case for control-character escapes and escaping of `/` | 5a: new vector `json/canonicalize/control-escape-uppercase-in`; 5b: new vector `json/canonicalize/escaped-solidus-and-delete` |
| B.3 | `rule:json.f32-exact` | 1: Promoting `f32` to exact `f64` before formatting vs shortest `f32` round-trip | already a vector with this input: `json/format-number/f32-one-tenth` |
| B.3 | `rule:json.hashed-object` | 1: Precedence when an object both lacks/malforms a defined key and has an unknown key | an existing vector separates the same readings: `dict/check-encoder/unknown-key-and-missing-key` |
| B.3 | `rule:json.hashed-object` | 2: Unknown keys inside a nested object of a hashed object | new vector `synth/check/exponential-with-unknown-key` |
| B.3 | Operation `json.canonicalize` | 1: Leading U+FEFF character in `text` | already a vector with this input: `json/canonicalize/byte-order-mark` |
| B.3 | Operation `json.format-number` | 1: Malformed `bits` string (invalid input vs `reject`) | 1a: new invalid file `invalid-vectors/input--format-number-uppercase.json`; 1b: new invalid file `invalid-vectors/input--format-number-four-digits.json` |
| B.3 | Operation `json.format-number` | 2: Negative zero bit patterns | 2a: already a vector with this input: `json/format-number/f32-minus-zero`; 2b: already a vector with this input: `json/format-number/minus-zero` |
| B.3 | Operation `json.read-integer` | 1: Leading or trailing whitespace in `text` | 1a: an existing vector separates the same readings: `json/read-integer/leading-space`; 1b: an existing vector separates the same readings: `json/read-integer/trailing-space` |
| B.4 | `rule:id.name` | 1: Trailing or consecutive `.` and `-` characters | new vector `id/package-ref/name-ending-in-hyphen` |
| B.4 | `rule:id.number` | 1: Upper bound `2^53 - 1` vs `u32` (`2^32 - 1`) for layer, seed, index, and width | new vector `id/parse-feature/width-and-index-above-u32` |
| B.4 | `rule:id.model-ref` | 1: All-zero `rev7` | new vector `id/parse-feature/rev7-all-zeros` |
| B.4 | `rule:id.model-short-from-repo` | 1: Non-ASCII uppercase or accented letters | new vector `id/model-short/precomposed-uppercase-e-acute` |
| B.4 | Operation `id.model-short` | 1: Prefix of `repo` before the last `/` | new vector `id/model-short/empty-owner` |
| B.4 | `rule:id.rev7-from-revision` and Operation `id.rev7` | 1: Commit hashes of other lengths or uppercase hex | new vector `id/rev7/seven-hex-digits` |
| B.4 | `rule:id.dict-id` | 1: Hyphens inside an unknown `arch` | new vector `id/parse-feature/hyphen-inside-arch` |
| B.4 | `rule:id.arch` | 1: Single-character `arch` | new vector `id/parse-feature/one-letter-arch` |
| B.4 | `rule:id.width` | 1: `<n>k` where `n <= 2^53 - 1` but `n * 1024 > 2^53 - 1` | new vector `id/parse-feature/k-width-above-the-integer-limit` |
| B.4 | `rule:id.width` | 2: `"0k"` as a width | new vector `id/parse-feature/zero-k-width` |
| B.4 | `rule:id.hash12` | 1: Uppercase hex in `hash12` | an existing vector separates the same readings: `id/parse-feature/hash12-uppercase` |
| B.4 | `rule:dict.weights-hash` and Operation `dict.weights-hash` | 1: Rank-0 scalar tensor (`shape: []`) | new vector `dict/weights-hash/rank-0-tensor` |
| B.4 | `rule:dict.weights-hash` and Operation `dict.weights-hash` | 2: Zero-sized tensor with large non-zero dimensions | new vector `dict/weights-hash/zero-dimension-after-huge-ones`; the Rust disagreed before its fix |
| B.4 | `rule:dict.weights-hash` and Operation `dict.weights-hash` | 3: Empty `tensors` array or empty tensor `name` | 3a: new vector `dict/weights-hash/empty-encoder-no-tensors`; 3b: new vector `dict/weights-hash/empty-name` |
| B.4 | `rule:dict.weights-hash` and Operation `dict.weights-hash` | 4: `encoder` in `--compute` breaking `rule:json.canonical` | no vector: a vector file's depth limit rejects the file first |
| B.4 | `rule:id.feature` | 1: Identical model references in a two-model feature ID | new vector `id/parse-feature/same-model-twice` |
| B.4 | `rule:id.site`, `rule:id.site-reserved`, and `rule:hook.synthetic` | 1: Hook `synthetic` with non-zero layer (such as `1.synthetic`) | new vector `id/parse-feature/synthetic-at-layer-1` |
| B.4 | `rule:id.site`, `rule:id.site-reserved`, and `rule:hook.synthetic` | 2: Malformed layer number in `<digits>.<hook>` (such as `01.resid_post` or `9007199254740992.resid_post`) | an existing vector separates the same readings: `id/parse-feature/layer-leading-zero` |
| B.4 | `rule:id.site`, `rule:id.site-reserved`, and `rule:hook.synthetic` | 3: Single-letter hook in `<digits>.<hook>` with a malformed layer (such as `01.x`) | new vector `id/parse-feature/layer-leading-zero-unknown-hook` |
| B.4 | `rule:id.site`, `rule:id.site-reserved`, and `rule:hook.synthetic` | 4: Punctuation-only or non-name strings matching `[a-z0-9._-]+` in `rule:id.site-reserved` | new vector `id/parse-feature/site-underscore-only` |
| B.4 | `rule:id.index` | 1: Out-of-range `index >= width` combined with an unsupported `arch`, `hook`, or `site` | new vector `id/parse-feature/index-out-of-range-unknown-hook` |
| B.4 | Operation `id.parse-feature` | 1: Short form `:<index>` | new vector `id/parse-feature/index-only` |
| B.4 | `rule:id.package-ref` and Operation `id.parse-package-ref` | 1: Rejection object shape (no `reason` key) | new vector `id/package-ref/no-at-sign` |
| B.4 | `rule:id.package-ref` and Operation `id.parse-package-ref` | 2: Version checking in `id.parse-package-ref` | new vector `id/package-ref/version-zero-zero` |
| B.6 | `rule:dict.tensors` and Operation `dict.check-tensors` | 1: Whether `d_in` must equal `d_out` for `reconstruct`, `diff`, or `crosscode` | an existing vector separates the same readings: `dict/check-tensors/reconstruct-d-out-differs` |
| B.6 | `rule:dict.tensors` and Operation `dict.check-tensors` | 2: `crosscode` when `2 * d_in` exceeds `2^53 - 1` | new vector `dict/check-tensors/crosscode-twice-d-in-above-the-integer-limit` |
| B.6 | `rule:dict.tensors` and Operation `dict.check-tensors` | 3: Unknown `arch` or `objective` vs unknown `dtype` in `dict.check-tensors` | an existing vector separates the same readings: `invalid-vectors/input--check-tensors-unknown-arch.json` |
| B.6 | `rule:dict.encoder` and Operation `dict.check-encoder` | 1: Fractional or exponential JSON numbers for `k` inside `text` (such as `4.0` or `4e0`) | an existing vector separates the same readings: `dict/check-encoder/k-with-fraction-zero` |
| B.6 | `rule:dict.encoder` and Operation `dict.check-encoder` | 2: Malformed `k` present when `arch` is not `"topk"` | an existing vector separates the same readings: `dict/check-encoder/relu-with-bad-k` |
| B.6 | `rule:dict.encode-topk` | 1: Kept features with negative pre-activation `z_j < 0` | an existing vector separates the same readings: `dict/encode/topk-relu-after-selection` |
| B.6 | `rule:dict.encode-jumprelu` and `rule:dict.encode-batchtopk` | 1: Negative pre-activation exceeding a negative threshold (`threshold < z_j < 0`) | 1a: an existing vector separates the same readings: `dict/encode/jumprelu`; 1b: an existing vector separates the same readings: `dict/encode/batchtopk-negative-threshold` |
| B.6 | `rule:dict.encode-jumprelu` and `rule:dict.encode-batchtopk` | 2: Pre-activation equal to threshold (`z_j == threshold`) | an existing vector separates the same readings: `dict/encode/batchtopk` |
| B.6 | Operation `dict.encode` | 1: Whether `b_dec` is required when `subtract_b_dec` is `false` | new invalid file `invalid-vectors/input--encode-no-b-dec.json` |
| B.6 | Operation `dict.encode` | 2: `encoder` that `dict.check-encoder` rejects (invalid input vs `reject` result) | an existing vector separates the same readings: `invalid-vectors/input--encode-topk-without-k.json` |
| B.12 | `rule:synth.config` | 1: Relationship between `n_samples` and `samples_per_document` | new vector `synth/check/fewer-samples-than-one-document` |
| B.12 | `rule:synth.config` | 2: Integer tokens vs general JSON numbers on `seed` and `noise_std` | 2a: new vector `synth/check/seed-minus-zero`; 2b: new vector `synth/check/noise-std-minus-zero-integer` |
| B.12 | `rule:synth.config` | 3: Evaluating `noise_std >= 0`, `low <= high`, and `mean > 0` after vs before rounding to `f64` | new vector `synth/check/mean-underflows-to-zero` (`mean > 0` only); after the fresh review, `synth/check/low-and-high-equal-after-rounding` and `synth/check/noise-std-negative-underflows-to-zero` for the other two |
| B.12 | `rule:synth.config` | 4: Non-string vs unknown string values of `magnitude.kind` | 4a: an existing vector separates the same readings: `synth/check/kind-not-a-string`; 4b: new vector `synth/check/unknown-kind-with-underscore` |
| B.12 | `rule:synth.config` | 5: Unknown keys inside `magnitude` when `kind` is `"uniform"` or `"exponential"` | an existing vector separates the same readings: `synth/check/uniform-with-mean` |
| B.12 | `rule:synth.tensors` | 1: Tensor dtype `BF16` or lowercase `"f32"` | an existing vector separates the same readings: `synth/check/e-bf16`; Reading A also names a lowercase `f32`: new vector `synth/check/e-lowercase-f32` |
| B.12 | Operation `synth.check` | 1: Precedence when `generator.json` is `unsupported` and `tensors` is `malformed` | new vector `synth/check/unknown-key-and-no-tensors` |
| B.13 | Vector file format and reason codes | 1: Syntax of rule IDs in a vector's `rules` array | new invalid files `invalid-vectors/shape--rule-not-an-id.json` and `invalid-vectors/shape--rule-with-prefix.json`; both runners had accepted any string. Its third reading (segments start with a letter, or a fixed list of IDs): no vector, since `cargo xtask trace` rejects a vector citing an undefined rule and no defined ID has a segment starting with a digit |
| B.13 | Vector file format and reason codes | 2: Duplicate rule IDs inside one vector's `rules` array | new vector `version/vector-file-edge-cases/rules-repeated` |
| B.13 | Vector file format and reason codes | 3: Empty string `""` for `id` or `note` | new vector `version/vector-file-edge-cases/` with the empty `id` |
| B.13 | Vector file format and reason codes | 4: Type of `expected` in `shape` validation | no vector: a valid file that no result matches belongs in neither folder |
| B.13 | Vector file format and reason codes | 5: Boundary between `shape`, `op`, and `input` | new invalid file `invalid-vectors/input--input-not-an-object.json` |
| B.13 | Vector file format and reason codes | 6: Nesting depth counting in vector files | existing invalid file `invalid-vectors/depth--33.json` |
| B.13 | Vector file format and reason codes | 7: Byte-order mark vs U+FEFF inside strings | new vector `version/vector-file-edge-cases/note-zero-width-no-break-space` (raw bytes; `json/canonicalize/byte-order-mark` holds it as an escape) |
| B.13 | Vector file format and reason codes | 8: Unpaired surrogates in object keys and paired surrogate escapes | new vector `version/vector-file-edge-cases/note-paired-surrogate-escapes`; new invalid file `invalid-vectors/json--lone-surrogate-in-key.json` |
| B.13 | Vector file format and reason codes | 9: Negative zero `-0` in a vector file (`number` vs `json` vs accepted) | existing invalid file `invalid-vectors/number--negative-zero.json` |
| B.13 | Result matching | 10: Boolean vs integer equality (`true` vs `1`, `false` vs `0`) | no vector: a vector holding it must fail to match |
| later | `rule:id.feature` and Operation `id.parse-feature` (§B.4.3) | 1: Two-model dictionary references (without `:<index>`) | new vector `id/parse-feature/two-model-dictionary-reference` |
| later | `--compute` input parsing (`BRIEF.md` / §B.13) | 1: Non-`json.integer` numbers and duplicate keys inside `--compute` inputs | no vector: it is about the brief's `--compute` harness |
