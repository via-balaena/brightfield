# Readings for Section B.4 (Identifiers)

This file covers the rules and operations in Section B.4 used by `id.local-weights-hash` and `id.generator-hash`: `rule:id.local-weights-hash`, `rule:id.local-files`, Operation `id.local-weights-hash`, `rule:id.generator-hash`, `rule:dict.weights-hash` (including the `tensors` input format from Operation `dict.weights-hash`), and Operation `id.generator-hash` (plus `rev7` from `rule:id.model-ref`, which unambiguously takes the first 7 lowercase hex characters of the 64-character hash). Other rules in Section B.4 (`id.name`, `id.number`, `id.model-short-from-repo`, `id.rev7-from-revision`, `id.planted-model`, `id.dict-id`, `id.arch`, `id.width`, `id.hash12`, `id.feature`, `id.site`, `id.site-reserved`, `id.index`, `hook.*`, `id.package-ref`) are not used by these two operations.

---

## `rule:id.local-weights-hash`

### Point 1: Path string hashed for each identity file
- **Quote:** "`rev7` is the first 7 hex characters of the model directory's **local weights hash**: the file-set hash (§B.3) of its identity files, each with its name as its path. `rule:id.local-weights-hash`"
- **Readings:**
  - **Reading A:** Each identity file's path in `rule:hash.file-set` is its bare filename directly in the model directory (for example `"config.json"` or `"model.safetensors"`), with no leading `"./"` or `"/"`.
  - **Reading B:** Paths are prefixed with `"./"` (such as `"./config.json"`).
- **Distinguishing input:** Operation `id.local-weights-hash` on a valid directory holding `config.json` and `model.safetensors`. Reading A hashes path `"config.json"` (length 11); Reading B hashes `"./config.json"` (length 13), giving a different `local_weights_hash`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). In Section B.3, a direct child entry's `path` has no `/` and `.` segments are forbidden; "its name as its path" literally means the bare filename.

---

## `rule:id.local-files`

### Point 1: Non-file entry named `model.safetensors.index.json` or `<name>.safetensors` when other valid identity files exist
- **Quote:** "**Identity files:** `config.json`, `model.safetensors.index.json` if there is one, and each file whose name ends in `.safetensors` and doesn't start with `.`, all directly in the model directory... The hash is refused when there is no `config.json` or no identity file ending in `.safetensors`, when an entry with an identity file's name resolves to anything but a file, or when an identity file's name isn't UTF-8. `rule:id.local-files`"
- **Readings:**
  - **Reading A:** The identity-file name forms directly in the model directory are `"config.json"`, `"model.safetensors.index.json"`, and any name ending in `".safetensors"` that does not start with `"."`. If any direct entry has one of those names and its resolved `kind` is not `"file"` (i.e. `"directory"`, `"missing"`, or `"other"`), the directory is refused (`{"outcome": "reject"}`), even if `config.json` and another valid `.safetensors` file are present.
  - **Reading B:** Because the first sentence says "`model.safetensors.index.json` if there is one, and each **file** whose name ends in `.safetensors`", an entry named `model.safetensors.index.json` or `extra.safetensors` of `kind: "directory"` or `kind: "missing"` is simply not counted as an identity file rather than refused, provided `config.json` and at least one regular `.safetensors` file exist.
