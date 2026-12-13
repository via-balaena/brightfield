# Readings for Section B.7 (Provenance)

This file covers `rule:provenance.config-hash` and Operation `provenance.config-hash`. (The other rule ID in Section B.7, `rule:provenance.input-hash`, specifies how provenance records input identifiers and is not used by `provenance.config-hash`.)

---

## `rule:provenance.config-hash`

### Point 1: Arbitrary JSON object versus fixed schema or secret-filtering rules
- **Quote:** "`config_hash`: SHA-256 of the canonical JSON (§B.3) of the run's settings, an object. Which settings each command records is defined with the command. `rule:provenance.config-hash`" alongside "Provenance MUST NOT contain secrets. Where an environment variable was used, record its name, never its value." and Section B.3 `rule:json.hashed-object`: "Hashed objects: the objects whose contents this appendix hashes, the `encoder` of a dictionary (§B.6.3) and a synthetic generator's `generator.json` (§B.12.4), have no default values: each holds every key this appendix defines for it, and no other."
- **Readings:**
  - **Reading A:** Any JSON object that satisfies `rule:json.canonical` (including an empty object `{}` and objects with arbitrary keys and nested JSON values up to depth 32) is accepted and hashed. Neither `rule:json.hashed-object` nor any secret-detection heuristic applies to `config_hash`.
  - **Reading B:** Rejecting empty settings `{}` or attempting to reject objects containing secret-like keys, or treating settings as a fixed-schema `json.hashed-object`.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{}'` (or `'{"api_key_env": "OPENAI_API_KEY"}'`). Reading A returns `{"outcome": "accept", ...}`; Reading B rejects at least one of them.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). `rule:json.hashed-object` explicitly restricts itself to `encoder` and `generator.json`; Section B.7 explicitly states that which settings are recorded depends on each command, and Operation `provenance.config-hash` specifies exact rejection criteria ("when the text isn't JSON, breaks rule `json.canonical`, or isn't an object").

---

## Operation `provenance.config-hash`

### Point 1: Number rounding in `text` (omission of explicit cross-reference to `json.canonicalize`)
- **Quote:** "Operation `provenance.config-hash` (§B.13): the input is an object with exactly one key, `text`, a string holding the settings as JSON text. The result is `{"outcome": "accept", "config_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when the text isn't JSON, breaks rule `json.canonical`, or isn't an object." (Compare Operation `id.generator-hash` in Section B.4.1: "when the text isn't JSON or breaks rule `json.canonical`, with numbers read as operation `json.canonicalize` reads them".)
- **Readings:**
  - **Reading A:** Numbers inside `text` are rounded to the nearest IEEE 754 `f64`, ties to even (rejecting only numbers that round to an infinite `f64`), exactly as in `json.canonicalize` and `id.generator-hash`.
  - **Reading B:** Because Operation `provenance.config-hash` does not repeat "with numbers read as operation `json.canonicalize` reads them", integer literals outside `±(2^53 - 1)` or decimals not exactly equal to an `f64` are rejected.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{"lr": 0.1, "big": 9007199254740993}'`. Reading A returns `{"outcome": "accept", ...}` (hashing `{"big":9007199254740992,"lr":0.1}`); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). `rule:json.canonical` normatively adopts RFC 8785 (JCS), which operates on IEEE 754 double-precision numbers, and `rule:json.canonical` itself says "no number that rounds to an infinite f64"; `id.generator-hash` only added the reminder because `rule:synth.config` otherwise constrains `generator.json`'s integer fields to `rule:json.integer`.

### Point 2: Non-JSON `text` string (`{"outcome": "reject"}` versus `{"invalid_input": true}`)
- **Quote:** "the input is an object with exactly one key, `text`, a string holding the settings as JSON text. The result is `{"outcome": "accept", "config_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when the text isn't JSON, breaks rule `json.canonical`, or isn't an object."
- **Readings:**
  - **Reading A:** Every JSON object with the sole key `"text"` mapped to any string is valid input for `provenance.config-hash`: when that string is not valid JSON (e.g. `"{"`), breaks `rule:json.canonical`, or parses to a non-object (e.g. `"[]"`), the result is `{"outcome": "reject"}`. Only inputs that are not an object with sole key `"text"` mapped to a string (e.g. `{"text": 1}` or `{}`) return `{"invalid_input": true}`.
  - **Reading B:** Reading "a string holding the settings as JSON text" as an input-validity precondition, so `{"text": "{"}` or `{"text": "[]"}` returns `{"invalid_input": true}`.
- **Distinguishing input:** `{"text": "{"}`. Reading A returns `{"outcome": "reject"}`; Reading B returns `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The second sentence explicitly specifies `{"outcome": "reject"}` "when the text isn't JSON, breaks rule `json.canonical`, or isn't an object", which would be unreachable under Reading B.
