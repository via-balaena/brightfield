# Readings for §B.4 Identifiers

## `rule:id.name`

### Point 1: Trailing or consecutive `.` and `-` characters
- **Quote:** "Names: a `model_short`, an alias, a case ID (§B.12.1) and a truth-set package name are each a name: lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`)."
- **Readings:**
  - **Reading A:** Any string matching the explicit regular expression `^[a-z0-9][a-z0-9.-]*$` is a valid name, including strings ending with `.` or `-` (such as `"gemma-"`) or containing consecutive dots or hyphens (such as `"a..b"` or `"a--b"`).
  - **Reading B:** `.` and `-` may only appear singly between alphanumeric words (analogous to rule IDs in §B.13), forbidding trailing or repeated `.` and `-`.
- **Distinguishing input:** `id.parse-package-ref` with `{"text": "planted-@1.0"}` returns `{"outcome": "accept", "package": "planted-", "version": "1.0"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.name` states the exact regular expression `[a-z0-9][a-z0-9.-]*`.

## `rule:id.number`

### Point 1: Upper bound `2^53 - 1` vs `u32` (`2^32 - 1`) for layer, seed, index, and width
- **Quote:** "Numbers in identifiers (a layer, a seed, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 − 1, as in §B.3)."
- **Readings:**
  - **Reading A:** Every identifier number (`layer`, `seed`, `index`, `width`, `n`) allows values up to `9007199254740991` (`2^53 - 1`) in identifier parsing (subject to `width >= 1` and `index < width`).
  - **Reading B:** `index` (or `width`) is capped at `4294967295` (`2^32 - 1`) because §B.6.1 gives `index` the Parquet column type `u32` in `features.parquet`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/relu-5000000000-s0-0123456789ab:4999999999"}` returns `{"outcome": "accept", ...}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.number` and `rule:id.width` both explicitly specify the upper bound `9007199254740991` for identifiers.

## `rule:id.model-ref`