- **Distinguishing input:** Operation `id.local-weights-hash` with `config.json` (`kind: "file"`), `a.safetensors` (`kind: "file"`), and `model.safetensors.index.json` (`kind: "directory", link: false`, or `b.safetensors` with `kind: "missing", link: true`). Reading A returns `{"outcome": "reject"}`; Reading B ignores the third entry and returns `{"outcome": "accept", ...}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The clause "when an entry with an identity file's name resolves to anything but a file" explicitly separates matching an identity file's *name* from checking whether that entry resolves to a *file*; under Reading B that clause would be dead text for optional index and extra shard names.

### Point 2: Broken links, directory symlinks, special files, and identity-like filenames on non-identity paths
- **Quote:** "`config.json`, `model.safetensors.index.json` if there is one, and each file whose name ends in `.safetensors` and doesn't start with `.`, all directly in the model directory. Nothing in a subdirectory, and no other file, is an identity file... The hash is refused when there is no `config.json` or no identity file ending in `.safetensors`, when an entry with an identity file's name resolves to anything but a file, or when an identity file's name isn't UTF-8. `rule:id.local-files`"
- **Readings:**
  - **Reading A:** Refusal checks apply exclusively to direct entries of the model directory (no `/` in `path`) whose name is `"config.json"`, `"model.safetensors.index.json"`, or `not startswith(".") and endswith(".safetensors")`. Any other direct entry (such as `"README.md"`, `".hidden.safetensors"`, or `"sub_link"` with `kind: "missing"`, `"other"`, or `"directory"` with `link: true`) and any entry inside a subdirectory (such as `"sub/config.json"` with `kind: "missing", link: true`) is completely ignored.
  - **Reading B:** Broken symlinks, directory symlinks, or `other` entries anywhere in the directory—or entries in subdirectories whose basename matches `config.json` or `*.safetensors`—cause refusal (analogous to `output.content-hash`).
- **Distinguishing input:** Operation `id.local-weights-hash` with valid `config.json` and `model.safetensors` files plus `{"path": ".hidden.safetensors", "kind": "missing", "link": true}`, `{"path": "pipe", "kind": "other", "link": false}`, `{"path": "sub", "kind": "directory", "link": false}`, and `{"path": "sub/config.json", "kind": "missing", "link": true}`. Reading A returns `{"outcome": "accept", ...}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Unlike `rule:output.content-hash`, `rule:id.local-files` explicitly restricts its scope to identity files "all directly in the model directory. Nothing in a subdirectory, and no other file, is an identity file", and restricts refusal to "an entry with an identity file's name".

### Point 3: A direct entry named literally `".safetensors"`
- **Quote:** "each file whose name ends in `.safetensors` and doesn't start with `.`"
- **Readings:**
  - **Reading A:** The 12-character filename `".safetensors"` starts with `"."`, so it fails "doesn't start with `.`" and is not an identity file (ignored whether it is a file, directory, or broken link).
  - **Reading B:** Treating `".safetensors"` as a malformed shard name that causes refusal, or matching `endswith(".safetensors")` before checking `startswith(".")`.
- **Distinguishing input:** Operation `id.local-weights-hash` with valid `config.json` and `w.safetensors`, plus `{"path": ".safetensors", "kind": "missing", "link": true}` (or only `config.json` and `{"path": ".safetensors", "kind": "file", "link": false, "data": "00"}`). Reading A accepts the first (ignoring `".safetensors"`) and rejects the second (no non-dot `.safetensors` file); Reading B does the opposite on at least one of them.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The conjunction "ends in `.safetensors` and doesn't start with `.`" directly excludes `".safetensors"`.

---

## Operation `id.local-weights-hash`

### Point 1: `{"invalid_input": true}` versus `{"outcome": "reject"}` on directory structure violations
- **Quote:** "Operation `id.local-weights-hash` (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "local_weights_hash": …, "rev7": …}`... or `{"outcome": "reject"}` when rule `id.local-files` refuses the directory."
- **Readings:**
  - **Reading A:** If the input object does not have sole key `"entries"` or `"entries"` breaks any invariant of Section B.3's directory definition (e.g. duplicate `path`, missing non-link parent directory entry, `kind: "missing"` with `link: false`, `data` present on non-file or absent on file, odd-length or uppercase hex `data`, empty/`"."`/`".."` path segment), it is not valid input for the operation and yields `{"invalid_input": true}`—even if the directory also lacks `config.json`. Only valid Section B.3 directories refused by `rule:id.local-files` yield `{"outcome": "reject"}`.
  - **Reading B:** Returning `{"outcome": "reject"}` when `config.json` is absent without first validating all non-identity entries in `entries` against Section B.3.
- **Distinguishing input:** `{"entries": [{"path": "sub/x", "kind": "file", "link": false, "data": ""}]}` (missing parent directory `"sub"` AND missing `config.json`). Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Section B.13 defines invalid input as "an `input` that isn't valid input for the operation", and `id.local-weights-hash` requires `entries` to be "a directory (§B.3)" as its input precondition.

---

## `rule:id.generator-hash`

