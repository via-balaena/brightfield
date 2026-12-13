# Readings for Section B.4.3 (Feature ID) and Section B.4.4 (Hooks)

This file records every point where the specification text for Section B.4.3's rules (`rule:id.feature`, `rule:id.site`, `rule:id.site-reserved`, `rule:id.index`, `rule:id.dict-ref-across-files`, `rule:id.short-form`), Section B.4.4's hook rules (`rule:hook.resid-pre`, `rule:hook.attn-out`, `rule:hook.mlp-in`, `rule:hook.mlp-out`, `rule:hook.resid-post`, `rule:hook.synthetic`, `rule:hook.moe-block`), and operations `id.parse-feature`, `id.format-feature`, and `id.resolve-short` admits more than one reading, including readings considered and dismissed.

---

## `rule:id.feature`

### Point 1: Two-model identifiers with identical model references or hook `synthetic`
- **Quote:** "Two-model dictionaries (diff-SAEs, crosscoders): `<model_ref_A>~<model_ref_B>/<site>/<dict_id>:<index>` ... A feature ID holds one model reference or two. `rule:id.feature`"
- **Readings:**
  - **Reading A:** One or two valid model references are accepted regardless of whether `<model_ref_A>` and `<model_ref_B>` are equal strings and regardless of whether `<site>` is `0.synthetic`; zero or three or more `~`-separated model references are rejected as `"malformed"`.
  - **Reading B:** `<model_ref_A>` and `<model_ref_B>` must differ, or `0.synthetic` is restricted to single-model identifiers.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456~m@0123456/0.synthetic/relu-1k-s0-h5-0123456789ab:0"}`. Reading A accepts; Reading B rejects as `"malformed"`.
- **Chosen reading and why:** **Reading A.** Neither `rule:id.feature` nor `rule:id.site` requires the two model references to be distinct (indeed two distinct local models could even collide on 7-character `rev7`, or a sham comparison could pair identical refs), nor restricts `0.synthetic` to one model. Reading B is dismissed.

---

## `rule:id.site` and `rule:id.site-reserved`

### Point 1: Syntactic boundary between `rule:id.site` and `rule:id.site-reserved` (malformed layer or `1.synthetic` versus reserved site)
- **Quote:** "Site `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`. The digits are the zero-based layer index, a number; the rest is the hook, one of the names Section B.4.4 defines, and `synthetic` only with layer `0`. A hook of this form that Section B.4.4 doesn't define is unsupported, not malformed. `rule:id.site`" And: "Reserved sites: a non-empty site of any other form, made only of `[a-z0-9._-]`, is reserved for dictionaries that read one site and write another, such as transcoders (Phase 5). It is unsupported, not malformed. `rule:id.site-reserved`"
- **Readings:**
  - **Reading A:** "form" in both bullets refers to the syntactic pattern of the first sentence of `rule:id.site`: `[0-9]+` followed by `.` followed by `[a-z][a-z0-9_]*`.
    - Any site matching `[0-9]+.[a-z][a-z0-9_]*` has the `<layer>.<hook>` form and is governed by `rule:id.site` (not `rule:id.site-reserved`). Within `rule:id.site`: if the digits break `rule:id.number` (leading zero as in `"01.resid_post"` or `"01.unknown_hook"`, or value above `9007199254740991`), or if the hook is `"synthetic"` with a valid non-zero layer (as in `"1.synthetic"`), the site breaks `rule:id.site` and is `"malformed"`; if `<layer>` is a valid number and `<hook>` is not defined in Section B.4.4, it is `"unsupported"`.
    - Any non-empty site NOT matching `[0-9]+.[a-z][a-z0-9_]*` whose characters all lie in `[a-z0-9._-]` (such as `"0.mlp_in-0.mlp_out"`, `"0.mlp_in-mlp_out"`, `"embed"`, `"0.1"`, `"0._x"`, or `"-"`) is "a non-empty site of any other form, made only of `[a-z0-9._-]`" under `rule:id.site-reserved`, and is `"unsupported"` (provided the rest of the identifier breaks no rule).
    - An empty site or a site containing any character outside `[a-z0-9._-]` is `"malformed"`.
  - **Reading B:** Any site containing a single `.` with ASCII digits on the left (such as `"0.mlp_in-mlp_out"`, `"0._x"`, or `"0.1"`) is treated as an attempted `<layer>.<hook>` and rejected as `"malformed"`, reserving `rule:id.site-reserved` only for sites without `<digits>.` at the start or with multiple dots.
  - **Reading C:** Any site failing `rule:id.site` whose characters all belong to `[a-z0-9._-]` (including `"01.resid_post"`, `"9007199254740992.resid_post"`, and `"1.synthetic"`) falls through to `rule:id.site-reserved` and is rejected as `"unsupported"` rather than `"malformed"`.