### Point 1: All-zero `rev7`
- **Quote:** "`<model_short>@<rev7>`, where `rev7` is 7 lowercase hex characters."
- **Readings:**
  - **Reading A:** Any 7 characters in `[0-9a-f]` (including `"0000000"`) satisfy `rev7`.
  - **Reading B:** `"0000000"` is rejected as a null git revision prefix.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@0000000/0.resid_post/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "accept", ...}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rev7` can also come from a SHA-256 local weights hash and no non-zero constraint is stated.

## `rule:id.model-short-from-repo`

### Point 1: Non-ASCII uppercase or accented letters
- **Quote:** "with ASCII letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first ... If the result isn't a name, `--model-name` is required."
- **Readings:**
  - **Reading A:** Only ASCII `A`–`Z` are lowercased to `a`–`z`; any non-ASCII letter (such as U+00C9 Latin capital letter E with acute, or U+00E9) is outside `[a-z0-9.-]` and is replaced by `-` (one `-` per code point), so `"org/"` followed by U+00C9 and `"clair"` produces `"-clair"`, which fails `rule:id.name` and is rejected.
  - **Reading B:** Unicode letters are casefolded or accent-stripped before replacement, turning U+00C9 plus `"clair"` into `"eclair"` or `"e-clair"`.
- **Distinguishing input:** `id.model-short` where `repo` is `"org/"` followed by U+00C9 and `"clair"` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the text explicitly states "with **ASCII** letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first".

## Operation `id.model-short`

### Point 1: Prefix of `repo` before the last `/`
- **Quote:** "`model_short` defaults to the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none ... Operation `id.model-short` (§B.13): the input is an object with exactly one key, `repo`, a string holding a repository ID. The result is `{"outcome": "accept", "model_short": …}` with the default `model_short`, or `{"outcome": "reject"}` when that isn't a name."
- **Readings:**
  - **Reading A:** No constraint is placed on characters before the last `/` (including leading `/`, multiple `/` segments such as `"a/b/gemma"`, or spaces before `/`); only the substring after the final `/` (or the whole string if `/` is absent) is transformed and checked against `rule:id.name`.
  - **Reading B:** `repo` must have a non-empty owner and at most one `/` (`<owner>/<repo>`), so `"/gemma"` or `"a/b/gemma"` is rejected.
- **Distinguishing input:** `id.model-short` with `{"repo": "/gemma"}` returns `{"outcome": "accept", "model_short": "gemma"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "after its last `/`, or the whole ID if it has none" explicitly accommodates zero, one, or multiple slashes, and the operation specifies rejection solely "when that isn't a name".

## `rule:id.rev7-from-revision` and Operation `id.rev7`

### Point 1: Commit hashes of other lengths or uppercase hex
- **Quote:** "`rev7` is the first 7 characters of the repository revision, which is the full git commit ID: 40 lowercase hex characters, or 64 in a repository that uses SHA-256 object IDs. ... Operation `id.rev7` (§B.13): ... The result is `{"outcome": "accept", "rev7": …}` when the string is a full git commit ID as rule `id.rev7-from-revision` describes, or `{"outcome": "reject"}`."
- **Readings:**
  - **Reading A:** `revision` must be 40 or 64 characters of `[0-9a-f]`; abbreviated commit IDs (such as 7 or 12 hex characters) and uppercase hex characters are rejected.
  - **Reading B:** Abbreviated hex revisions of length >= 7 or uppercase 40/64-char hex strings are accepted (lowercasing the prefix).
- **Distinguishing input:** `id.rev7` with `{"revision": "a1b2c3d"}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "rev7": "a1b2c3d"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the text explicitly requires "a full git commit ID: 40 lowercase hex characters, or 64".

## `rule:id.dict-id`

### Point 1: Hyphens inside an unknown `arch`
- **Quote:** "`<arch>-<width>-s<seed>-<hash12>`: four parts joined by `-`, where `hash12` is 12 lowercase hex characters."
- **Readings:**
  - **Reading A:** Because none of the four parts allows `-` (`rule:id.arch` allows only lowercase ASCII letters and digits), a `<dict_id>` with more or fewer than four `-`-separated parts (such as `"top-k-1k-s0-0123456789ab"`) is `malformed`.
  - **Reading B:** Splitting from the right into `<width>`, `s<seed>`, and `<hash12>` treats `"top-k"` as an `unsupported` `arch`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/top-k-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.dict-id` specifies "four parts joined by `-`" and `rule:id.arch` restricts unsupported `arch` strings to lowercase ASCII letters and digits.

## `rule:id.arch`

### Point 1: Single-character `arch`
- **Quote:** "Any other `arch` made of lowercase ASCII letters and digits, starting with a letter, is unsupported, not malformed."
- **Readings:**
  - **Reading A:** A single lowercase ASCII letter (such as `"x"`, matching `^[a-z][a-z0-9]*$`) satisfies this form and is `unsupported`, not `malformed`.
  - **Reading B:** "lowercase ASCII letters and digits, starting with a letter" requires at least two characters (`^[a-z][a-z0-9]+$`), making `"x"` `malformed`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/x-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because §B.4 uses the same English phrasing for `rule:id.name` alongside the explicit regex `[a-z0-9][a-z0-9.-]*` (which permits 1-character strings).

## `rule:id.width`

### Point 1: `<n>k` where `n <= 2^53 - 1` but `n * 1024 > 2^53 - 1`
- **Quote:** "Numbers in identifiers (a layer, a seed, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 − 1, as in §B.3)." and "`width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n × 1,024, if and only if it is an exact multiple of 1,024"
- **Readings:**
  - **Reading A:** Both `n` must be a valid identifier number AND the resulting feature count `width = n * 1024` must be in `1 .. 9007199254740991` (so `1 <= n <= 8796093022207`; `"8796093022208k"`, whose `width` is `2^53 = 9007199254740992`, is `malformed`).
  - **Reading B:** Any `n` in `1 .. 9007199254740991` is accepted for `<n>k`, allowing `width` up to `1024 * (2^53 - 1)`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/relu-8796093022208k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept", "width": 9007199254740992, ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.width` explicitly bounds `width` ("the number of features, from 1 to 9007199254740991"), and `id.parse-feature` returns `width` as a JSON integer in vector files where §B.13 forbids any integer above `9007199254740991`.

### Point 2: `"0k"` as a width
- **Quote:** "`width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n × 1,024, if and only if it is an exact multiple of 1,024"
- **Readings:**
  - **Reading A:** `"0k"` (like `"0"`) has `width = 0`, which is outside `1 to 9007199254740991`, so it is `malformed`.
  - **Reading B:** `"0k"` is accepted because `0` is a valid `id.number` and `0` is a multiple of `1024`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/relu-0k-s0-0123456789ab"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept", ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `width` is explicitly required to be at least `1`.

## `rule:id.hash12`

### Point 1: Uppercase hex in `hash12`
- **Quote:** "`<arch>-<width>-s<seed>-<hash12>`: four parts joined by `-`, where `hash12` is 12 lowercase hex characters." and "`hash12`: the first 12 hex characters (48 bits) of the weights hash."
- **Readings:**
  - **Reading A:** `hash12` must be 12 lowercase hex characters (`[0-9a-f]{12}`); uppercase hex is `malformed`.
  - **Reading B:** Uppercase hex is accepted because the `rule:id.hash12` sentence omits the word "lowercase".
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.resid_post/relu-1k-s0-0123456789AB:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept", ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because both `rule:id.dict-id` four lines above and §B.3 ("SHA-256, written as lowercase hex") mandate lowercase hex.

## `rule:dict.weights-hash` and Operation `dict.weights-hash`

### Point 1: Rank-0 scalar tensor (`shape: []`)
- **Quote:** "`shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits holding the tensor's raw little-endian bytes, two digits for each byte, as many bytes as the shape and dtype require."
- **Readings:**
  - **Reading A:** A rank-0 tensor (`shape: []`) has `1` element (the empty product), requiring `4` bytes (`8` hex digits) for `F32` and `2` bytes (`4` hex digits) for `BF16`.
  - **Reading B:** An empty `shape: []` requires `0` bytes (`data: ""`), or `shape: []` is invalid input because dictionary tensors have rank 1 or 2.
- **Distinguishing input:** `--compute` on `dict.weights-hash` with `{"encoder": {}, "tensors": [{"name": "s", "dtype": "F32", "shape": [], "data": "00000000"}]}` returns `{"outcome": "accept", ...}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because in tensor formats (including safetensors) a rank-0 tensor has `prod([]) = 1` element, and `dict.weights-hash` explicitly states "The operation checks neither the tensors (rule `dict.tensors`) nor the `encoder` (rule `dict.encoder`)."

### Point 2: Zero-sized tensor with large non-zero dimensions
- **Quote:** "`shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits holding the tensor's raw little-endian bytes, two digits for each byte, as many bytes as the shape and dtype require."
- **Readings:**
  - **Reading A:** The required byte count is the exact mathematical product `(bytes per element) * prod(shape)`, so `shape: [9007199254740991, 9007199254740991, 0]` requires `0` bytes (`data: ""`), and each individual dimension fits in `u64`.
  - **Reading B:** Multiplying dimensions left-to-right in 64-bit unsigned arithmetic overflows `u64` on the first two dimensions before reaching `0`, treating the input as invalid.
- **Distinguishing input:** `--compute` on `dict.weights-hash` with `{"encoder": {}, "tensors": [{"name": "z", "dtype": "F32", "shape": [9007199254740991, 9007199254740991, 0], "data": ""}]}` returns `{"outcome": "accept", ...}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the specification states no `u64` intermediate-product limit, only that each dimension is an integer from `0` to `2^53 - 1` written as `u64` little-endian and `data` has as many bytes as the shape and dtype require (`0` bytes).

### Point 3: Empty `tensors` array or empty tensor `name`
- **Quote:** "`encoder`, an object; and `tensors`, an array of objects, each with exactly the keys `name`, a string ... The operation checks neither the tensors (rule `dict.tensors`) nor the `encoder` (rule `dict.encoder`)."
- **Readings:**
  - **Reading A:** `tensors: []` and `name: ""` are valid inputs because `"an array"` and `"a string"` permit empty values and `dict.tensors` is not checked.
  - **Reading B:** `tensors` must be non-empty or `name` must be non-empty.
- **Distinguishing input:** `--compute` on `dict.weights-hash` with `{"encoder": {}, "tensors": []}` returns `{"outcome": "accept", ...}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because emptiness is never forbidden here and `dict.tensors` is explicitly bypassed.

### Point 4: `encoder` in `--compute` breaking `rule:json.canonical`
- **Quote:** "Then append the byte length (u64 little-endian) and bytes of the canonical JSON (§B.3) of the manifest's `encoder` object (§B.6.3) ... Operation `dict.weights-hash` (§B.13): the input is an object with exactly two keys: `encoder`, an object; and `tensors` ... The result is `{"outcome": "accept", "weights_hash": …, "hash12": …}`"
- **Readings:**
  - **Reading A:** `encoder` must itself satisfy `rule:json.canonical` (counting `encoder` as depth 1: no duplicate keys, no unpaired surrogates, no infinite `f64`, depth at most 32); if it breaks `rule:json.canonical` (possible in `--compute`), it is treated as `{"invalid_input": true}` because `dict.weights-hash` defines no `{"outcome": "reject"}` result.
  - **Reading B:** `dict.weights-hash` imposes no depth limit on `encoder` in `--compute`, or returns `{"outcome": "reject"}`.
- **Distinguishing input:** `--compute` on `dict.weights-hash` with `tensors: []` and `encoder` nested 33 levels deep (counting `encoder` as depth 1) returns `{"invalid_input": true}` under Reading A, and `{"outcome": "accept", ...}` (or `{"outcome": "reject"}`) under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `dict.weights-hash` hashes the canonical JSON (§B.3) of `encoder` — which by `rule:json.canonical` forbids depth > 32 counting the hashed top-level value (`encoder`) as depth 1 — and defines only an `"accept"` result for valid inputs.

## `rule:id.feature`

### Point 1: Identical model references in a two-model feature ID
- **Quote:** "Two-model dictionaries (diff-SAEs, crosscoders): `<model_ref_A>~<model_ref_B>/<site>/<dict_id>:<index>` ... A feature ID holds one model reference or two."
- **Readings:**
  - **Reading A:** `<model_ref_A>` and `<model_ref_B>` may be equal (for example `"m@1234567~m@1234567/..."`).
  - **Reading B:** `<model_ref_A>` and `<model_ref_B>` must be distinct.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567~m@1234567/0.resid_post/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "accept", ...}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because no distinctness constraint is stated in §B.4 (and two distinct local models or sham self-comparisons could share or test identical references syntactically).

