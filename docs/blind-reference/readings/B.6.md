# Readings for §B.6 Output formats (§B.6.3 Dictionary)

Note: `rule:store.token-pos` (§B.6.2), `rule:dict.metadata-ignored`, `rule:dict.no-input-normalization`, and `rule:dict.subtract-b-dec-dims` (§B.6.3) are file/manifest-level rules not exercised by the inputs of `dict.check-tensors`, `dict.check-encoder`, or `dict.encode` (0 points each).

## `rule:dict.tensors` and Operation `dict.check-tensors`

### Point 1: Whether `d_in` must equal `d_out` for `reconstruct`, `diff`, or `crosscode`
- **Quote:** "For `objective` `reconstruct`, `diff` or `transcode`: `W_enc` `[d_in, width]`, `b_enc` `[width]`, `W_dec` `[width, d_out]`, and `b_dec` `[d_out]`. For `crosscode`, which reads the concatenation `[h_A; h_B]`: `W_enc` `[2·d_in, width]` and `b_enc` `[width]`, and a decoder for each model, `W_dec.A` and `W_dec.B` `[width, d_out]` and `b_dec.A` and `b_dec.B` `[d_out]`." and "The result is `{"outcome": "accept"}` when the tensors are as rule `dict.tensors` requires, and `{"outcome": "reject"}` otherwise."
- **Readings:**
  - **Reading A:** `rule:dict.tensors` checks only tensor names, uniform dtype in `{"F32", "BF16"}`, and shapes parameterized by the given `width`, `d_in`, and `d_out`; it imposes no requirement that `d_in == d_out` for `reconstruct`, `diff`, or `crosscode`.
  - **Reading B:** `reconstruct`, `diff`, and `crosscode` implicitly require `d_in == d_out` (leaving `d_in != d_out` only for `transcode`), so `dict.check-tensors` rejects `d_in != d_out` on those three objectives.
- **Distinguishing input:** `dict.check-tensors` with `arch: "relu"`, `objective: "reconstruct"`, `width: 8`, `d_in: 4`, `d_out: 6`, and matching `F32` tensor shapes `W_enc: [4, 8]`, `b_enc: [8]`, `W_dec: [8, 6]`, `b_dec: [6]` returns `{"outcome": "accept"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:dict.tensors` explicitly parameterizes decoder shapes with `d_out` for all four objectives (including `crosscode`) without stating `d_in == d_out`, and `rule:dict.subtract-b-dec-dims` ("`subtract_b_dec` is true only when `d_out` equals `d_in`") would be redundant on `reconstruct`/`diff`/`crosscode` if `d_out` always had to equal `d_in` except in `transcode`.

### Point 2: `crosscode` when `2 * d_in` exceeds `2^53 - 1`
- **Quote:** "`width`, `d_in` and `d_out`, integers from 1 to 2^53 − 1; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1. The result is `{"outcome": "accept"}` when the tensors are as rule `dict.tensors` requires, and `{"outcome": "reject"}` otherwise."
- **Readings:**
  - **Reading A:** An input with `objective: "crosscode"` and `d_in = 5000000000000000` (which is in `1 .. 2^53 - 1`, while `2 * d_in > 2^53 - 1`) is valid input, and returns `{"outcome": "reject"}` because no valid tensor `shape` element (`0 .. 2^53 - 1`) equals `2 * d_in`.
  - **Reading B:** `d_in > (2^53 - 1) // 2` with `objective: "crosscode"` is invalid input (`{"invalid_input": true}`).
- **Distinguishing input:** `--compute` on `dict.check-tensors` with `arch: "relu"`, `objective: "crosscode"`, `width: 1`, `d_in: 5000000000000000`, `d_out: 1`, and `tensors: {}` returns `{"outcome": "reject"}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the input specification unconditionally allows `d_in` from `1` to `2^53 - 1`.

### Point 3: Unknown `arch` or `objective` vs unknown `dtype` in `dict.check-tensors`
- **Quote:** "the input is an object with exactly six keys: `arch`, one of the four `arch` values (§B.4.2); `objective`, one of the four `objective` values below; `width`, `d_in` and `d_out`, integers from 1 to 2^53 − 1; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1."
- **Readings:**
  - **Reading A:** Unknown `arch` (such as `"futurearch"`) or unknown `objective` violates the input definition and is invalid input (`invalid_input`), whereas unknown `dtype` (such as `"F16"`) satisfies "`dtype`, a string" in the input definition and returns `{"outcome": "reject"}` because it violates `rule:dict.tensors`.
  - **Reading B:** Unknown `arch` or `objective` strings return `{"outcome": "reject"}`, or `"dtype": "F16"` returns `invalid_input`.
- **Distinguishing input:** `--compute` on `dict.check-tensors` with `arch: "futurearch"` (and otherwise valid fields) returns `{"invalid_input": true}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the input specification explicitly restricts `arch` and `objective` to the four defined values each while typing `dtype` broadly as "a string" so `dict.check-tensors` can test `rule:dict.tensors`'s dtype check.