- **Differentiating input:**
  1. Between Reading A and Reading C: `id.parse-feature` on `{"text": "m@0123456/01.resid_post/relu-1k-s0-h5-0123456789ab:0"}` and `{"text": "m@0123456/1.synthetic/relu-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}` for both; Reading C returns `{"outcome": "reject", "reason": "unsupported"}`.
  2. Between Reading A and Reading B: `id.parse-feature` on `{"text": "m@0123456/0.mlp_in-mlp_out/relu-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "unsupported"}`; Reading B returns `{"outcome": "reject", "reason": "malformed"}`.
- **Chosen reading and why:** **Reading A.** Reading C is dismissed because it would make every requirement in `rule:id.site` (valid number for `<layer>`, "`synthetic` only with layer `0`", and hook starting with a letter) unreachable as `"malformed"`, since all digits, `.`, lowercase letters, and `_` already belong to `[a-z0-9._-]`; moreover `rule:id.site` specifically exempts only "A hook of this form that Section B.4.4 doesn't define" as unsupported, implying other violations of `rule:id.site` are malformed. Reading B is dismissed because `rule:id.site` states the exact syntactic form ("ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`"), and `rule:id.site-reserved` immediately covers "a non-empty site of any other form, made only of `[a-z0-9._-]`" (specifically adding `-` so intra-layer or inter-layer transcoder sites like `0.mlp_in-mlp_out` or `0.mlp_in-0.mlp_out` are reserved rather than malformed).

---

## Section B.4.4 Hooks (`rule:hook.resid-pre`, `rule:hook.attn-out`, `rule:hook.mlp-in`, `rule:hook.mlp-out`, `rule:hook.resid-post`, `rule:hook.synthetic`, `rule:hook.moe-block`)

### Point 1: Exact set of six hook names and status of `rule:hook.moe-block`
- **Quote:** Table listing `resid_pre` (`rule:hook.resid-pre`), `attn_out` (`rule:hook.attn-out`), `mlp_in` (`rule:hook.mlp-in`), `mlp_out` (`rule:hook.mlp-out`), `resid_post` (`rule:hook.resid-post`), and `synthetic` (`rule:hook.synthetic`), followed by: "Mixture-of-experts layers: in a layer with a mixture-of-experts block in the MLP's place, `mlp_in` is the tensor the block's router and its experts receive, and `mlp_out` is the tensor the block adds to the residual stream ... `rule:hook.moe-block`"
- **Readings:**
  - **Reading A:** Section B.4.4 defines exactly six hook names, written with underscores: `"resid_pre"`, `"attn_out"`, `"mlp_in"`, `"mlp_out"`, `"resid_post"`, and `"synthetic"`. `rule:hook.moe-block` defines how `"mlp_in"` and `"mlp_out"` apply to mixture-of-experts layers and does NOT define `"moe_block"` as a seventh hook name (so `"0.moe_block"` has an undefined hook and is rejected as `"unsupported"`).
  - **Reading B:** `"moe_block"` is also accepted as a defined hook name because its paragraph carries the rule ID `rule:hook.moe-block`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.moe_block/relu-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "unsupported"}`; Reading B returns `{"outcome": "accept", ...}`.
- **Chosen reading and why:** **Reading A.** The MoE paragraph explicitly explains that MoE layers reuse `mlp_in` and `mlp_out` ("One expert's output and the router's choices have no hooks"), and only the six rows in the hook table define hook names. Reading B is dismissed.

---

## `rule:id.index`

### Point 1: Strict upper bound `index < width` using full feature count for `<n>k`
- **Quote:** "`index`: the zero-based feature index, a number less than the dictionary's width. `rule:id.index`"
- **Readings:**
  - **Reading A:** `index` must satisfy `rule:id.number` and `0 <= index < width`, where `width` for `<n>k` is `n * 1024` (so for `1k`, `index` `1023` is accepted and `index` `1024` is rejected as `"malformed"`).
  - **Reading B:** `index <= width` (off-by-one inclusive bound), or comparing `index` against `n` (`1`) rather than `n * 1024` (`1024`).
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:1024"}`. Reading A rejects as `"malformed"`; inclusive Reading B accepts.
- **Chosen reading and why:** **Reading A.** "zero-based feature index, a number less than the dictionary's width" unambiguously means `0 <= index < width` with `width = n * 1024`. Reading B is dismissed.

