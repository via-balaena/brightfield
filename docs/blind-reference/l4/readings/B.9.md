# Readings for Section B.9 (Comparability key)

This file covers `rule:comparability.tokenizer-sections`, `rule:comparability.tokenizer-hash`, and Operation `comparability.tokenizer-hash`. (The other rules in Section B.9—`rule:comparability.corpus-hash`, `rule:comparability.tokenizer-settings`, and `rule:comparability.token-gate`—are not used by `comparability.tokenizer-hash`.)

---

## `rule:comparability.tokenizer-sections`

### Point 1: Missing `model` or non-standard JSON types for the five sections
- **Quote:** "SHA-256 of the canonical JSON (§B.3) of an object holding the tokenizer's `model` (vocabulary and merges), `normalizer`, `pre_tokenizer`, `added_tokens` and `post_processor` sections from `tokenizer.json`. `rule:comparability.tokenizer-sections` The object has exactly those five keys, each holding the member of that name of the top-level object of `tokenizer.json`, or null when it has none. The hash is refused when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object. `rule:comparability.tokenizer-hash`"
- **Readings:**
  - **Reading A:** All five keys are treated uniformly without validating Hugging Face `tokenizer.json` schemas: if any or all of the five keys (even `model`) are absent from `tokenizer.json`'s top-level object, their value in the hashed 5-key object is `null`, and if present, their JSON value (whether object, array, string, number, boolean, or `null`) is copied as-is.
  - **Reading B:** Requiring `model` to be present and non-null (or an object holding vocabulary and merges, and `added_tokens` to be an array) because of the parenthetical "`model` (vocabulary and merges)".
- **Distinguishing input:** Operation `comparability.tokenizer-hash` with `text` set to `'{}'` (or `'{"model": 123}'`). Reading A returns `{"outcome": "accept", ...}` (for `'{}'`, hashing `{"added_tokens":null,"model":null,"normalizer":null,"post_processor":null,"pre_tokenizer":null}`); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The text states unconditionally "each holding the member of that name of the top-level object of `tokenizer.json`, or null when it has none" and gives an exhaustive three-condition refusal rule ("when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object"). The parenthetical "(vocabulary and merges)" merely explains why Hugging Face's `"model"` key belongs in the tokenizer hash rather than referring to the neural network weights.

### Point 2: Absent section versus explicit `null`, and top-level-only extraction
- **Quote:** "The object has exactly those five keys, each holding the member of that name of the top-level object of `tokenizer.json`, or null when it has none."
- **Readings:**
  - **Reading A:** Only direct members of the top-level JSON object of `tokenizer.json` are extracted (never nested keys of the same name inside sub-objects), and an omitted top-level key produces the exact same `"<key>": null` member in the 5-key object as an explicit `"<key>": null` in `tokenizer.json`.
  - **Reading B:** Differentiating an omitted section from an explicit `null` section (for instance by omitting missing keys instead of inserting `null`).
- **Distinguishing input:** Operation `comparability.tokenizer-hash` with `text` set to `'{}'` versus `'{"normalizer": null}'`. Reading A hashes both to the identical 5-key object `{"added_tokens":null,"model":null,"normalizer":null,"post_processor":null,"pre_tokenizer":null}`; Reading B produces two different hashes.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). "The object has **exactly those five keys**, each holding the member of that name... or null when it has none" leaves no ambiguity that all five keys are always present and default to `null` when absent (matching Hugging Face Tokenizers, where disabled pipeline stages serialize as `null`).

---

## `rule:comparability.tokenizer-hash`

### Point 1: `rule:json.canonical` defects inside excluded sections of `tokenizer.json`
- **Quote:** "The hash is refused when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object. `rule:comparability.tokenizer-hash` The `decoder`, `truncation` and `padding` of `tokenizer.json`, chat templates and other configuration are excluded"
- **Readings:**
  - **Reading A:** The entire `tokenizer.json` text must satisfy `rule:json.canonical` (no duplicate member names anywhere in `tokenizer.json`, no unpaired surrogates anywhere, no number rounding to an infinite `f64` anywhere, and no value nested more than 32 deep anywhere in `tokenizer.json`). A `rule:json.canonical` violation inside an excluded section such as `"decoder"` still causes `comparability.tokenizer-hash` to return `{"outcome": "reject"}`.
  - **Reading B:** `tokenizer.json` only needs to be syntactically valid RFC 8259 JSON whose top-level value is an object (without duplicate top-level keys among the five sections), and `rule:json.canonical` is checked only on the projected 5-key object, ignoring duplicate keys, lone surrogates, `1e400`, or depth > 32 inside `"decoder"`.