## `rule:dict.encoder` and Operation `dict.check-encoder`

### Point 1: Fractional or exponential JSON numbers for `k` inside `text` (such as `4.0` or `4e0`)
- **Quote:** "or when `arch` isn't a string of lowercase ASCII letters and digits starting with a letter (rule `id.arch`), `subtract_b_dec` isn't a boolean, or `k`, where present, isn't an integer (rule `json.integer`) from 1 to `width`."
- **Readings:**
  - **Reading A:** `k` in `text` must satisfy `rule:json.integer` on its raw JSON number token (no fraction, no exponent, no `-0`), so `"k": 4.0` and `"k": 4e0` are rejected as `malformed` even though RFC 8785 canonicalizes `4.0` to `4`.
  - **Reading B:** `text` is first parsed into `f64` values (or canonicalized via `json.canonicalize`), after which `4.0` becomes `4` and is accepted.
- **Distinguishing input:** `dict.check-encoder` with `width: 8` and `text` equal to `{"arch": "topk", "subtract_b_dec": false, "k": 4.0}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept", "canonical": ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the operation explicitly cites `(rule json.integer)`, which forbids fractions and exponents in JSON text (as §B.13 notes: `1.0` is rejected by `rule:json.integer`).

### Point 2: Malformed `k` present when `arch` is not `"topk"`
- **Quote:** "The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON or breaks rule `json.canonical`; when the value isn't an object; when it lacks `arch` or `subtract_b_dec`, or lacks `k` while `arch` is `topk`; or when `arch` isn't a string of lowercase ASCII letters and digits starting with a letter (rule `id.arch`), `subtract_b_dec` isn't a boolean, or `k`, where present, isn't an integer (rule `json.integer`) from 1 to `width`. Otherwise it is `{"outcome": "reject", "reason": "unsupported"}` when `arch` isn't one of the four `arch` values, or the object holds a key that rule `dict.encoder` doesn't define for its `arch`"
- **Readings:**
  - **Reading A:** Whenever the key `"k"` is present in the object — even when `arch` is `"relu"`, `"jumprelu"`, `"batchtopk"`, or an unsupported `arch` such as `"futuretopk"` — `"k"` is checked for being a `rule:json.integer` from `1` to `width` during the `malformed` check before the `Otherwise ... unsupported` check. Thus `"arch": "relu"` with `"k": 0` (or `"k": "bad"`) returns `malformed`, whereas `"arch": "relu"` with `"k": 4` (for `width: 8`) passes the `malformed` check and returns `unsupported`.
  - **Reading B:** `"k"` is only validated when `arch` is `"topk"`; when `arch` is `"relu"` or `"futuretopk"`, `"k"` is treated as an undefined key without validating its value, returning `unsupported` even for `"k": 0` or `"k": "bad"`.
- **Distinguishing input:** `dict.check-encoder` with `width: 8` and `text` equal to `{"arch": "relu", "subtract_b_dec": false, "k": 0}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the sentence contrasts "or lacks `k` **while `arch` is `topk`**" with "or `k`, **where present**, isn't an integer (rule `json.integer`) from 1 to `width`" right before "Otherwise it is `{"outcome": "reject", "reason": "unsupported"}`"; if `k` were only checked when `arch` is `topk`, "where present" would have been redundant because `lacks k while arch is topk` already guaranteed `k`'s presence for `topk`.

## `rule:dict.pre-activation` and `rule:dict.encode-relu`

No alternative readings identified: `x` has `d_in` elements, `W_enc` has `d_in` rows of `width` elements, `z_j = sum_i (x'_i * W_enc[i][j]) + b_enc[j]`, and `relu` computes `a_j = max(z_j, 0)` (0 points each).

## `rule:dict.encode-topk`

### Point 1: Kept features with negative pre-activation `z_j < 0`
- **Quote:** "`topk`: the `k` features with the largest `z_j` are kept, and of two features with equal `z_j` the one with the lower index ranks higher. A kept feature has `a_j = max(z_j, 0)`, and every other feature has `a_j = 0`."
- **Readings:**
  - **Reading A:** If one of the top `k` features has `z_j < 0`, its output activation is `max(z_j, 0) = 0`.
  - **Reading B:** Top-`k` keeps the raw pre-activation `a_j = z_j` (possibly negative) for the `k` largest entries.