---

## `rule:id.dict-ref-across-files`

### Point 1: Trailing colon with empty index
- **Quote:** "Dictionary reference: a feature ID without `:<index>` identifies a whole dictionary"
- **Readings:**
  - **Reading A:** A dictionary reference omits both `:` and `<index>`; a trailing `:` with nothing after it (such as `"m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:"`) is neither a dictionary reference nor a valid `:<index>` and is rejected as `"malformed"`.
  - **Reading B:** A trailing `:` with empty index is treated as `index: null`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B accepts with `index: null`.
- **Chosen reading and why:** **Reading A.** "without `:<index>`" omits the colon and index together. Reading B is dismissed.

---

## `rule:id.short-form`

### Point 1: Exact `:<index>` syntax without leading zeros or whitespace
- **Quote:** "Short form: `:<index>`, where `index` is a number, stands for the feature ID `<reference>:<index>`, where `<reference>` is the dictionary reference that the file's format binds to the field holding the short form. ... A short form is malformed in a field with no binding, and when its index isn't less than the bound dictionary's width. `rule:id.short-form`"
- **Readings:**
  - **Reading A:** A short form is strictly `":"` followed by a valid `rule:id.number` (`"0"` or `[1-9][0-9]*` up to `9007199254740991`), with `index < width` of the bound dictionary; `":00"`, `":01"`, `"0"` (missing colon), `": 0"`, and `":+0"` are rejected.
  - **Reading B:** Bare digits `"0"` without a leading colon or leading zeros `":01"` are accepted as short forms.
- **Differentiating input:** For `id.resolve-short`, `{"binding": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab", "text": ":01"}`. Reading A returns `{"outcome": "reject"}`; Reading B accepts.
- **Chosen reading and why:** **Reading A.** `:<index>` requires the leading `:` and requires `index` to be a `number` (`rule:id.number`, which forbids leading zeros). Reading B is dismissed.

---

## Operation `id.parse-feature`

### Point 1: Checking `index < width` even when `arch` or `site` is unsupported
- **Quote:** "The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't a feature ID or a dictionary reference as Section B.4 defines them; otherwise `{"outcome": "reject", "reason": "unsupported"}` when its `arch`, hook or site is one this appendix doesn't define; otherwise `{"outcome": "accept"}` with the parts..."
- **Readings:**
  - **Reading A:** Because an unsupported `arch` (such as `"gated"`) or unsupported site/hook still leaves `<width>` in `<dict_id>` syntactically well-defined, `rule:id.index` (`index < width`) and all other structural rules of Section B.4 are still checked; if `index >= width` (or `<dict_id>` is malformed), the result is `"malformed"`, not `"unsupported"`.
  - **Reading B:** `index < width` is only checked after confirming `arch` and `site` are supported, returning `"unsupported"` when `arch` is `"gated"` and `index >= width`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/0.mlp_in-0.mlp_out/gated-1k-s0-h5-0123456789ab:1024"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B returns `{"outcome": "reject", "reason": "unsupported"}`.
- **Chosen reading and why:** **Reading A.** Both Section B.4's opening rule ("It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported") and `id.parse-feature`'s `"when ... malformed; otherwise ... unsupported"` ordering require checking `rule:id.index` first. Reading B is dismissed.

---

## Operation `id.format-feature`

