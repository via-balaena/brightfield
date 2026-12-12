# Readings for §B.3 Common conventions

## `rule:json.integer`

### Point 1: Leading zeros and explicit plus signs
- **Quote:** "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1), so that every implementation reads it exactly."
- **Readings:**
  - **Reading A:** Leading zeros (as in `"01"` or `"-01"`) and leading plus signs (as in `"+1"`) are forbidden because "a number" under "Integers in JSON" means an RFC 8259 JSON number, whose grammar forbids leading zeros and `+` signs.
  - **Reading B:** Leading zeros or a `+` sign are allowed because `rule:json.integer` does not repeat the words "no sign, no leading zero" used in `rule:version.syntax` and `rule:id.number`.
- **Distinguishing input:** `json.read-integer` with `{"text": "01"}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "value": 1}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `"01"` and `"+1"` are not valid JSON numbers in RFC 8259.

### Point 2: Numerically integral values written with fraction or exponent
- **Quote:** "a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1)"
- **Readings:**
  - **Reading A:** `rule:json.integer` is a lexical and range constraint on the JSON number token itself, so `"1.0"` and `"1e0"` are rejected everywhere `rule:json.integer` applies (including `json.read-integer`, `dict.check-encoder`, `synth.check`, and vector files).
  - **Reading B:** Any JSON number whose mathematical or `f64` value is an integer in range (such as `1.0` or `1e2`) satisfies `rule:json.integer` after JSON parsing.
- **Distinguishing input:** `json.read-integer` with `{"text": "1.0"}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "value": 1}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "no fraction, no exponent and no minus sign on zero" explicitly constrains how the number is written, and §B.13 confirms: "JSON Schema's `integer` accepts `1.0`, which rule `json.integer` rejects."

## `rule:json.canonical`

### Point 1: How nesting depth is counted
- **Quote:** "and no value nested more than 32 deep, counting the top-level value as depth 1."
- **Readings:**
  - **Reading A:** Every JSON value (containers and scalar primitives alike) has a depth: the top-level value is at depth 1, and each element of a depth-`d` array or member value of a depth-`d` object is at depth `d + 1`. Thus 32 nested empty arrays (`[` repeated 32 times followed by `]` repeated 32 times) has maximum depth 32 (the innermost empty array) and is accepted, whereas 32 nested arrays containing `1` (`[` repeated 32 times, `1`, `]` repeated 32 times) puts the value `1` at depth 33 and is rejected.
  - **Reading B:** Only container nesting levels (`[` and `{`) count toward depth, so 32 nested arrays containing `1` has container depth 32 and is accepted.
- **Distinguishing input:** `json.canonicalize` where `text` is 32 opening square brackets, the digit `1`, and 32 closing square brackets returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "canonical": ...}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the specification says "no value nested more than 32 deep, counting the top-level value as depth 1"; in RFC 8259 `1` is a JSON value, and counting a top-level scalar value as depth 1 implies scalars have depth `parent_depth + 1`.

### Point 2: Duplicate member names via character escapes vs Unicode normalization
- **Quote:** "Hashed JSON has no duplicate member names, no unpaired surrogates, no number that rounds to an infinite f64, and no value nested more than 32 deep, counting the top-level value as depth 1."
- **Readings:**
  - **Reading A:** Object member names are compared as sequences of Unicode scalar values after unescaping JSON string escapes, with no Unicode normalization (so `"a"` and the 6-character escape sequence backslash, u, `0061` are duplicate names and rejected, whereas precomposed U+00E9 and `"e"` followed by combining acute accent U+0301 are distinct names and accepted).
  - **Reading B:** Member names are compared by their raw JSON source text before unescaping (accepting `"a"` alongside backslash, u, `0061`).
  - **Reading C:** Member names are Unicode-normalized (NFC) before duplicate checking (rejecting U+00E9 alongside `"e"` plus U+0301).