- **Distinguishing input:** Operation `comparability.tokenizer-hash` with `text` set to `'{"model": {}, "decoder": {"a": 1, "a": 2}}'` (or `'{"model": {}, "decoder": 1e400}'`, or `'{"model": {}, "decoder": "<backslash, u, D800>"}'`). Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", ...}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The sentence explicitly names `tokenizer.json` itself as the subject: "when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object."

### Point 2: Nesting depth 32 check on `tokenizer.json` versus the constructed 5-key object
- **Quote:** "SHA-256 of the canonical JSON (§B.3) of an object holding the tokenizer's `model`... sections from `tokenizer.json`... The hash is refused when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object."
- **Readings:**
  - **Reading A:** `tokenizer.json` is checked for max value depth 32 (counting `tokenizer.json`'s top-level object as depth 1), and the 5-key object also has top-level depth 1 so every included section's member value sits at depth 2 (identical depth in both objects!). Thus an included section reaching depth 32 in `tokenizer.json` also reaches depth 32 in the 5-key object (accepted), while an excluded section reaching depth 33 in `tokenizer.json` is rejected.
  - **Reading B:** Counting the 5-key wrapper as adding an extra nesting level on top of `tokenizer.json` (which would reject depth 32 inside `"model"`), or checking depth only after dropping excluded sections (which would accept depth 33 inside `"decoder"`).
- **Distinguishing input:** (1) `tokenizer.json` with `"model"` holding 30 nested single-element arrays wrapping `0` (so `tokenizer.json` is depth 1, `"model"`'s outer array is depth 2, ..., innermost array is depth 31, and `0` is depth 32): Reading A accepts; the extra-level variant of Reading B rejects. (2) `tokenizer.json` with `"model": {}` and `"decoder"` holding 31 nested single-element arrays wrapping `0` (`0` at depth 33): Reading A rejects; the post-projection variant of Reading B accepts.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Replacing `tokenizer.json`'s top-level object with the 5-key top-level object preserves the exact depth of every extracted member value, and `rule:comparability.tokenizer-hash` explicitly requires `tokenizer.json` itself not to break `rule:json.canonical`.

---

## Operation `comparability.tokenizer-hash`

### Point 1: Number rounding in `tokenizer.json`
- **Quote:** "Operation `comparability.tokenizer-hash` (§B.13): the input is an object with exactly one key, `text`, a string holding the text of `tokenizer.json`. The result is `{"outcome": "accept", "tokenizer_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when rule `comparability.tokenizer-hash` refuses it."
- **Readings:**
  - **Reading A:** JSON numbers in `tokenizer.json` (such as floating-point Unigram token log-probabilities or integers exceeding `2^53 - 1`) are rounded to the nearest `f64`, ties to even, and formatted per RFC 8785 (`rule:json.canonical`).
  - **Reading B:** Rejecting integers outside `rule:json.integer` or inexact decimals because line 275 does not repeat `id.generator-hash`'s explicit mention of `json.canonicalize`.
- **Distinguishing input:** Operation `comparability.tokenizer-hash` with `text` set to `'{"model": {"unk_score": -10.5, "n": 9007199254740993}}'`. Reading A accepts and canonicalizes `n` to `9007199254740992` and `unk_score` to `-10.5`; Reading B rejects.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Real `tokenizer.json` files (such as SentencePiece/Unigram tokenizers) contain floating-point scores, and `rule:json.canonical` normatively uses RFC 8785 IEEE 754 binary64 number serialization.

### Point 2: `text` equal to `"null"` ("Null for synthetic models")
- **Quote:** "The hash is refused when `tokenizer.json` isn't JSON, breaks rule `json.canonical`, or isn't an object. `rule:comparability.tokenizer-hash` ... Null for synthetic models."
- **Readings:**
  - **Reading A:** "Null for synthetic models" describes the `tokenizer_hash` field in a manifest's `comparability` object when `synthetic` is `true` (where there is no `tokenizer.json`). In Operation `comparability.tokenizer-hash`, `{"text": "null"}` gives a `tokenizer.json` whose top-level JSON value is `null` (not an object), so `rule:comparability.tokenizer-hash` refuses it and returns `{"outcome": "reject"}`.
  - **Reading B:** Accepting `{"text": "null"}` with `{"outcome": "accept", "tokenizer_hash": null}`.
- **Distinguishing input:** `{"text": "null"}`. Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", "tokenizer_hash": null}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Operation `comparability.tokenizer-hash` specifies that `"tokenizer_hash"` on accept is always "64 lowercase hex characters" and rejects whenever `tokenizer.json` "isn't an object".
