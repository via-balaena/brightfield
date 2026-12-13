# Readings for Section B.4 (Opening Rules) and Section B.3 (`rule:json.integer`)

This file records every point where the specification text for Section B.4's opening rules (`rule:id.name`, `rule:id.number`, and the opening malformed-versus-unsupported clause) and Section B.3's `rule:json.integer` (referenced by Section B.4 and used by the operation inputs and outputs) admits more than one reading, including readings considered and dismissed.

---

## `rule:json.integer` (Section B.3)

### Point 1: Out-of-domain integers in operation inputs (`invalid_input` versus `reject`)
- **Quote:** From Section B.3: "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from -9007199254740991 to 9007199254740991 (2^53 - 1), so that every implementation reads it exactly. `rule:json.integer`" And from `id.dict-id` (Section B.4.2): "`width`, an integer from 1 to 2^53 - 1; `seed`, an integer from 0 to 2^53 - 1" (and similarly `0 to 2^53 - 1` in `id.format-feature`).
- **Readings:**
  - **Reading A:** An integer in the JSON file that satisfies `rule:json.integer` (for example `-1` or `0`), when supplied to an input field whose input specification narrows the integer range (such as `width: 0` in `id.dict-id` or `layer: -1` in `id.format-feature`), violates the operation's input specification and therefore produces `{"invalid_input": true}`.
  - **Reading B:** Any value satisfying `rule:json.integer` is a valid integer input, and out-of-range values like `width: 0` in `id.dict-id` or `layer: -1` in `id.format-feature` cause the operation itself to return a rejection result (`{"outcome": "reject"}` or `{"outcome": "reject", "reason": "malformed"}`).
- **Differentiating input:** For `id.format-feature`, `{"models": [{"model_short": "m", "rev7": "0123456"}], "layer": -1, "hook": "resid_post", "arch": "relu", "width": 1024, "seed": 0, "hash_scheme": 5, "hash12": "0123456789ab", "index": null}`. Reading A gives `{"invalid_input": true}`; Reading B gives `{"outcome": "reject", "reason": "malformed"}`. (And for `id.dict-id` with `width: 0`, Reading A gives `{"invalid_input": true}`, whereas `id.dict-id` defines no reject result at all.)
- **Chosen reading and why:** **Reading A.** Each operation explicitly separates its input precondition ("the input is an object with...") from its result cases ("The result is..."). `id.dict-id` has no `"reject"` outcome, proving that integer bounds stated in "the input is..." define input validity (`{"invalid_input": true}`), while `id.format-feature` deliberately widens `width` in its input specification to `0 to 2^53 - 1` precisely so `width: 0` is valid input tested by the operation, whereas `-1` is not. Reading B is dismissed because it contradicts `id.dict-id` having only an `"accept"` outcome.

### Point 2: JSON booleans supplied where an integer is required
- **Quote:** "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from -9007199254740991 to 9007199254740991 (2^53 - 1)"
- **Readings:**
  - **Reading A:** JSON `true` and `false` are booleans, not numbers, and are rejected as `{"invalid_input": true}` wherever an operation's input specification requires an integer.
  - **Reading B:** Because `bool` subclasses `int` in Python (`True == 1`, `False == 0`), `true` and `false` are treated as integers `1` and `0`.
- **Differentiating input:** For `id.dict-id`, `{"arch": "relu", "width": true, "seed": false, "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A gives `{"invalid_input": true}`; Reading B accepts with `dict_id: "relu-1-s0-h5-000000000000"`.
- **Chosen reading and why:** **Reading A.** In RFC 8259 JSON, booleans and numbers are disjoint types. Reading B is a host-language implementation artifact and is dismissed.

---

## `rule:id.name` (Section B.4)

### Point 1: Trailing or consecutive `.` and `-` characters
- **Quote:** "Names: a `model_short`, an alias, a case ID (Section B.12.1) and a truth-set package name are each a name: lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`"
- **Readings:**
  - **Reading A:** Any string whose entire code-point sequence matches `[a-z0-9][a-z0-9.-]*` is a valid name, including strings ending in `.` or `-` (such as `"model-"` or `"v1."`) and strings with consecutive `.` or `-` (such as `"a--b"` or `"a..b"`).
  - **Reading B:** A name may not end with `.` or `-`, or may not contain consecutive `..` or `--` (by analogy with Section B.13 rule IDs, which require "single hyphens between words", or DNS labels).
