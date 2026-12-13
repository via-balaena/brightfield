# Readings for Section B.4.2 (Dictionary ID) and Section B.2 (`rule:version.hash-scheme-recorded`)

This file records every point where the specification text for Section B.4.2's rules (`rule:id.dict-id-with-scheme`, `rule:id.arch`, `rule:id.width`, `rule:id.scheme-mark`, `rule:id.hash12`, `rule:id.collision`, `rule:dict.weights-hash`), Section B.2's `rule:version.hash-scheme-recorded`, and operations `id.dict-id` and `id.check-collisions` admits more than one reading, including readings considered and dismissed.

---

## `rule:version.hash-scheme-recorded` (Section B.2) and `rule:id.scheme-mark` (Section B.4.2)

### Point 1: Hash scheme version fixed to `5` in `id.dict-id` versus arbitrary `rule:id.number` in `id.parse-feature` and `id.format-feature`
- **Quote:** From Section B.2: "form one hash scheme, with an integer version, currently `5` ... `rule:version.hash-scheme-recorded`" From Section B.4.2 `rule:id.scheme-mark`: "`scheme`: the version of the hash scheme (Section B.2) its hashes were computed with. ... A writer writes the scheme it computed them with. `rule:id.scheme-mark`" From `id.dict-id`: "whose hashes were computed with this appendix's hash scheme (Section B.2)."
- **Readings:**
  - **Reading A:** `id.dict-id` always emits `-h5-` (this appendix's current hash scheme version `5`), whereas when parsing or formatting an identifier in `id.parse-feature` and `id.format-feature`, any `<scheme>` satisfying `rule:id.number` (`0` to `9007199254740991`, including `0`, `4`, `5`, or `6`) is accepted.
  - **Reading B:** `id.parse-feature` and `id.format-feature` also require `scheme` to be `5`, rejecting `h4` or `h6` as `"unsupported"` or `"malformed"`.
  - **Reading C:** `id.parse-feature` and `id.format-feature` require `scheme >= 1` (rejecting `h0` as `"malformed"`, since historical versions in Section B.14 started at `1`).
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h4-0123456789ab:0"}` and `{"text": "m@0123456/0.resid_post/relu-1k-s0-h0-0123456789ab:0"}`. Reading A accepts both (with `hash_scheme: 4` and `hash_scheme: 0`); Reading B rejects both; Reading C accepts `h4` and rejects `h0`.
- **Chosen reading and why:** **Reading A.** Section B.4 explicitly states that "a hash scheme's version" in an identifier is a `number` (`rule:id.number`, which allows `0` to `2^53 - 1`), Section B.4 and `id.parse-feature` restrict `"unsupported"` exclusively to undefined `arch`, `hook`, or `site` (never `hash_scheme`), and `id.format-feature` explicitly specifies `hash_scheme` as an integer "from 0 to 2^53 - 1". Readings B and C are dismissed.

---

## `rule:id.dict-id-with-scheme`

### Point 1: Case sensitivity of `s` and `h` prefixes and exact five-part `-` structure
- **Quote:** "`<arch>-<width>-s<seed>-h<scheme>-<hash12>`: five parts joined by `-`, where `hash12` is 12 lowercase hex characters. `rule:id.dict-id-with-scheme`"
- **Readings:**
  - **Reading A:** The seed and scheme parts must start with literal lowercase `s` and `h`, followed immediately by valid `rule:id.number` strings, and the dictionary ID must split on `-` into exactly five parts (since none of the five parts allows `-`). Uppercase `S` or `H` (such as `S42` or `H5`) is malformed.
  - **Reading B:** Case-insensitive `S` or `H` prefixes are accepted.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-S0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B accepts.
- **Chosen reading and why:** **Reading A.** All literal characters in Section B.4 identifier grammars are exact lowercase ASCII. Reading B is dismissed.

---

## `rule:id.arch`

### Point 1: Boundary between supported, unsupported, and malformed `arch` values
- **Quote:** "`arch`: how the encoder computes its activations: `relu`, `topk`, `batchtopk`, or `jumprelu`. Any other `arch` made of lowercase ASCII letters and digits, starting with a letter, is unsupported, not malformed. `rule:id.arch`"
- **Readings:**
  - **Reading A:** Strings in `{"relu", "topk", "batchtopk", "jumprelu"}` are supported; any other string matching `[a-z][a-z0-9]*` (such as `"gated"` or `"matryoshka"`) is syntactically valid under `rule:id.arch` and yields `"unsupported"` (provided no other part of the identifier is malformed); any string not matching `[a-z][a-z0-9]*` (such as `"1topk"`, `"TopK"`, `"top_k"`, or `""`) breaks `rule:id.arch` and yields `"malformed"`.
  - **Reading B:** Underscores are permitted in unsupported `arch` names (as in hook names `[a-z][a-z0-9_]*`), making `"top_k"` unsupported rather than malformed.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/top_k-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B returns `{"outcome": "reject", "reason": "unsupported"}`.
- **Chosen reading and why:** **Reading A.** `rule:id.arch` explicitly specifies "made of lowercase ASCII letters and digits, starting with a letter", omitting `_` (in contrast to `rule:id.site`, which explicitly includes `and _`). Reading B is dismissed.

---

## `rule:id.width`

### Point 1: Exact multiples of 1,024, larger powers of 1,024 (`1024k` versus `1m`), and uppercase `K`
- **Quote:** "`width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n * 1,024, if and only if it is an exact multiple of 1,024: 16,384 is written `16k`, never `16384`, and 16,000 is written `16000`. `rule:id.width`"
- **Readings:**
  - **Reading A:** Every multiple of `1024` (including `1048576`, which is `1024 * 1024`) is written `<n>k` with lowercase `k` (so `1048576` is `"1024k"`), never as plain digits (`"16384"` or `"1048576"`) and never with `"m"` or uppercase `"K"`. In `id.parse-feature`, `"16384"`, `"16K"`, and `"1m"` are all rejected as `"malformed"`.
  - **Reading B:** Multiples of `1048576` use `"1m"`, or plain digits like `"16384"` are accepted on parse even though writers write `"16k"`.
- **Differentiating input:** For `id.dict-id`, `{"arch": "relu", "width": 1048576, "seed": 0, "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}` (Reading A outputs `"relu-1024k-s0-h5-000000000000"`, whereas `"m"`-suffix in Reading B outputs `"relu-1m-..."`), and for `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-16384-s0-h5-0123456789ab:0"}` (Reading A rejects as `"malformed"`, whereas lenient parse in Reading B accepts).
- **Chosen reading and why:** **Reading A.** "if and only if it is an exact multiple of 1,024: 16,384 is written `16k`, never `16384`" makes `<n>k` mandatory in both directions and defines no suffix other than lowercase `k`. Reading B is dismissed.

---

## `rule:id.hash12` (and `rule:dict.weights-hash`)

### Point 1: Prefix length and lowercase hex requirement
- **Quote:** "`hash12`: the first 12 hex characters (48 bits) of the weights hash. The full hash is in the dictionary manifest. `rule:id.hash12`"
- **Readings:**
  - **Reading A:** `hash12` is strictly `weights_hash[:12]` in `id.dict-id`, and must be strictly 12 characters from `[0-9a-f]` when parsed in `id.parse-feature` (rejecting uppercase hex or shorter/longer prefixes as `"malformed"`).
  - **Reading B:** Uppercase hex or longer prefixes are accepted when parsing.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789AB:0"}`. Reading A rejects as `"malformed"`; Reading B accepts.
- **Chosen reading and why:** **Reading A.** `rule:id.dict-id-with-scheme` explicitly requires "12 lowercase hex characters", and the 0.3 changelog confirms "12-character dictionary hash ... with no length fallback". Reading B is dismissed.

---

## `rule:id.collision`

### Point 1: Duplicate identical dictionaries versus colliding dictionaries
- **Quote:** "Collisions: two dictionaries collide when their dictionary IDs are the same and their weights hashes differ. `rule:id.collision`"
- **Readings:**
  - **Reading A:** Two entries with the same `dict_id` and the same `weights_hash` do not collide (they represent the same dictionary); two entries with different `dict_id` strings and the same `weights_hash` do not collide; only two entries with equal `dict_id` strings and unequal `weights_hash` strings collide.
  - **Reading B:** Duplicate `dict_id` entries collide even when their `weights_hash` values are equal.
- **Differentiating input:** For `id.check-collisions`, `{"dictionaries": [{"dict_id": "d1", "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}, {"dict_id": "d1", "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}]}`. Reading A returns `{"outcome": "accept"}`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** The definition is an explicit conjunction: "when their dictionary IDs are the same and their weights hashes differ". Reading B is dismissed.

---

## Operation `id.dict-id`

### Point 1: Unsupported `arch` or out-of-range `width`/`seed` (`invalid_input` versus `reject`)
- **Quote:** "Operation `id.dict-id` (Section B.13): the input is an object with exactly four keys: `arch`, one of the four `arch` values; `width`, an integer from 1 to 2^53 - 1; `seed`, an integer from 0 to 2^53 - 1; and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "accept", "dict_id": ...}`: the dictionary ID of a dictionary with that `arch`, width, seed and weights hash, whose hashes were computed with this appendix's hash scheme (Section B.2)."
- **Readings:**
  - **Reading A:** Every constraint (`arch` being one of `"relu"`, `"topk"`, `"batchtopk"`, `"jumprelu"`, `width` in `1..9007199254740991`, `seed` in `0..9007199254740991`, `weights_hash` being 64 lowercase hex characters, and exact 4 keys) is an input precondition. Any violation (including an unsupported `arch` like `"gated"` or `width: 0`) produces `{"invalid_input": true}`.
  - **Reading B:** An unsupported `arch` like `"gated"` produces `{"outcome": "reject", "reason": "unsupported"}` (or `width: 0` produces `{"outcome": "reject"}`).
- **Differentiating input:** For `id.dict-id`, `{"arch": "gated", "width": 1024, "seed": 0, "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject", ...}`.
- **Chosen reading and why:** **Reading A.** `id.dict-id` explicitly places "one of the four `arch` values" inside "the input is..." and defines only `{"outcome": "accept", "dict_id": ...}` as its result, with no `"reject"` outcome. Reading B is dismissed.

---

## Operation `id.check-collisions`

### Point 1: Malformed `dict_id` strings or `dict_id` disagreeing with `weights_hash[:12]`
- **Quote:** "Operation `id.check-collisions` (Section B.13): the input is an object with exactly one key, `dictionaries`, an array of objects, each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "reject"}` when two of them collide (rule `id.collision`), with the dictionary IDs compared as strings, and `{"outcome": "accept"}` otherwise. The operation doesn't check the dictionary IDs against this section's rules."
- **Readings:**
  - **Reading A:** Any JSON string is accepted for `dict_id` (even `""`, `"not-a-dict-id"`, or `"relu-1k-s0-h5-ffffffffffff"` paired with an all-zero `weights_hash`), and `dict_id` values are compared by exact code-point equality (no case-folding or Unicode normalization).
  - **Reading B:** `dict_id`'s trailing 12 characters must match `weights_hash[:12]`, or `dict_id` comparison folds ASCII case.
- **Differentiating input:** For `id.check-collisions`, `{"dictionaries": [{"dict_id": "NOT_A_VALID_ID", "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}]}`. Reading A returns `{"outcome": "accept"}`; the hash-consistency variant of Reading B rejects or treats as invalid input.
- **Chosen reading and why:** **Reading A.** The specification explicitly states "with the dictionary IDs compared as strings" and "The operation doesn't check the dictionary IDs against this section's rules" (which includes `rule:id.hash12` and `rule:id.dict-id-with-scheme`). Reading B is dismissed.

### Point 2: Empty `dictionaries` array
- **Quote:** "`dictionaries`, an array of objects, each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters."
- **Readings:**
  - **Reading A:** `{"dictionaries": []}` (and a 1-element array) is valid input and returns `{"outcome": "accept"}`, since zero pairs collide.
  - **Reading B:** `dictionaries` must be non-empty, making `{"dictionaries": []}` return `{"invalid_input": true}`.
- **Differentiating input:** For `id.check-collisions`, `{"dictionaries": []}`. Reading A returns `{"outcome": "accept"}`; Reading B returns `{"invalid_input": true}`.
- **Chosen reading and why:** **Reading A.** Whenever this appendix requires a non-empty array (such as `vectors` and `rules` in Section B.13), it explicitly writes "a non-empty array"; here it writes "an array of objects". Reading B is dismissed.

### Point 3: Non-64-hex `weights_hash` in `id.check-collisions` (`invalid_input` versus `reject`)
- **Quote:** "each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "reject"}` when two of them collide (rule `id.collision`), with the dictionary IDs compared as strings, and `{"outcome": "accept"}` otherwise."
- **Readings:**
  - **Reading A:** "`weights_hash`, 64 lowercase hex characters" is part of the input specification, so a `weights_hash` string of length 63 or with uppercase hex makes the input invalid (`{"invalid_input": true}`).
  - **Reading B:** Any string `weights_hash` is valid input, and a non-64-hex string yields `{"outcome": "reject"}`.
- **Differentiating input:** For `id.check-collisions`, `{"dictionaries": [{"dict_id": "d1", "weights_hash": "bad"}]}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** The result sentence specifies that `{"outcome": "reject"}` occurs solely "when two of them collide (rule `id.collision`)", and "`64 lowercase hex characters`" appears inside "the input is...", matching `id.dict-id` and `id.model-ref`. Reading B is dismissed.