### Point 1: Placement and framing of `generator.json`'s canonical JSON in the weights hash
- **Quote:** "the **generator hash**: the weights hash of §B.4.2 computed over the tensors of `embedding.safetensors`, with the canonical JSON of `generator.json` in place of the `encoder`'s. `rule:id.generator-hash`"
- **Readings:**
  - **Reading A:** Exactly as in `rule:dict.weights-hash`, all tensor records are hashed first in UTF-8 byte order of tensor `name`, and then the UTF-8 byte length (u64 little-endian) and UTF-8 bytes of `generator.json`'s canonical JSON are appended at the end.
  - **Reading B:** Hashing `generator.json`'s canonical JSON before the tensors (matching the parameter order `text`, `tensors` in Operation `id.generator-hash`) or omitting the u64 byte-length prefix.
- **Distinguishing input:** Operation `id.generator-hash` with `text` set to `'{}'` and one F32 tensor `{"name": "E", "dtype": "F32", "shape": [1], "data": "00000000"}`. Reading A appends `u64_le(2) || b"{}"` after tensor `"E"`; Reading B produces a different SHA-256 digest.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). "in place of the `encoder`'s" substitutes `generator.json`'s canonical JSON into the exact position `encoder` occupies in `rule:dict.weights-hash`.

---

## `rule:dict.weights-hash`

### Point 1: Rank-0 scalar tensors (`shape: []`)
- **Quote:** "the rank (u64 little-endian); each dimension (u64 little-endian); the data's byte length (u64 little-endian) and its raw little-endian bytes" and (in Operation `dict.weights-hash`) "`shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits... as many bytes as the shape and dtype require."
- **Readings:**
  - **Reading A:** `shape: []` is a valid rank-0 scalar tensor whose element count is the empty product `1`, requiring 4 bytes (8 hex digits) for `F32` and 2 bytes (4 hex digits) for `BF16`, and hashing `rank = 0` followed by zero dimension u64 values.
  - **Reading B:** Treating `shape: []` as having 0 elements (`data: ""`), or rejecting rank-0 tensors as invalid input (`{"invalid_input": true}`).