### Point 1: Literal delegation to `id.parse-feature` versus component-first validation when a field smuggles delimiters into an unsupported form
- **Quote:** "The text they give is each model's `<model_short>@<rev7>`, joined by `~`; then `/`, the layer, `.`, the hook and `/`; then `<arch>-<width>-s<seed>-h<hash_scheme>-<hash12>`; then `:` and the index, unless `index` is null. Each integer is written in decimal, and the width as rule `id.width` says. The result is `{"outcome": "accept", "text": ...}` when operation `id.parse-feature` accepts that text and gives back these parts; the result that operation gives when it rejects the text; and `{"outcome": "reject", "reason": "malformed"}` otherwise."
- **Readings:**
  - **Reading A (Literal 3-branch delegation):** Construct `text` according to the template (writing `width` as `<n>k` when `width >= 1` and `width % 1024 == 0`, and in decimal otherwise) and run `id.parse-feature` on `text`. If `id.parse-feature` accepts `text` and its returned parts equal the input parts, return `{"outcome": "accept", "text": text}`; if `id.parse-feature` rejects `text`, return that exact rejection result; otherwise (when `id.parse-feature` accepts `text` with different parts, for instance because `model_short` contained `"a@0123456~b"` or `hash12` contained `"0123456789ab:0"` while `index` was `null`), return `{"outcome": "reject", "reason": "malformed"}`.
  - **Reading B (Component-first syntax validation):** Validate each input string against its individual non-delimiter grammar first (`model_short` against `rule:id.name`, `rev7` against 7 hex chars, `hook` against `[a-z][a-z0-9_]*`, `arch` against `[a-z][a-z0-9]*`, `hash12` against 12 hex chars), returning `{"outcome": "reject", "reason": "malformed"}` before checking `"unsupported"`.
- **Differentiating input:** For `id.format-feature`, `{"models": [{"model_short": "m", "rev7": "0123456"}], "layer": 0, "hook": "mlp_in-0.mlp_out", "arch": "relu", "width": 1024, "seed": 0, "hash_scheme": 5, "hash12": "0123456789ab", "index": 0}` (or `{"models": [{"model_short": "a@0123456~b", "rev7": "0123456"}], "layer": 0, "hook": "resid_post", "arch": "gated", "width": 1024, "seed": 0, "hash_scheme": 5, "hash12": "0123456789ab", "index": 0}`). Under Reading A, formatting produces `"m@0123456/0.mlp_in-0.mlp_out/relu-1k-s0-h5-0123456789ab:0"`, which `id.parse-feature` rejects as `{"outcome": "reject", "reason": "unsupported"}` (`rule:id.site-reserved`), and `id.format-feature` returns `"the result that operation gives when it rejects the text"`, namely `{"outcome": "reject", "reason": "unsupported"}`. Under Reading B, `"mlp_in-0.mlp_out"` fails the `[a-z][a-z0-9_]*` hook check (and `"a@0123456~b"` fails `rule:id.name`) first, returning `{"outcome": "reject", "reason": "malformed"}`.
- **Chosen reading and why:** **Reading A.** The specification states the exact algorithm in three exhaustive branches, and the third branch (`"and gives back these parts; ... and {"outcome": "reject", "reason": "malformed"} otherwise"`) would be dead/unreachable under Reading B (because if each component were pre-validated against its delimiter-free grammar, `id.parse-feature` could never accept `text` and return different parts). The presence of that round-trip equality check proves that `id.format-feature` formats `text` first and delegates directly to `id.parse-feature`. Reading B is dismissed.

### Point 2: `models` array with 0 elements or 3 or more elements (`malformed` versus `invalid_input`)
- **Quote:** "the input is an object with exactly the keys of operation `id.parse-feature`'s accepted result other than `outcome`: `models`, an array of objects, each with exactly the keys `model_short` and `rev7`, strings; `hook`, `arch` and `hash12`, strings; `layer`, `width`, `seed` and `hash_scheme`, integers from 0 to 2^53 - 1; and `index`, null or an integer from 0 to 2^53 - 1."
- **Readings:**
  - **Reading A:** Any JSON array of `{"model_short": <string>, "rev7": <string>}` objects (including `[]` or an array of 3 objects) satisfies the input specification and is evaluated by the operation, which formats `text`, sees `id.parse-feature` reject it, and returns `{"outcome": "reject", "reason": "malformed"}`.
  - **Reading B:** `models` must have length 1 or 2 to be valid input, so `models: []` or 3 models yields `{"invalid_input": true}`.
