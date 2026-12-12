# Readings noticed during implementation and testing

## `rule:id.feature` and Operation `id.parse-feature` (§B.4.3)

### Point 1: Two-model dictionary references (without `:<index>`)
- **Quote:** "Two-model dictionaries (diff-SAEs, crosscoders): `<model_ref_A>~<model_ref_B>/<site>/<dict_id>:<index>` ... A feature ID holds one model reference or two. `rule:id.feature`" and "Dictionary reference: a feature ID without `:<index>` identifies a whole dictionary; FVF headers use it (§B.11.1)."
- **Readings:**
  - **Reading A:** Both single-model and two-model feature IDs without `:<index>` are valid dictionary references accepted by `id.parse-feature` with `"index": null`.
  - **Reading B:** Dictionary references are defined only for single-model dictionaries.
- **Distinguishing input:** `id.parse-feature` with `{"text": "smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s42-9c0d1e5a7f31"}` returns `{"outcome": "accept", ..., "index": null}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "a feature ID without `:<index>`" applies to any feature ID (one or two model references), and §B.11.3's `diff-sae` example uses two-model dictionary references in `##diff_dicts=`.

## `--compute` input parsing (`BRIEF.md` / §B.13)

### Point 1: Non-`json.integer` numbers and duplicate keys inside `--compute` inputs
- **Quote:** "`python3 -I check.py --compute FILE`: `FILE` is a JSON object `{"op": OP, "inputs": [...]}`. Print a JSON array holding one result per input, in order: the operation's result object, or `{"invalid_input": true}` for an input that isn't valid input for `OP`."
- **Readings:**
  - **Reading A:** Because `FILE` is a batch harness intended to carry invalid operation inputs alongside valid ones, numbers such as `-0` or `1.5` (or inner duplicate keys) inside an element of `inputs` do not abort the whole `FILE`; tokens that fail `rule:json.integer` are preserved as non-integer numbers so integer-typed operation fields reject that item with `{"invalid_input": true}` (while `dict.weights-hash`'s unchecked `encoder` object can still canonicalize finite floats per RFC 8785).
  - **Reading B:** Parse `FILE` with Python's `json.loads` (which silently turns `-0` into integer `0`, accepting `-0` where an integer is required) or reject the entire `FILE` if any element of `inputs` contains a non-integer number.
- **Distinguishing input:** `--compute` with `op` set to `"dict.check-encoder"` and `inputs` holding two items — first an object with `text` equal to `"{}"` and `width` equal to `-0`, second an object with `text` equal to the valid `relu` encoder JSON string and `width` equal to `8` — outputs `[{"invalid_input": true}, {"outcome": "accept", ...}]` under Reading A, and either accepts `width: -0` as `0` or aborts `FILE` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `-0` violates `rule:json.integer` and one invalid item in `inputs` should yield `{"invalid_input": true}` rather than aborting the batch or coercing `-0` to `0`.