- **Distinguishing input:** `json.canonicalize` where `text` is a JSON object with two keys, literal `"a"` and escaped `"a"` (backslash, u, `0061`), returns `{"outcome": "reject"}` under Reading A and Reading C, and `{"outcome": "accept", ...}` under Reading B; an object with keys U+00E9 and `"e"` plus U+0301 is accepted under Reading A and rejected under Reading C.
- **Choice:** Reading A. Dismissed Reading B and Reading C because RFC 8259 §8.3 and RFC 8785 §3.2.3 define member name comparison on unescaped code units with no Unicode normalization.

### Point 3: UTF-16 code unit sorting vs Unicode code point sorting of object keys
- **Quote:** "object members sorted by the UTF-16 code units of their names"
- **Readings:**
  - **Reading A:** Object keys are sorted lexicographically by their 16-bit UTF-16 code units, so a supplementary character such as U+10000 (encoded in UTF-16 as `0xD800`, `0xDC00`) sorts *before* a BMP character above the surrogate range such as U+E000 (encoded in UTF-16 as `0xE000`).
  - **Reading B:** Object keys are sorted by Unicode scalar values (code points / UTF-8 bytes), which sorts U+E000 (`0xE000` = 57344) before U+10000 (`0x10000` = 65536).
- **Distinguishing input:** `json.canonicalize` on a two-key object whose keys are the 1-character string containing U+E000 and the 1-character string containing U+10000 places the U+10000 member first under Reading A, and the U+E000 member first under Reading B.
- **Choice:** Reading A. Dismissed Reading B because both the text ("by the UTF-16 code units of their names") and RFC 8785 §3.2.3 explicitly require UTF-16 code unit ordering.

### Point 4: Numbers that underflow to zero in `f64`
- **Quote:** "strings and numbers written as ECMAScript writes them, so `-0` is written `0` ... no number that rounds to an infinite f64"
- **Readings:**
  - **Reading A:** Numbers of tiny nonzero magnitude that round to `+0.0` or `-0.0` in IEEE 754 `f64` (such as `1e-400` or `-1e-400`) are finite, accepted, and canonicalized as `"0"`.
  - **Reading B:** Nonzero decimal literals that underflow to zero in `f64` are rejected alongside numbers that overflow to infinity.
- **Distinguishing input:** `json.canonicalize` with `{"text": "-1e-400"}` returns `{"outcome": "accept", "canonical": "0"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:json.canonical` only forbids a "number that rounds to an infinite f64", and `json.canonicalize` states "Each number in it is rounded to the nearest f64, ties to even" and `-0` is written `0`.

### Point 5: Hex digit case for control-character escapes and escaping of `/`
- **Quote:** "as RFC 8785 (the JSON Canonicalization Scheme) defines it: no whitespace; object members sorted by the UTF-16 code units of their names; strings and numbers written as ECMAScript writes them"
- **Readings:**
  - **Reading A:** Following RFC 8785 §3.2.2.2 and ECMAScript `JSON.stringify`, `U+0008`, `U+0009`, `U+000A`, `U+000C`, and `U+000D` use two-character escapes (backslash followed by `b`, `t`, `n`, `f`, `r`); the remaining control characters in `U+0000`..`U+001F` use backslash, `u`, and four **lowercase** hex digits (for example `001f` for U+001F); `"` and backslash use two-character escapes; and every other scalar value (including `/` U+002F and U+007F) is written literally as UTF-8.
  - **Reading B:** Four-digit control escapes use uppercase hex digits (such as `001F`), or `/` is escaped as backslash followed by `/`.
- **Distinguishing input:** `json.canonicalize` where `text` is a JSON string containing U+001F (escaped in `text` as backslash, u, `001F`) outputs lowercase `001f` inside `canonical` under Reading A, and uppercase `001F` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because RFC 8785 §3.2.2.2 explicitly mandates lowercase hexadecimal digits in six-character control escapes and forbids escaping `/`.