## `rule:id.site`, `rule:id.site-reserved`, and `rule:hook.synthetic`

### Point 1: Hook `synthetic` with non-zero layer (such as `1.synthetic`)
- **Quote:** "Site `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`. The digits are the zero-based layer index, a number; the rest is the hook, one of the names §B.4.4 defines, and `synthetic` only with layer `0`. A hook of this form that §B.4.4 doesn't define is unsupported, not malformed. `rule:id.site`" and "Reserved sites: a non-empty site of any other form, made only of `[a-z0-9._-]`, is reserved ... It is unsupported, not malformed. `rule:id.site-reserved`"
- **Readings:**
  - **Reading A:** `"1.synthetic"` has the `<digits>.<hook>` form of `rule:id.site` (so `rule:id.site-reserved` "of any other form" does not apply), uses a hook that §B.4.4 *does* define (`synthetic`), and violates "`synthetic` only with layer `0`" (and `rule:hook.synthetic` "always at layer `0`"), so it is `malformed`.
  - **Reading B:** `"1.synthetic"` is not a valid `<layer>.<hook>` pair and consists only of `[a-z0-9._-]`, so it falls into `rule:id.site-reserved` (or is treated as an unsupported site) and returns `unsupported`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/1.synthetic/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "this form" in `rule:id.site` and "of any other form" in `rule:id.site-reserved` refer to the lexical template `ASCII digits, then ., then a lowercase ASCII letter followed by lowercase letters, digits and _`, and `synthetic` is defined in §B.4.4 with the rule that non-zero layers break `rule:id.site`.