- **Differentiating input:** For `id.model-ref`, `{"kind": "local", "name": "model--1.", "local_weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A returns `{"outcome": "accept", ...}` with `model_short: "model--1."`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** Both the prose and the parenthetical regex `[a-z0-9][a-z0-9.-]*` constrain only the initial character and the character set of subsequent characters. Where the specification wants single internal hyphens (Section B.13), it says so explicitly ("with single hyphens between words"), and Section B.4.1's one-for-one replacement of disallowed characters by `-` naturally produces trailing and consecutive hyphens. Reading B is dismissed.

### Point 2: Names starting with a digit or consisting entirely of digits
- **Quote:** "lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`"
- **Readings:**
  - **Reading A:** A name may begin with an ASCII digit and may consist solely of digits (such as `"0"` or `"42"`).
  - **Reading B:** Identifier names must start with a letter (like `rule:id.arch` and hook names in `rule:id.site`).
- **Differentiating input:** For `id.model-ref`, `{"kind": "local", "name": "123", "local_weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A accepts; Reading B rejects.
- **Chosen reading and why:** **Reading A.** The rule explicitly states "starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`)". Reading B is dismissed as contradicting the explicit text.

### Point 3: Trailing newline in pattern matching
- **Quote:** "lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`"
- **Readings:**
  - **Reading A:** Every code point in the string must belong to the grammar; a string ending with a newline (code point U+000A) is rejected.
  - **Reading B:** Evaluating `[a-z0-9][a-z0-9.-]*` with a regex engine where `$` matches before a trailing newline (code point U+000A) accepts `"model"` followed by U+000A.
- **Differentiating input:** For `id.model-ref`, `kind: "local"`, `local_weights_hash` equal to 64 `"0"` characters, and `name` equal to `"model"` followed by a trailing newline (code point U+000A). Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", ...}`.
- **Chosen reading and why:** **Reading A.** The prose enumerates the complete set of permitted characters ("lowercase ASCII letters, digits, `.` and `-`"), which excludes U+000A. Reading B is dismissed as a regex-anchoring bug.

### Point 4: Maximum length of a name
- **Quote:** "lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`"
- **Readings:**
  - **Reading A:** There is no upper bound on the length of a name.
  - **Reading B:** Names are implicitly capped at an operating-system filename limit such as 255 bytes because case IDs and local model names name directories.
- **Differentiating input:** For `id.model-ref`, `kind: "local"` with `name` equal to 300 copies of `"a"` and a valid 64-hex `local_weights_hash`. Reading A accepts; Reading B rejects.
- **Chosen reading and why:** **Reading A.** Unlike `rule:id.number` and `rule:json.canonical` (which explicitly specify numeric and nesting limits), `rule:id.name` specifies `*` with no length cap. Reading B is dismissed because no limit appears in the text.

---

## `rule:id.number` (Section B.4)

### Point 1: Upper bound on `n` when a width is written `<n>k`
- **Quote:** From Section B.4: "Numbers in identifiers (a layer, a seed, a hash scheme's version, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 - 1, as in Section B.3). `rule:id.number`" Together with Section B.4.2 `rule:id.width`: "`width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n * 1,024, if and only if it is an exact multiple of 1,024".
- **Readings:**
  - **Reading A:** In `<n>k`, `n` must satisfy `rule:id.number` AND the resulting feature count `width = n * 1024` must satisfy `rule:id.width` (`1 <= width <= 9007199254740991`), which bounds `n` to `1 <= n <= 8796093022207`.
  - **Reading B:** Because `rule:id.number` mentions "the `n` of a width written `<n>k`" as being "at most 9007199254740991", any `n` up to `9007199254740991` is accepted in `<n>k`, even when `n * 1024` exceeds `9007199254740991`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-8796093022208k-s0-h5-0123456789ab"}` (where `8796093022208 * 1024` is `9007199254740992`, i.e., `2^53`). Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B would accept with `width: 9007199254740992` (violating `rule:json.integer`).
- **Chosen reading and why:** **Reading A.** Both `rule:id.number` and `rule:id.width` apply to a dictionary ID, and `rule:id.width` explicitly caps the number of features at `9007199254740991`, matching `rule:json.integer` for `id.parse-feature`'s integer `width` output and `id.format-feature`'s integer `width` input. Reading B is dismissed.

