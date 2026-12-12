# Readings for §B.12 Truth-set packages (§B.12.4 Synthetic generators)

Note: `rule:synth.values` constrains the numerical contents of tensors `E` and `sparsity` (unit norm rows and probabilities in `0` to `1`), which are absent from `synth.check`'s input (0 points).

## `rule:synth.config`

### Point 1: Relationship between `n_samples` and `samples_per_document`
- **Quote:** "`n_features`, `d` (the activation dimension), `n_samples`, and `samples_per_document` (consecutive samples grouped into a pseudo-document, so document-level rules apply), each an integer of at least 1"
- **Readings:**
  - **Reading A:** `n_samples` and `samples_per_document` are independently required only to be `rule:json.integer` integers from `1` to `9007199254740991`; `n_samples` need not be divisible by or greater than or equal to `samples_per_document`.
  - **Reading B:** `n_samples` must be at least `samples_per_document` (or an exact multiple of `samples_per_document`).
- **Distinguishing input:** `synth.check` with valid `tensors` and `generator.json` having `n_samples: 5` and `samples_per_document: 10` returns `{"outcome": "accept"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the text states only "each an integer of at least 1", whereas coupled field constraints (such as `low <= high`) are always stated explicitly.

### Point 2: Integer tokens vs general JSON numbers on `seed` and `noise_std`
- **Quote:** "`seed`, an integer of at least 0; `noise_std`, the standard deviation of the Gaussian noise added to each activation value, a number of at least 0; and `magnitude`, the distribution of active values, an object that is either `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`. Integers are written as rule `json.integer` says; other numbers are any JSON number, read as the nearest f64."
- **Readings:**
  - **Reading A:** The five integer fields (`n_features`, `d`, `n_samples`, `samples_per_document`, `seed`) must satisfy `rule:json.integer` on their raw JSON tokens (rejecting `1.0`, `1e0`, `-0`, and integers above `2^53 - 1` as `malformed`), while the non-integer numeric fields (`noise_std`, `low`, `high`, `mean`) accept any RFC 8259 JSON number (including integer literals like `0` or `1`, `-0`, fractions, and exponents) whose nearest `f64` is finite and satisfies the domain inequality.
  - **Reading B:** Either `-0` / `0.0` is accepted on integer fields after rounding to `f64`, or integer literals without a decimal point (such as `"noise_std": 0`) are rejected on "other numbers".
- **Distinguishing input:** `synth.check` with `"seed": -0` and `"noise_std": -0` returns `{"outcome": "reject", "reason": "malformed"}` (due to `"seed": -0`) while `"seed": 0, "noise_std": -0` returns `{"outcome": "accept"}` under Reading A, whereas Reading B either accepts `"seed": -0` or rejects `"noise_std": 0`.
- **Choice:** Reading A. Dismissed Reading B because "Integers are written as rule `json.integer` says; other numbers are any JSON number, read as the nearest f64" distinguishes integer-typed fields from real-valued fields and in RFC 8259 integers are JSON numbers.

### Point 3: Evaluating `noise_std >= 0`, `low <= high`, and `mean > 0` after vs before rounding to `f64`
- **Quote:** "`noise_std` ... a number of at least 0; and `magnitude` ... `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`. Integers are written as rule `json.integer` says; other numbers are any JSON number, read as the nearest f64."
- **Readings:**
  - **Reading A:** Each non-integer number is first rounded to the nearest IEEE 754 `f64` (ties to even; infinite `f64` rejected by `rule:json.canonical`), and `noise_std >= 0.0`, `low <= high`, and `mean > 0.0` are checked on those `f64` values. Thus `"mean": 1e-400` rounds to `0.0` and fails `mean > 0` (`malformed`), while `"low": 1.00000000000000001, "high": 1.0` both round to `1.0` and pass `low <= high` (`accept`).
  - **Reading B:** The inequalities `noise_std >= 0`, `low <= high`, and `mean > 0` are checked on the exact mathematical decimal value of the JSON token before rounding to `f64` (accepting `"mean": 1e-400` and rejecting `"low": 1.00000000000000001, "high": 1.0`).
- **Distinguishing input:** `synth.check` with valid `tensors` and `"magnitude": {"kind": "exponential", "mean": 1e-400}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "read as the nearest f64" states how a reader reads those numbers (and an exponential distribution parameterized by an `f64` `mean` that underflowed to `0.0` would violate `mean > 0` at sampling time).

### Point 4: Non-string vs unknown string values of `magnitude.kind`
- **Quote:** "and `magnitude`, the distribution of active values, an object that is either `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`. ... A `kind` other than these two is unsupported."
- **Readings:**
  - **Reading A:** `magnitude` must be a JSON object containing `"kind"` mapped to a JSON string; if `"kind"` is missing or not a string (for example `123` or `null`), it is `malformed`. Any string value for `"kind"` other than `"uniform"` or `"exponential"` (including strings with underscores, hyphens, or empty string) is `unsupported`.
  - **Reading B:** Non-string values of `"kind"` (such as `123`) are also treated as "A `kind` other than these two" and return `unsupported`.
  - **Reading C:** Unknown string values of `"kind"` must match an identifier pattern such as `[a-z][a-z0-9]*` or `rule:id.name` to be `unsupported`, otherwise returning `malformed`.
