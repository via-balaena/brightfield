# What each of the L5 blind writer's readings became

The writer listed 51 points in `readings/`, each with two or three readings and an input on which they differ. Each point's inputs, 86 in all, went through both runners: 0 disagree, and on each the Rust gives the result of the reading the writer chose. A vector named without a file is in the file of the operation the point names, or, for a point on a rule, in `id/parse-feature`, under `formats/testdata/`. "New" marks a vector or file added for the point; invalid-input files are in `formats/invalid-vectors/`. `check.py` computes `id/model-short`, `id/package-ref` and `version/check` with its own code, not `l5.py`'s, so after the fresh review Claude added vectors that reach `l5.py`'s, marked "added after the review", and after the second review more, marked "added after the second review".

## `readings/B.4.md`

| Point | What it became |
|---|---|
| `json.integer` 1, an integer outside the input's range | `input--format-feature-negative-layer.json`, `input--dict-id-width-zero.json` |
| `json.integer` 2, `true` and `false` as integers | New `input--dict-id-width-true.json` |
| `id.name` 1, a final or repeated `.` or `-` | `id/model-short` `trailing-dot`, `two-replaced-in-a-row`; `id/model-ref` `local-name-ending-in-dots`, and, added after the review, `local-name-double-hyphen` and `id/parse-feature` `model-short-double-hyphen` |
| `id.name` 2, a name of digits only | `id/model-short` `digits`; added after the review: `id/model-ref` `local-name-digits-only`, `id/parse-feature` `model-short-digits-only` |
| `id.name` 3, a final newline | `model-short-with-trailing-newline`; `id/package-ref` `name-with-trailing-newline` |
| `id.name` 4, a length limit | `id/model-short` `thousand-characters`; added after the review: `id/model-ref` `local-name-300-characters`; added after the second review: `id/parse-feature` `model-short-300-characters` |
| `id.number` 1, the `n` of `<n>k` above (2^53 − 1) / 1,024 | `k-width-above-the-integer-limit`, `width-two-to-the-53-k`; `width-largest-k` accepted |
| `id.number` 2, `0` as a scheme or a width | `scheme-zero`; `width-zero-k`, `zero-k-width` |
| `id.number` 3, digits other than ASCII | `seed-arabic-indic-digits` |
| Malformed or unsupported 1, an identifier that is both | `malformed-wins-over-undefined-hook`, `index-out-of-range-unknown-hook` |
| Malformed or unsupported 2, a scheme other than 5 | `scheme-4`, `scheme-6` |

## `readings/B.4.1.md`

| Point | What it became |
|---|---|
| `id.model-ref` 1, a `rev7` in uppercase or longer | `rev7-uppercase`, `rev7-eight` |
| `id.model-short-from-repo` 1, lowercasing ASCII only | `id/model-short` `kelvin-sign`, `dotted-capital-i`; added after the review: `id/model-ref` `hub-kelvin-sign` |
| `id.model-short-from-repo` 2, one `-` for each code point | `id/model-short` `emoji-last`, `two-replaced-in-a-row`; added after the review: `id/model-ref` `hub-two-byte-character`; added after the second review, with the writer's own inputs: `id/model-ref` `hub-emoji-in-name`, `hub-two-replaced-in-a-row` |
| `id.model-short-from-repo` 3, no `/`, several, or a final one | `id/model-short` `no-slash`, `two-slashes`, `trailing-slash`; added after the review: `id/model-ref` `hub-repo-two-slashes`, `hub-backslash-in-repo`; added after the second review: `id/model-ref` `hub-repo-trailing-slash` |
| `id.rev7-from-revision` 1, a commit ID of zeros | New `id/model-ref` `hub-revision-all-zeros` |
| `id.local-weights-hash` 1, a name ending in dots | New `id/model-ref` `local-name-ending-in-dots` |
| `id.synthetic-model` 1, `model_short` is the case ID alone | `id/model-ref` `synthetic` |
| `id.planted-model` (now `id.planted-case-models`) 1, a model other than `a`, `b` and `sham` | `id/model-ref` `planted-other-name`, `planted-uppercase-model` |
| Operation `id.model-ref` 1, a hash that isn't 64 lowercase hex | `input--model-ref-uppercase-hash.json`, `input--model-ref-hash-63.json` |
| Operation `id.model-ref` 2, an unknown `kind` | `input--model-ref-unknown-kind.json` |
| Operation `id.model-ref` 3, a Hub `repo` beside an alias | New `id/model-ref` `hub-empty-repo-with-alias`, `hub-repo-with-local-prefix`. SPEC.md writes `local:` and `bench:` only where §B.4.1 defines the `model_repo` that has them; no rule reads a model's kind from the prefix. |
| Operation `id.model-ref` 4, an empty alias | `id/model-ref` `hub-alias-empty` |