### Point 2: Malformed layer number in `<digits>.<hook>` (such as `01.resid_post` or `9007199254740992.resid_post`)
- **Quote:** "Site `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`. The digits are the zero-based layer index, a number ... `rule:id.site`" and "Reserved sites: a non-empty site of any other form, made only of `[a-z0-9._-]` ... It is unsupported, not malformed. `rule:id.site-reserved`"
- **Readings:**
  - **Reading A:** `"01.resid_post"` and `"9007199254740992.resid_post"` match the lexical form "ASCII digits, then `.`, then a lowercase ASCII letter..." of `rule:id.site`, and break `rule:id.site`'s requirement that the digits be "a number" (`rule:id.number`), so they are `malformed`.
  - **Reading B:** Because `"01"` is not a valid `id.number`, `"01.resid_post"` is considered "of any other form" made of `[a-z0-9._-]` under `rule:id.site-reserved`, returning `unsupported`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/01.resid_post/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.site` deliberately defines the form using "ASCII digits" in its first sentence and constrains those digits to be "a number" in its second sentence specifically so leading-zero or overflowing layer numbers are `malformed`, not reserved sites.

### Point 3: Single-letter hook in `<digits>.<hook>` with a malformed layer (such as `01.x`)
- **Quote:** "ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`."
- **Readings:**
  - **Reading A:** "a lowercase ASCII letter followed by lowercase letters, digits and `_`" allows zero or more trailing `[a-z0-9_]` characters (`^[0-9]+[.][a-z][a-z0-9_]*$`), so `"01.x"` has `rule:id.site`'s form and fails `rule:id.number` on `"01"`, returning `malformed`.
  - **Reading B:** "followed by" requires at least one trailing character (`^[0-9]+[.][a-z][a-z0-9_]+$`), so `"01.x"` does not match `rule:id.site` and falls into `rule:id.site-reserved` (`[a-z0-9._-]+`), returning `unsupported`. (Note: on valid layer `"0.x"`, both readings return `unsupported`.)
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/01.x/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the same phrasing style is used across §B.4 for identifier tokens allowing length 1 (`[a-z0-9][a-z0-9.-]*` in `rule:id.name`, `[a-z][a-z0-9]*` in `rule:id.arch`).