- **Distinguishing input:** `synth.check` with valid top-level fields and `"magnitude": {"kind": 123}` returns `malformed` under Reading A and Reading C, and `unsupported` under Reading B; with `"magnitude": {"kind": "log_normal"}` it returns `unsupported` under Reading A and Reading B, and `malformed` under Reading C (if restricted to `id.arch` or `id.name`, neither of which allows `_`).
- **Choice:** Reading A. Dismissed Reading B because `"kind"` is a string field whose non-string values break type validity (`rule:json.hashed-object` wrong form -> `malformed`), and dismissed Reading C because Appendix B defines no lexical rule for `kind` (unlike `arch` in `dict.check-encoder`, which explicitly cites `rule:id.arch`).

### Point 5: Unknown keys inside `magnitude` when `kind` is `"uniform"` or `"exponential"`
- **Quote:** "`generator.json`, a hashed object (§B.3, rule `json.hashed-object`) with exactly these keys ... and `magnitude`, the distribution of active values, an object that is either `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`." and "otherwise `{"outcome": "reject", "reason": "unsupported"}` when it holds a key or a `kind` this appendix doesn't define (rule `json.hashed-object`)"
- **Readings:**
  - **Reading A:** When `kind` is `"uniform"` (with valid `"low"` and `"high"`, `low <= high`) or `"exponential"` (with valid `"mean"`, `mean > 0`), any extra key inside `magnitude` (such as `"max": 5` or `"low"` on `"exponential"`) is a key not defined for that `magnitude` variant, returning `unsupported` (provided no `malformed` error exists elsewhere in `generator.json`).
  - **Reading B:** Only unknown top-level keys of `generator.json` return `unsupported`; an extra key inside `magnitude` when `kind` is `"uniform"` or `"exponential"` makes `magnitude` fail its object schema and returns `malformed`.
- **Distinguishing input:** `synth.check` with valid top-level fields, valid `tensors`, and `"magnitude": {"kind": "exponential", "mean": 1.0, "extra": 2}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B for the reasons given under `rule:json.hashed-object` Point 2 in `readings/B.3.md` (consistency with `dict.check-encoder` treating undefined keys for a known `arch` as `unsupported`, and `synth.check`'s phrasing "holds a key or a `kind` this appendix doesn't define").

## `rule:synth.tensors`

### Point 1: Tensor dtype `BF16` or lowercase `"f32"`
- **Quote:** "`embedding.safetensors`: exactly two tensors, both `F32`: `E` `[n_features, d]`, the ground-truth feature directions (also written to `truth/features.parquet`); and `sparsity` `[n_features]`, each feature's probability of being active in a sample."
- **Readings:**
  - **Reading A:** Both `"E"` and `"sparsity"` must have exact `dtype` `"F32"`, `E` shape `[n_features, d]`, `sparsity` shape `[n_features]`, and no other tensors may be present; `"BF16"` or `"f32"` is rejected as `malformed`.
  - **Reading B:** `"BF16"` is accepted by analogy with `rule:dict.tensors`, or `"BF16"` returns `unsupported`.
- **Distinguishing input:** `synth.check` with valid `generator.json` (`n_features: 4, d: 2`) and `E`/`sparsity` having `dtype: "BF16"` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `accept` or `unsupported` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:synth.tensors` explicitly requires "both `F32`" and `synth.check` explicitly maps any violation of `rule:synth.tensors` to `"reason": "malformed"`.

## Operation `synth.check`

### Point 1: Precedence when `generator.json` is `unsupported` and `tensors` is `malformed`
- **Quote:** "The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON, breaks rule `json.canonical`, or breaks rule `synth.config` other than by an unsupported key or `kind`; otherwise `{"outcome": "reject", "reason": "unsupported"}` when it holds a key or a `kind` this appendix doesn't define (rule `json.hashed-object`); otherwise `{"outcome": "reject", "reason": "malformed"}` when the tensors break rule `synth.tensors`; otherwise `{"outcome": "accept"}`."
- **Readings:**
  - **Reading A:** Following the literal four-branch `otherwise` sequence, an `unsupported` key or `kind` in `generator.json` (when `generator.json` has no `malformed` defects) returns `{"outcome": "reject", "reason": "unsupported"}` *before* checking `tensors`, even if `tensors` does not match `rule:synth.tensors`.
  - **Reading B:** All `malformed` checks (including `rule:synth.tensors` on `tensors`) run before returning `unsupported`, so bad `tensors` plus an unknown key in `generator.json` returns `malformed`.
- **Distinguishing input:** `synth.check` where `text` is a valid `generator.json` with an extra key `"future_key": 1` and `tensors` is `{}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the specification deliberately splits `malformed` into two separate clauses on either side of `unsupported` ("malformed when the text ... otherwise unsupported when it holds a key or a kind ... otherwise malformed when the tensors break rule synth.tensors"), which reflects that a future unsupported generator configuration could also alter tensor expectations.