### Point 2: Interaction of `0` in `rule:id.number` with per-field bounds (`width` versus `hash_scheme`)
- **Quote:** "Numbers in identifiers (a layer, a seed, a hash scheme's version, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 - 1, as in Section B.3). `rule:id.number`"
- **Readings:**
  - **Reading A:** `rule:id.number` allows `0` for every listed number unless another rule imposes a stricter bound: `rule:id.width` requires `width >= 1` (rejecting both `"0"` and `"0k"`), whereas `layer`, `seed`, `hash_scheme` (`h0`), and `index` (when `width >= 1`) may all be `0`.
  - **Reading B:** `hash_scheme` cannot be `0` (because historical hash scheme versions in Section B.14 started at `1`), or conversely `"0k"` / `"0"` is allowed as a width because `rule:id.number` allows `0`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h0-0123456789ab"}`. Reading A accepts with `hash_scheme: 0`; the `hash_scheme >= 1` variant of Reading B rejects it as `"malformed"`. Conversely, on `{"text": "m@0123456/0.resid_post/relu-0k-s0-h5-0123456789ab"}`, Reading A rejects as `"malformed"` while the `0`-width variant of Reading B accepts.
- **Chosen reading and why:** **Reading A.** `rule:id.width` explicitly specifies "from 1 to 9007199254740991", whereas `rule:id.scheme-mark` imposes no `>= 1` restriction and `id.format-feature` explicitly specifies `hash_scheme` as an integer "from 0 to 2^53 - 1". Reading B is dismissed.

### Point 3: Non-ASCII Unicode decimal digits
- **Quote:** "are ASCII digits with no sign and no leading zero, except `0` itself"
- **Readings:**
  - **Reading A:** Only ASCII characters `'0'` through `'9'` (code points U+0030 through U+0039) are accepted.
  - **Reading B:** Unicode decimal digits accepted by `str.isdigit()` or `int()` in Python (such as the code point U+0661, Arabic-Indic digit one) are accepted.
- **Differentiating input:** For `id.parse-feature`, `text` equal to `"m@0123456/0.resid_post/relu-1k-s"` + the code point U+0661 + `"-h5-0123456789ab"`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B accepts with `seed: 1`.
- **Chosen reading and why:** **Reading A.** The specification explicitly says "ASCII digits". Reading B is dismissed as a host-language `int()`/`isdigit()` pitfall.

---

## Opening Clause: Malformed or Unsupported (Section B.4)

### Point 1: Precedence when an identifier has both an unsupported component and a malformed component
- **Quote:** "Malformed or unsupported: a reader rejects an identifier that breaks any rule of this section as malformed. It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported."
- **Readings:**
  - **Reading A:** `"malformed"` strictly takes precedence over `"unsupported"` across the entire identifier, regardless of component order. An identifier with an unsupported hook or reserved site early in the string and a malformed `dict_id` or out-of-bounds `index` later in the string is rejected as `"malformed"`.
  - **Reading B:** A left-to-right parser that checks `site` before `dict_id` or `index` stops as soon as it sees a reserved site or undefined hook and returns `"unsupported"`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.future_hook/relu-1k-s0-h5-0123456789ab:1024"}` (where `0.future_hook` has an undefined hook, and `index` `1024` breaks `rule:id.index` because `1024` is not less than `width` `1024`). Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B returns `{"outcome": "reject", "reason": "unsupported"}`.
- **Chosen reading and why:** **Reading A.** Both Section B.4 ("It rejects one that breaks none, but has...") and Section B.4.3 `id.parse-feature` ("`{"outcome": "reject", "reason": "malformed"}` when the text isn't a feature ID or a dictionary reference as Section B.4 defines them; otherwise `{"outcome": "reject", "reason": "unsupported"}`...") explicitly require that no rule of Section B.4 be broken before `"unsupported"` can apply. Reading B is dismissed.

### Point 2: Whether anything other than `arch`, `hook`, or `site` can produce `"unsupported"`
- **Quote:** "It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported."
- **Readings:**
  - **Reading A:** Only those three components (`arch` matching `rule:id.arch` syntax, `hook` matching `rule:id.site` syntax, or `site` matching `rule:id.site-reserved` syntax) can yield `"unsupported"`. In particular, a `hash_scheme` value other than `5` (such as `h4` or `h6`) is accepted rather than rejected as `"unsupported"`.
  - **Reading B:** An unknown `hash_scheme` (anything other than `5`) also produces `"unsupported"`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h4-0123456789ab:0"}`. Reading A returns `{"outcome": "accept", ...}` with `hash_scheme: 4`; Reading B returns `{"outcome": "reject", "reason": "unsupported"}`.
- **Chosen reading and why:** **Reading A.** Both Section B.4 and `id.parse-feature` enumerate the exact three sources of `"unsupported"` ("an `arch`, a hook or a site this appendix doesn't define"), and `id.format-feature` accepts any integer `hash_scheme` from `0` to `2^53 - 1`. Reading B is dismissed.