- **Distinguishing input:** `dict.encode` with `d_in: 1, width: 2`, `encoder: {"arch": "topk", "subtract_b_dec": false, "k": 2}`, `W_enc: [[1, 1]]`, `b_enc: [5, -3]`, `b_dec: [0]`, `x: [0]` returns `{"outcome": "accept", "activations": [5, 0]}` under Reading A, and `{"outcome": "accept", "activations": [5, -3]}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the text explicitly specifies `a_j = max(z_j, 0)` for a kept feature.

## `rule:dict.encode-jumprelu` and `rule:dict.encode-batchtopk`

### Point 1: Negative pre-activation exceeding a negative threshold (`threshold < z_j < 0`)
- **Quote:** "`jumprelu`: `a_j = z_j` when `z_j > threshold[j]`, and `a_j = 0` otherwise. `rule:dict.encode-jumprelu`" and "`batchtopk`: `a_j = z_j` when `z_j > threshold[0]`, and `a_j = 0` otherwise. ... `rule:dict.encode-batchtopk`"
- **Readings:**
  - **Reading A:** There is no `max(z_j, 0)` clamp in `jumprelu` or `batchtopk`: whenever `z_j > threshold[j]` (or `z_j > threshold[0]`), `a_j = z_j` even if both `threshold` and `z_j` are negative (which `dict.encode` permits since every integer is from `-64` to `64`).
  - **Reading B:** `jumprelu` and `batchtopk` implicitly also require `z_j > 0` (`a_j = max(z_j, 0)` when `z_j > threshold`), returning `0` when `threshold < z_j < 0`.
- **Distinguishing input:** `dict.encode` with `d_in: 1, width: 1`, `encoder: {"arch": "jumprelu", "subtract_b_dec": false}`, `W_enc: [[1]]`, `b_enc: [0]`, `b_dec: [0]`, `threshold: [-5]`, `x: [-3]` (and similarly for `batchtopk`) returns `{"outcome": "accept", "activations": [-3]}` under Reading A, and `{"outcome": "accept", "activations": [0]}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `encode-relu` and `encode-topk` two lines above both explicitly write `max(z_j, 0)`, whereas `encode-jumprelu` and `encode-batchtopk` write `a_j = z_j when z_j > threshold[...]`, and `dict.encode` explicitly allows `threshold` values in `-64 .. 64`.

### Point 2: Pre-activation equal to threshold (`z_j == threshold`)
- **Quote:** "`a_j = z_j` when `z_j > threshold[j]`, and `a_j = 0` otherwise." (and `threshold[0]` for `batchtopk`)
- **Readings:**
  - **Reading A:** Comparison is strict `>`, so `z_j == threshold` gives `a_j = 0`.
  - **Reading B:** Boundary equality `z_j >= threshold` keeps `z_j`.
- **Distinguishing input:** `dict.encode` with `arch: "batchtopk"`, `subtract_b_dec: false`, `W_enc: [[1]]`, `b_enc: [0]`, `b_dec: [0]`, `threshold: [3]`, `x: [3]` returns `{"outcome": "accept", "activations": [0]}` under Reading A, and `[3]` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because both rules explicitly use strict `>`.

## Operation `dict.encode`

### Point 1: Whether `b_dec` is required when `subtract_b_dec` is `false`
- **Quote:** "the input is an object with `encoder`, an object that `dict.check-encoder` accepts for the width below; `W_enc`, an array of `d_in` arrays of `width` integers each; `b_enc`, an array of `width` integers; `b_dec`, an array of `d_in` integers; `threshold`, an array of `width` integers for `jumprelu` or of one integer for `batchtopk`, and absent otherwise; `x`, an array of `d_in` integers; and no other key."
- **Readings:**
  - **Reading A:** `b_dec` must always be present (and be an array of `d_in` integers from `-64` to `64`), even when `encoder.subtract_b_dec` is `false`.
  - **Reading B:** `b_dec` may be omitted (or ignored without range-checking) when `encoder.subtract_b_dec` is `false`.
- **Distinguishing input:** `--compute` on `dict.encode` with `encoder: {"arch": "relu", "subtract_b_dec": false}`, `W_enc: [[1]]`, `b_enc: [0]`, `x: [1]`, and `b_dec` omitted returns `{"invalid_input": true}` under Reading A, and `{"outcome": "accept", "activations": [1]}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `threshold` explicitly specifies "and absent otherwise" when conditional, whereas `b_dec` is listed unconditionally, and "every integer is from −64 to 64" applies to every integer array in the input.

### Point 2: `encoder` that `dict.check-encoder` rejects (invalid input vs `reject` result)
- **Quote:** "the input is an object with `encoder`, an object that `dict.check-encoder` accepts for the width below ... The result is `{"outcome": "accept", "activations": …}`, an array of the `width` values `a_j`, as integers."
- **Readings:**
  - **Reading A:** If `encoder` is not an object accepted by `dict.check-encoder` for `width` (for example `arch: "futurearch"` or `k > width`), the input to `dict.encode` is invalid (`{"invalid_input": true}` in `--compute`, `input` defect in `--invalid`).
  - **Reading B:** `dict.encode` forwards `dict.check-encoder`'s `{"outcome": "reject", ...}` result.
- **Distinguishing input:** `--compute` on `dict.encode` with `encoder: {"arch": "futurearch", "subtract_b_dec": false}`, `W_enc: [[1]]`, `b_enc: [0]`, `b_dec: [0]`, `x: [1]` returns `{"invalid_input": true}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `dict.encode` places `dict.check-encoder` acceptance inside "the input is ..." and defines only an `"accept"` result.