- **Differentiating input:** For `id.format-feature`, `{"models": [], "layer": 0, "hook": "resid_post", "arch": "relu", "width": 1024, "seed": 0, "hash_scheme": 5, "hash12": "0123456789ab", "index": 0}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B returns `{"invalid_input": true}`.
- **Chosen reading and why:** **Reading A.** Notice how `id.format-feature` intentionally defines wider input types than valid feature parts (for example `width` is "integers from 0 to 2^53 - 1", including `0`, and strings are unconstrained strings, and `models` is "an array of objects", not "an array of one or two objects") so that `id.format-feature` itself rejects `width: 0`, `models: []`, and 3-model arrays as `"malformed"`. Reading B is dismissed.

### Point 3: Formatting `width: 0` in `id.format-feature`
- **Quote:** "`layer`, `width`, `seed` and `hash_scheme`, integers from 0 to 2^53 - 1 ... Each integer is written in decimal, and the width as rule `id.width` says."
- **Readings:**
  - **Reading A:** Format `width: 0` as `"0"` (applying `<n>k` only for positive multiples of `1024`, since `rule:id.width` applies to widths from `1` to `2^53 - 1`).
  - **Reading B:** Format `width: 0` as `"0k"` (since `0 % 1024 == 0`).
- **Differentiating input:** None for the final return value of `id.format-feature`: `id.parse-feature` rejects both `"0"` and `"0k"` as `{"outcome": "reject", "reason": "malformed"}` (even when `arch` or `hook` is unsupported, because `"malformed"` takes precedence over `"unsupported"`).
- **Chosen reading and why:** **Reading A** (writing `"0"` when `width == 0`, and `<n>k` when `width > 0 and width % 1024 == 0`), noting that both Reading A and Reading B produce identical observable outputs on all inputs.

---

## Operation `id.resolve-short`

### Point 1: `binding` is a full feature ID (with `:<index>`) or a rejected dictionary reference (`invalid_input` versus `reject`)
- **Quote:** "Operation `id.resolve-short` (Section B.13): the input is an object with exactly two keys: `binding`, null or a dictionary reference that operation `id.parse-feature` accepts; and `text`, a string. The result is `{"outcome": "accept", "feature": ...}`, the feature ID that the short form `text` stands for in a field bound to `binding`, or `{"outcome": "reject"}` when `binding` is null, when `text` isn't a short form, or when its index isn't less than the width of `binding`'s dictionary."
- **Readings:**
  - **Reading A:** `binding` must be either `null` or a string that is both a dictionary reference (`index` is `null`, i.e., without `:<index>`) AND accepted by `id.parse-feature`. If `binding` is a malformed string, an unsupported dictionary reference, or a full feature ID (which `id.parse-feature` accepts with non-null `index`), the input violates the input specification and yields `{"invalid_input": true}`.
  - **Reading B:** A full feature ID in `binding` (which `id.parse-feature` accepts, though it is a feature ID rather than a dictionary reference) is accepted as `binding`, or an invalid `binding` string yields `{"outcome": "reject"}`.
- **Differentiating input:** For `id.resolve-short`, `{"binding": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:0", "text": ":1"}` (and `{"binding": "not-a-ref", "text": ":1"}`). Reading A returns `{"invalid_input": true}` for both; Reading B either resolves or returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** Section B.4.3 defines "dictionary reference" specifically as "a feature ID without `:<index>`", `id.resolve-short` places "`null` or a dictionary reference that operation `id.parse-feature` accepts" inside "the input is..." (parallel to `version.check` in Section B.2 and `dict.encode` in Section B.6.3), and the rejection list (`"when binding is null, when text isn't a short form, or when its index isn't less than the width of binding's dictionary"`) omits invalid `binding` strings. Reading B is dismissed.

### Point 2: `text` is already a full feature ID
- **Quote:** "or `{"outcome": "reject"}` when `binding` is null, when `text` isn't a short form, or when its index isn't less than the width of `binding`'s dictionary."
- **Readings:**
  - **Reading A:** `id.resolve-short` only resolves short forms (`:<index>`); when `text` is a full feature ID (such as `"m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:1"`), `text` is not a short form, so the result is `{"outcome": "reject"}`.
  - **Reading B:** A full feature ID in `text` is passed through as already resolved.
- **Differentiating input:** For `id.resolve-short`, `{"binding": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab", "text": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:1"}`. Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", "feature": "m@0123456/0.resid_post/relu-1k-s0-h5-0123456789ab:1"}`.
- **Chosen reading and why:** **Reading A.** The text explicitly requires rejecting "when `text` isn't a short form". Reading B is dismissed.