## `rule:json.f32-exact`

### Point 1: Promoting `f32` to exact `f64` before formatting vs shortest `f32` round-trip
- **Quote:** "a value stored as an f32 is written as the exact f64 value of that f32, so 0.1 stored as an f32 is written `0.10000000149011612`."
- **Readings:**
  - **Reading A:** Widen the IEEE 754 binary32 value to its exact mathematical equivalent in IEEE 754 binary64, then serialize that binary64 number using RFC 8785 / ECMAScript `Number::toString`.
  - **Reading B:** Format the binary32 value using the shortest decimal representation that rounds back to the same binary32 value (`"0.1"` for `0x3dcccccd`).
- **Distinguishing input:** `json.format-number` with `{"bits": "3dcccccd"}` returns `{"outcome": "accept", "canonical": "0.10000000149011612"}` under Reading A, and `{"outcome": "accept", "canonical": "0.1"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:json.f32-exact` explicitly requires the exact `f64` value and gives `0.10000000149011612` as the normative example.

## `rule:json.hashed-object`

### Point 1: Precedence when an object both lacks/malforms a defined key and has an unknown key
- **Quote:** "A reader rejects one that lacks a key, or in which a key's value has the wrong form, as malformed. Otherwise it rejects one that holds a key this appendix doesn't define for it as unsupported, where §B.1 has readers ignore unknown fields elsewhere."
- **Readings:**
  - **Reading A:** `malformed` takes priority over `unsupported`: missing required keys and malformed values on defined keys are checked first, and only if none is broken does an unknown key yield `unsupported`.
  - **Reading B:** Unknown keys are checked first, returning `unsupported` even when a required key is missing or malformed.
- **Distinguishing input:** `dict.check-encoder` with `width` = 8 and `text` equal to `{"arch": "relu", "extra": 1}` (missing `subtract_b_dec` and holding unknown key `extra`) returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the word "Otherwise" explicitly orders `malformed` ahead of `unsupported`.

### Point 2: Unknown keys inside a nested object of a hashed object
- **Quote:** "each holds every key this appendix defines for it, and no other. A reader rejects one that lacks a key, or in which a key's value has the wrong form, as malformed. Otherwise it rejects one that holds a key this appendix doesn't define for it as unsupported"
- **Readings:**
  - **Reading A:** For a structured sub-object defined inside a hashed object (specifically `magnitude` in `generator.json`, §B.12.4), if all required keys for that sub-object are present and valid, an additional undefined key inside the sub-object is rejected as `unsupported`.
  - **Reading B:** Only top-level keys of the hashed object can trigger unknown-key `unsupported`; an extra key inside `magnitude` when `kind` is `"uniform"` or `"exponential"` gives the `magnitude` value the wrong form and is rejected as `malformed`.
- **Distinguishing input:** `synth.check` with valid `tensors` and valid `generator.json` except `magnitude` is `{"kind": "exponential", "mean": 1.0, "extra": 2}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `magnitude` is a tagged sub-object of the hashed configuration (analogous to `encoder` discriminated by `arch`, where extra keys for a known `arch` are `unsupported`), and `synth.check` (§B.12.4) says "when it holds a key or a `kind` this appendix doesn't define (rule `json.hashed-object`)", grouping undefined keys with undefined nested `kind`.

## Operation `json.canonicalize`

### Point 1: Leading U+FEFF character in `text`
- **Quote:** "`json.canonicalize`: the input is an object with exactly one key, `text`, a string holding JSON text (RFC 8259). ... The text is rejected when it isn't JSON or breaks rule `json.canonical`; otherwise the result's `canonical` is its canonical form, as a string."
- **Readings:**
  - **Reading A:** If `text` begins with the code point U+FEFF, it is rejected (`{"outcome": "reject"}`), because the RFC 8259 §2 `JSON-text` grammar permits only space (`0x20`), horizontal tab (`0x09`), line feed (`0x0A`), and carriage return (`0x0D`) as insignificant whitespace.
  - **Reading B:** A leading U+FEFF in `text` is ignored and stripped under RFC 8259 §8.1's permissive "MAY ignore the presence of a byte order mark" note.
- **Distinguishing input:** `json.canonicalize` where `text` is the 3-character string consisting of U+FEFF followed by `{}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "canonical": "{}"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because RFC 8259's ABNF grammar excludes U+FEFF, standard parsers (`JSON.parse`, `serde_json`, `json.loads`) reject it, and §B.13 likewise forbids BOMs.