### Point 4: Punctuation-only or non-name strings matching `[a-z0-9._-]+` in `rule:id.site-reserved`
- **Quote:** "Reserved sites: a non-empty site of any other form, made only of `[a-z0-9._-]`, is reserved for dictionaries that read one site and write another, such as transcoders (Phase 5). It is unsupported, not malformed."
- **Readings:**
  - **Reading A:** Every non-empty string consisting exclusively of characters in `[a-z0-9._-]` that does not have `rule:id.site`'s `^[0-9]+[.][a-z][a-z0-9_]*$` form (including `"_"`, `"0."`, `".resid_post"`, `"0.resid-post"`, or `"6.mlp_in-6.mlp_out"`) is `unsupported`, not `malformed`.
  - **Reading B:** A reserved site must still start with a letter or digit (like `rule:id.name`), making `"_"` or `".resid_post"` `malformed`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/_/relu-1k-s0-0123456789ab:0"}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.site-reserved` states the exact criterion "a non-empty site of any other form, made only of `[a-z0-9._-]`" with no leading-character restriction.

## `rule:hook.resid-pre`, `rule:hook.attn-out`, `rule:hook.mlp-in`, `rule:hook.mlp-out`, `rule:hook.resid-post`, and `rule:hook.moe-block`

`hook.resid-pre`, `hook.attn-out`, `hook.mlp-in`, `hook.mlp-out`, and `hook.resid-post` define the five non-synthetic hook names accepted at any valid layer index by `id.parse-feature`, and `hook.moe-block` specifies the tensor meaning of `mlp_in` and `mlp_out` in mixture-of-experts layers without changing identifier syntax (0 points).