- **Distinguishing input:** Operation `id.generator-hash` with `text` set to `'{}'` and `tensors` set to `[{"name": "s", "dtype": "F32", "shape": [], "data": "0000803f"}]`. Reading A accepts and computes the hash; Reading B returns `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). "`shape`, an array of integers from 0 to 2^53 − 1" allows an empty array (rank 0), and in tensor algebra and safetensors a rank-0 tensor has `prod([]) = 1` element.

### Point 2: No tensor-count prefix in the hashed byte stream
- **Quote:** "Sort tensor names by their UTF-8 bytes. For each tensor, append, in order: the name's byte length (u64 little-endian) and bytes; the dtype name's byte length (u64 little-endian) and bytes; the rank (u64 little-endian); each dimension (u64 little-endian); the data's byte length (u64 little-endian) and its raw little-endian bytes... Then append the byte length (u64 little-endian) and bytes of the canonical JSON... Nothing else is hashed. `rule:dict.weights-hash`"
- **Readings:**
  - **Reading A:** No tensor count is hashed before the per-tensor records. (Note: even with `tensors: []`, only the u64 byte length and bytes of the canonical JSON are hashed.)
  - **Reading B:** Prepending the number of tensors as a u64 little-endian integer.
- **Distinguishing input:** Operation `id.generator-hash` with `text` set to `'{}'` and `tensors: []`. Reading A hashes `u64_le(2) || b"{}"` (10 bytes total); Reading B hashes 18 bytes and yields a different digest.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The rule enumerates every field and concludes "Nothing else is hashed."

### Point 3: Raw floating-point bit patterns (`NaN`, infinities, `-0.0`) inside tensor `data`
- **Quote:** "the data's byte length (u64 little-endian) and its raw little-endian bytes, with the elements in row-major order (the last index varies fastest)."
- **Readings:**
  - **Reading A:** `data` is hashed strictly as opaque raw bytes of the required byte length, without decoding floats, rejecting `NaN` or `±Infinity`, or canonicalizing `-0.0` or `NaN` bit patterns.
  - **Reading B:** Rejecting non-finite float elements (`NaN`, `±Infinity`) or normalizing `-0.0` / `NaN` payloads before hashing.
- **Distinguishing input:** Operation `id.generator-hash` with `text` set to `'{}'` and one `F32` tensor of shape `[2]` with `data: "000000800000c07f"` (`-0.0f32` and quiet `NaN`). Reading A accepts and hashes those exact 8 bytes; Reading B rejects or alters the bytes.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Unlike JSON numbers, tensor payloads are explicitly specified as "raw little-endian bytes", and `id.generator-hash` does not check `synth.values`.

---

## Operation `id.generator-hash`

### Point 1: Whether `text` must parse to a JSON object or any canonicalizable JSON value
- **Quote:** Section B.4.1: "Operation `id.generator-hash` (§B.13): the input is an object with exactly two keys: `text`, a string holding the text of `generator.json`; and `tensors`, as in operation `dict.weights-hash` (§B.4.2). The result is `{"outcome": "reject"}` when the text isn't JSON or breaks rule `json.canonical`, with numbers read as operation `json.canonicalize` reads them; otherwise `{"outcome": "accept", "generator_hash": …, "rev7": …}`, the generator hash as 64 lowercase hex characters and its first 7. The operation checks neither rule `synth.config` nor rule `synth.tensors`." (Compare Section B.3 `rule:json.hashed-object`: "the objects whose contents this appendix hashes, the `encoder` of a dictionary (§B.6.3) and a synthetic generator's `generator.json` (§B.12.4)", Section B.7 `provenance.config-hash`: "when the text isn't JSON, breaks rule `json.canonical`, or isn't an object", and Section B.9 `comparability.tokenizer-hash`: "when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object".)
- **Readings:**
  - **Reading A:** Operation `id.generator-hash` accepts **any** JSON value in `text` that passes `json.canonicalize` (including `"[]"`, `"42"`, `"true"`, `"null"`, or a quoted JSON string literal such as `'"s"'`), hashing its canonical JSON bytes in the `encoder` slot. Being a JSON object is part of `rule:synth.config` (and `rule:json.hashed-object`, checked by `synth.check`), which `id.generator-hash` explicitly does not check.
  - **Reading B:** Operation `id.generator-hash` rejects non-object JSON values (such as `"[]"` or `"42"`) with `{"outcome": "reject"}`, on the view that `generator.json` stands in place of `encoder` (an object) and is a `json.hashed-object`.
- **Distinguishing input:** Operation `id.generator-hash` with `{"text": "[]", "tensors": []}`. Reading A returns `{"outcome": "accept", ...}` (hashing `u64_le(2) || b"[]"`); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Across every `text`-taking operation in the appendix (`json.canonicalize`, `id.generator-hash`, `dict.check-encoder`, `provenance.config-hash`, `comparability.tokenizer-hash`, `synth.check`), whenever an operation rejects non-objects, the author explicitly writes "when the value isn't an object" or "or isn't an object", or invokes `rule:synth.config`. Operation `id.generator-hash` deliberately omits "or isn't an object", writes an exhaustive "when the text isn't JSON or breaks rule `json.canonical`...; otherwise `{"outcome": "accept", ...}`", and adds "The operation checks neither rule `synth.config` nor rule `synth.tensors`."

### Point 2: `BF16` and other `dtype` strings in `tensors`
- **Quote:** "and `tensors`, as in operation `dict.weights-hash` (§B.4.2)... The operation checks neither rule `synth.config` nor rule `synth.tensors`." alongside Operation `dict.weights-hash`: "`dtype`, `F32` or `BF16`" and `rule:synth.tensors`: "`embedding.safetensors`: exactly two tensors, both `F32`".
- **Readings:**
  - **Reading A:** Both `"F32"` and `"BF16"` are valid `dtype` values in `id.generator-hash` and are accepted (even mixed across tensors), while any other `dtype` string (such as `"F64"`, `"I32"`, or lowercase `"f32"`) is not valid input for the operation and returns `{"invalid_input": true}`.
  - **Reading B:** `"BF16"` is rejected (or invalid input) because `embedding.safetensors` in `rule:synth.tensors` only uses `F32`.
  - **Reading C:** Other safetensors dtype names like `"F64"` are valid input and return `{"outcome": "reject"}` rather than `{"invalid_input": true}`.
- **Distinguishing input:** (1) `{"text": "{}", "tensors": [{"name": "x", "dtype": "BF16", "shape": [1], "data": "0000"}]}`: Reading A returns `{"outcome": "accept", ...}`; Reading B rejects or returns `{"invalid_input": true}`. (2) Same with `"dtype": "F64"` and 8 bytes of `data`: Reading A returns `{"invalid_input": true}`; Reading C returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Readings B and C). Line 77 imports `dict.weights-hash`'s `tensors` input schema (`F32` or `BF16`) and explicitly disables `rule:synth.tensors`, while `id.generator-hash`'s own `{"outcome": "reject"}` branch triggers solely on `text`.

### Point 3: Zero dimension combined with large dimensions in `shape`
- **Quote:** "`shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits... as many bytes as the shape and dtype require."
- **Readings:**
  - **Reading A:** The required byte count is `elem_size * prod(shape)` evaluated in exact integer arithmetic, so if any dimension in `shape` is `0` (even alongside dimensions like `[9007199254740991, 9007199254740991, 0]`), the required byte count is `0`, matching `data: ""`, and every hashed u64 field fits in u64, so the input is valid and accepted.
  - **Reading B:** Multiplying dimensions left-to-right in fixed 64-bit unsigned arithmetic overflows on `9007199254740991 * 9007199254740991` before seeing `0` and treats the input as `{"invalid_input": true}`.