## `readings/B.4.2.md`

| Point | What it became |
|---|---|
| `id.scheme-mark` 1, a scheme other than 5, or `0` | `scheme-4`, `scheme-6`, `scheme-zero` |
| `id.dict-id-with-scheme` 1, `S` or `H` in uppercase | `seed-uppercase-s`, `scheme-uppercase-h` |
| `id.arch` 1, an underscore | `arch-underscore` |
| `id.width` 1, 1,048,576, and suffixes other than `k` | New `id/dict-id` `width-1024k`; in `id/parse-feature`, new `width-m-suffix`, and `width-multiple-without-k`, `width-uppercase-k` |
| `id.hash12` 1, uppercase | `hash12-uppercase` |
| `id.collision` 1, one dictionary twice | `id/check-collisions` `one-dictionary-twice` |
| Operation `id.dict-id` 1, an `arch` this appendix doesn't define | `input--dict-id-undefined-arch.json` |
| Operation `id.check-collisions` 1, IDs not checked, compared as strings | `id/check-collisions` `ids-not-well-formed`, `ids-differ-in-case` |
| Operation `id.check-collisions` 2, no dictionaries | `id/check-collisions` `none` |
| Operation `id.check-collisions` 3, a hash that isn't 64 lowercase hex | `input--check-collisions-uppercase-hash.json` |

## `readings/B.4.3.md`

| Point | What it became |
|---|---|
| `id.feature` 1, one model twice, or two models at `0.synthetic` | `same-model-twice`; new `two-models-synthetic` |
| `id.site` and `id.site-reserved` 1, which form a site has | Malformed: `layer-leading-zero`, `synthetic-at-layer-1`. Unsupported: new `site-one-layer-two-hooks` and `site-layer-dot-digit`, which have one `.` with digits before it |
| §B.4.4's hooks 1, `moe_block` | New `hook-moe-block` |
| `id.index` 1, an index equal to a width written `<n>k` | `index-equal-to-width` |
| `id.dict-ref-across-files` 1, a final `:` | `index-empty` |
| `id.short-form` 1, a leading zero, no `:`, a space, a sign | `id/resolve-short` `leading-zero`, `no-colon`, `leading-space`, `sign` |
| Operation `id.parse-feature` 1, an index out of range beside an unsupported part | `malformed-wins-over-reserved-site`, `index-out-of-range-unknown-hook` |
| Operation `id.format-feature` 1, the text is parsed, not each part | `id/format-feature` `hook-making-a-reserved-site` |
| Operation `id.format-feature` 2, no models, or three | `id/format-feature` `no-models`, `three-models` |
| Operation `id.format-feature` 3, width `0` written `0` or `0k` | No vector can separate them, as the writer says: operation `id.parse-feature` rejects both texts as malformed (`id/parse-feature` `width-zero`, `zero-k-width`), so `id.format-feature` gives malformed either way (`id/format-feature` `width-zero`). |
| Operation `id.resolve-short` 1, a binding with an index, or one that isn't accepted | `input--resolve-short-feature-as-binding.json`, `input--resolve-short-unsupported-binding.json`, `input--resolve-short-binding-without-scheme.json` |
| Operation `id.resolve-short` 2, a feature ID as the text | `id/resolve-short` `full-feature-id` |

## `readings/B.4.5.md`

| Point | What it became |
|---|---|
| `version.syntax` 1, a number above 4294967295 | `id/package-ref` `version-too-large`; `largest-version` accepted; added after the review: `id/model-ref` `planted-version-above-largest`, `planted-version-largest` |
| `version.syntax` 2, `0.0`, or three parts | `id/package-ref` `version-zero-zero`; `version/check` `three-components`; added after the review: `id/model-ref` `planted-version-zero`, `planted-version-three-parts` |
| `id.package-ref` 1, a version above `bench-package`'s | `id/package-ref` `planted` and `id/model-ref` `planted-a`, at `1.0` while `bench-package` is at 0.8 |
| `id.package-ref` 2, a space around it | `id/package-ref` `trailing-space`; added after the review: `id/model-ref` `planted-package-trailing-space`, `planted-package-trailing-newline` |

## `readings/later.md`

| Point | What it became |
|---|---|
| Operation `id.check-collisions` 4, a collision before an invalid entry | New `input--check-collisions-collision-then-bad-hash.json` |
| `id.site` 2, a hook of one letter | `layer-leading-zero-unknown-hook`, whose site is `01.x` |