## Operation `json.format-number`

### Point 1: Malformed `bits` string (invalid input vs `reject`)
- **Quote:** "`json.format-number`: the input is an object with exactly one key, `bits`: 8 lowercase hex digits, the bits of an f32 with the most significant first, or 16 for an f64. NaN and the infinities are rejected; otherwise the result's `canonical` is the number as canonical JSON writes it."
- **Readings:**
  - **Reading A:** A `bits` value that is not a string of 8 or 16 lowercase ASCII hex digits (`[0-9a-f]`) violates the operation's input specification, so it is invalid input (`{"invalid_input": true}` in `--compute`, `input` error in `--invalid`). Only 8- or 16-lowercase-hex-digit strings encoding IEEE 754 NaN or `+/-Infinity` produce `{"outcome": "reject"}`.
  - **Reading B:** Any string value for `bits` is valid input, and strings of wrong length or containing uppercase or non-hex characters produce `{"outcome": "reject"}`.
- **Distinguishing input:** `--compute` on `json.format-number` with `{"bits": "3DCCCCCD"}` (uppercase hex) or `{"bits": "1234"}` returns `{"invalid_input": true}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "8 lowercase hex digits ... or 16 for an f64" is part of the "the input is ..." clause (matching all other operations in Appendix B), and the result specification explicitly limits rejection to "NaN and the infinities are rejected; otherwise...".

### Point 2: Negative zero bit patterns
- **Quote:** "8 lowercase hex digits, the bits of an f32 with the most significant first, or 16 for an f64. NaN and the infinities are rejected; otherwise the result's `canonical` is the number as canonical JSON writes it."
- **Readings:**
  - **Reading A:** `"80000000"` (`-0.0` in `f32`) and `"8000000000000000"` (`-0.0` in `f64`) are finite zeros and return `{"outcome": "accept", "canonical": "0"}`.
  - **Reading B:** Negative zero is rejected because `rule:json.integer` forbids `-0`.
- **Distinguishing input:** `json.format-number` with `{"bits": "80000000"}` returns `{"outcome": "accept", "canonical": "0"}` under Reading A, and `{"outcome": "reject"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `rule:json.canonical` explicitly states "`-0` is written `0`", and only NaN and the infinities are rejected.

## Operation `json.read-integer`

### Point 1: Leading or trailing whitespace in `text`
- **Quote:** "`json.read-integer`: the input is an object with exactly one key, `text`, a string. It is accepted when the string is exactly an integer as rule `json.integer` defines one, and the result's `value` is that integer."
- **Readings:**
  - **Reading A:** Leading or trailing whitespace (such as `" 42" or `"42 "`) is rejected because `text` must be "exactly an integer" token, not arbitrary JSON text containing an integer.
  - **Reading B:** Surrounding JSON whitespace (`0x20`, `0x09`, `0x0A`, `0x0D`) is accepted as in `json.canonicalize`.
- **Distinguishing input:** `json.read-integer` with `{"text": " 42"}` returns `{"outcome": "reject"}` under Reading A, and `{"outcome": "accept", "value": 42}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `json.read-integer` specifically says "when the string is **exactly** an integer as rule `json.integer` defines one", contrasting with `json.canonicalize`'s "a string holding JSON text (RFC 8259)".