- **Distinguishing input:** `{"text": "{}", "tensors": [{"name": "z", "dtype": "F32", "shape": [9007199254740991, 9007199254740991, 0], "data": ""}]}`. Reading A accepts; Reading B returns `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). A tensor with a zero axis mathematically has zero elements and requires zero bytes, and each individual dimension in `0..=2^53 - 1` fits in u64.

### Point 4: Empty `tensors` array and empty tensor `name`
- **Quote:** "`tensors`, an array of objects, each with exactly the keys `name`, a string; `dtype`, `F32` or `BF16`; `shape`, an array of integers from 0 to 2^53 − 1; and `data`... No two tensors have the same name."
- **Readings:**
  - **Reading A:** Both `tensors: []` (zero tensors) and a tensor with `name: ""` (the empty string) are valid inputs and accepted, because `"name"` is constrained only to be a string (unique among tensors) and `rule:synth.tensors` is not checked.
  - **Reading B:** Requiring at least one tensor or requiring tensor names to be non-empty.
- **Distinguishing input:** `{"text": "{}", "tensors": [{"name": "", "dtype": "BF16", "shape": [0], "data": ""}]}`. Reading A accepts; Reading B returns `{"invalid_input": true}` or `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Wherever the specification requires non-empty strings or arrays (such as directory path names or Section B.13 `vectors`), it explicitly writes "non-empty".

### Point 5: Duplicate tensor names and `data` byte-length mismatches (`{"invalid_input": true}` versus `{"outcome": "reject"}`)
- **Quote:** Operation `id.generator-hash`: "and `tensors`, as in operation `dict.weights-hash` (§B.4.2). The result is `{"outcome": "reject"}` when the text isn't JSON or breaks rule `json.canonical`, with numbers read as operation `json.canonicalize` reads them; otherwise `{"outcome": "accept", "generator_hash": …, "rev7": …}`" alongside Operation `dict.weights-hash`: "`data`, a string of lowercase hex digits... two digits for each byte, as many bytes as the shape and dtype require. No two tensors have the same name. The result is `{"outcome": "accept", "weights_hash": …, "hash12": …}`".
- **Readings:**
  - **Reading A:** All constraints defined in Operation `dict.weights-hash` on `tensors`—including unique tensor names, `dtype` in `{"F32", "BF16"}`, `shape` integers in `0..=2^53 - 1`, lowercase hex `data`, and `len(data) == 2 * prod(shape) * dtype_bytes`—are operation input-validity requirements; breaking any of them yields `{"invalid_input": true}` rather than `{"outcome": "reject"}`.
  - **Reading B:** Returning `{"outcome": "reject"}` when two tensors share a `name` or when `data`'s length does not match `shape` and `dtype`.
- **Distinguishing input:** `{"text": "{}", "tensors": [{"name": "E", "dtype": "F32", "shape": [2], "data": "00000000"}]}` (4 bytes instead of required 8 bytes). Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Operation `dict.weights-hash` defines no `{"outcome": "reject"}` result at all (its sole result is `{"outcome": "accept", ...}`), proving that all `tensors` constraints in `dict.weights-hash` are input-validity preconditions under Section B.13; `id.generator-hash` imports those preconditions verbatim and defines `{"outcome": "reject"}` solely for `text` failing JSON parsing or `rule:json.canonical`.