## `rule:id.index`

### Point 1: Out-of-range `index >= width` combined with an unsupported `arch`, `hook`, or `site`
- **Quote:** "a reader rejects an identifier that breaks any rule of this section as malformed. It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported." and "`index`: the zero-based feature index, a number less than the dictionary's width."
- **Readings:**
  - **Reading A:** All well-formedness rules (including `index < width` and all parts of `models`, `site`, and `dict_id`) are checked even when `site`, `hook`, or `arch` is unsupported; if `index >= width`, the result is `malformed`, not `unsupported`.
  - **Reading B:** Encountering an unsupported `site` or `arch` short-circuits parsing and returns `unsupported` without checking `index < width`.
- **Distinguishing input:** `id.parse-feature` with `{"text": "m@1234567/0.unknown_hook/relu-1k-s0-0123456789ab:1024"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because §B.4 explicitly specifies `unsupported` only when the identifier breaks *no* rule of §B.4, and `id.parse-feature` checks `malformed` before `otherwise ... unsupported`.

## Operation `id.parse-feature`

### Point 1: Short form `:<index>`
- **Quote:** "Dictionary reference: a feature ID without `:<index>` identifies a whole dictionary; FVF headers use it (§B.11.1). Short form `:<index>` MAY be used inside a file whose header or manifest names the dictionary it refers to." and "Operation `id.parse-feature` (§B.13): ... The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't a feature ID or a dictionary reference as §B.4 defines them"
- **Readings:**
  - **Reading A:** Short forms such as `":4821"` are neither a feature ID nor a dictionary reference, and are rejected as `malformed` by `id.parse-feature`.
  - **Reading B:** `":4821"` is accepted with null fields for the omitted dictionary context.
- **Distinguishing input:** `id.parse-feature` with `{"text": ":4821"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept", ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `id.parse-feature` explicitly accepts only "a feature ID or a dictionary reference" and requires returning `models`, `layer`, `hook`, `arch`, `width`, `seed`, and `hash12`, none of which exist in a standalone `:<index>`.

## `rule:id.package-ref` and Operation `id.parse-package-ref`

### Point 1: Rejection object shape (no `reason` key)
- **Quote:** "Malformed or unsupported: a reader rejects an identifier that breaks any rule of this section as malformed." and "Operation `id.parse-package-ref` (§B.13): the input is an object with exactly one key, `text`, a string. The result is `{"outcome": "accept", "package": …, "version": …}`, both strings, or `{"outcome": "reject"}`."
- **Readings:**
  - **Reading A:** On rejection, `id.parse-package-ref` returns `{"outcome": "reject"}` with no `"reason"` key.
  - **Reading B:** On rejection, `id.parse-package-ref` includes `"reason": "malformed"` based on §B.4's general bullet.
- **Distinguishing input:** `id.parse-package-ref` with `{"text": "bad"}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the operation definition explicitly gives the exact JSON object `{"outcome": "reject"}` (matching `id.model-short` and `id.rev7`, where `unsupported` cannot occur).

### Point 2: Version checking in `id.parse-package-ref`
- **Quote:** "`<package>@<version>`: the package's name, which is a name (§B.4), and its version in §B.2's `MAJOR.MINOR` syntax, e.g. `planted-v1@1.0`. The string holds exactly one `@`."
- **Readings:**
  - **Reading A:** Any version string satisfying `rule:version.syntax` (including `"0.0"` or `"99.0"`) is accepted.
  - **Reading B:** Only currently supported format versions (such as `"0.6"` or `"1.0"`) are accepted.
- **Distinguishing input:** `id.parse-package-ref` with `{"text": "planted-v1@0.0"}` returns `{"outcome": "accept", "package": "planted-v1", "version": "0.0"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:id.package-ref` references only "§B.2's `MAJOR.MINOR` syntax" (`rule:version.syntax`), and package versions are independent of format versions.
