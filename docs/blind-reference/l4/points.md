# What each of the L4 blind writer's readings became

The writer listed 52 points in `readings/`, each with two or three readings and an input on which they differ. Each point's input, and each candidate vector and invalid-input file below, was run through both runners: 116 inputs, with 0 disagreements. A vector named without a file is in the file of the operation the point names, or, for a point on rule `json.canonical`, in `provenance/config-hash`, under `formats/testdata/`. "New" marks a vector or file added for the point.

## `readings/B.3.md`

| Point | What it became |
|---|---|
| `json.integer` 1, leading zero or plus sign | Not JSON, so §B.13 rejects such a file before its inputs are read: `json--leading-zero.json` (L1). An input file can't hold it; as text, `json/read-integer` `leading-zero` and `plus-sign` (L2) and `minus-leading-zero` (L3) decide it. |
| `json.integer` 2, `true` or `1.0` as a dimension | New `input--generator-hash-dimension-true.json`; `1.0` in a file: `number--fraction-zero.json` (L2) |
| `json.integer` 3, big integer and `-0` in hashed JSON | New `provenance/config-hash` `numbers-rounded` |
| `json.canonical` 1, a scalar's depth | `id/generator-hash` `deeper-than-32`, a scalar at depth 33 |
| `json.canonical` 2, whether a member's name adds a level | New `objects-32-deep` |
| `json.canonical` 3, names equal once unescaped | New `names-equal-once-unescaped` |
| `json.canonical` 4, a pair of escaped surrogates | New `surrogate-pair` |
| `json.canonical` 5, above the largest f64 but rounding to it | New `rounds-down-to-f64-max` |
| `json.canonical` 6, U+FEFF before the text | New `byte-order-mark` |
| `json.canonical` 7, carriage returns | New `carriage-returns` |
| `json.canonical` 8, Unicode normalization | New `precomposed-and-decomposed-names` |
| `json.canonical` 9, hex digits of a control escape | New `control-escape` |
| `json.canonical` 10, order of names | New `names-sorted-by-utf-16` |
| `json.canonical` 11, escaped solidus | New `escaped-solidus` |
| `json.canonical` 12, ECMAScript numbers | New `numbers-written-as-ecmascript-does` |
| `hash.file-set` 1, no files | `output/content-hash` `empty` |
| `hash.file-set` 2, what is hashed for each file | `output/content-hash` `store`; a vector without files, such as `empty`, doesn't decide it. `tests/readings.rs` also checks that hex digests give other hashes. |
| Directories 1, `data` on a link to a file | `output/content-hash` `link-to-file-followed`, `id/local-weights-hash` `links-to-files`; new `input--content-hash-link-without-data.json` |
| Directories 2, an empty path | New `input--content-hash-empty-path.json`, `-empty-name.json`, `-dot-name.json` and `-dot-dot-name.json` |
| Directories 3, NUL or backslash in a name | Backslash: new `output/content-hash` `name-with-backslash`. NUL: no vector. Both runners accept a name holding U+0000, as the text allows, but no filesystem holds one, so `tests/files_on_disk.rs` couldn't build the vector. |
| Directories 4, a parent listed after its child | New `output/content-hash` `parent-listed-after-child` |
| Directories 5, `data` empty | `id/local-weights-hash` `empty-files` |

## `readings/B.4.md`

| Point | What it became |
|---|---|
| `id.local-weights-hash` 1, the path hashed | Every accepted vector, for example `single-file` |
| `id.local-files` 1, an entry with an identity file's name that isn't a file | `directory-named-safetensors`, `broken-link-index` |
| `id.local-files` 2, entries that aren't checked | New `non-identity-entries-not-checked`; `broken-link-elsewhere`, `subdirectories-left-out` |
| `id.local-files` 3, the name `.safetensors` | New `dot-safetensors-link-left-out`; `only-dot-safetensors` |
| Operation `id.local-weights-hash` 1, invalid input before a refusal | New `input--local-weights-hash-no-parent-no-config.json` |
| `id.generator-hash` 1, where the JSON goes | `compact`; a vector without tensors, such as `no-tensors`, doesn't decide it |
| `dict.weights-hash` 1, rank 0 | New `id/generator-hash` `rank-0-tensor`; `dict/weights-hash` `rank-0-tensor` (L3) |
| `dict.weights-hash` 2, no count of tensors | Every accepted vector; new `no-tensors` |
| `dict.weights-hash` 3, NaN and `-0.0` in the data | New `non-finite-bytes-hashed` |
| Operation `id.generator-hash` 1, text that isn't an object | New `text-not-an-object` |
| Operation `id.generator-hash` 2, dtypes | New `bf16-tensor` and `input--generator-hash-f64.json` |
| Operation `id.generator-hash` 3, a zero dimension after huge ones | New `zero-dimension-after-huge-ones` |
| Operation `id.generator-hash` 4, no tensors, an empty name | New `no-tensors` and `empty-name` |
| Operation `id.generator-hash` 5, too little data | New `input--generator-hash-data-short.json` and `input--generator-hash-data-short-text-not-json.json` |

## `readings/B.5.md`

| Point | What it became |
|---|---|
| `output.content-hash` 1, which entries "directly in the directory" covers | `dot-entries-left-out` (holds `shards/.DS_Store`), `nested-manifest-hashed`. The text now says "every entry, at any depth, whose name starts with `.`". |
| `output.content-hash` 2, entries left out aren't checked | `manifest-is-a-directory`, `dot-entries-left-out`; new `left-out-links-not-checked` |
| `output.content-hash` 3, empty directories | `empty-directories-add-nothing`, `empty`, `only-manifest` |
| `output.content-hash` 4, a link's path | `link-to-file-followed` |
| Operation `output.content-hash` 1, entries under a link to a directory | New `input--content-hash-parent-is-a-link.json` and `input--content-hash-parent-is-a-left-out-link.json`; with nothing under it, `link-to-directory-refused` |

## `readings/B.7.md`

| Point | What it became |
|---|---|
| `provenance.config-hash` 1, any object | `empty-object`; new `environment-variable-name` |
| Operation `provenance.config-hash` 1, how numbers are read | New `numbers-rounded` |
| Operation `provenance.config-hash` 2, text that isn't JSON | `not-json` |

## `readings/B.9.md`

| Point | What it became |
|---|---|
| `comparability.tokenizer-sections` 1, what a section may hold | `empty-object`, `section-holds-a-string` |
| `comparability.tokenizer-sections` 2, absent or null, and only top-level members | `absent-section-is-null`; new `nested-member-not-a-section` |
| `comparability.tokenizer-hash` 1, `json.canonical` outside the sections | `duplicate-key-outside-sections` |
| `comparability.tokenizer-hash` 2, where depth is counted | New `depth-32-in-a-section` and `deeper-than-32-outside-sections`, the second replacing a vector of that name that held 32 levels (README) |
| Operation `comparability.tokenizer-hash` 1, how numbers are read | `big-integer-rounded` |
| Operation `comparability.tokenizer-hash` 2, the text `null` | New `null` |

## `readings/later.md`

| Point | What it became |
|---|---|
| 1, zero with an exponent above 308 | New `provenance/config-hash` `zero-with-huge-exponent` |
| 2, U+007F and U+0080 to U+009F | New `delete-and-c1-controls-as-themselves` |
