# Readings Noticed After Starting Code (`later.md`)

These points were noticed while implementing and testing `l4.py` and are recorded here so the initial `readings/B.*.md` files remain unmodified.

---

## `rule:json.canonical` (Section B.3)

### Point 1: Zero significand with a large positive exponent (such as `0e500`)
- **Quote:** "no number that rounds to an infinite f64... `rule:json.canonical`" and (in `json.canonicalize`) "Each number in it is rounded to the nearest f64, ties to even".
- **Readings:**
  - **Reading A:** Because `0 * 10^500` has exact mathematical value `0`, rounding to the nearest `f64` produces finite `0.0` (canonicalized to `"0"`), so `"0e500"` and `"-0.0e9999"` are accepted.
  - **Reading B:** Rejecting any JSON number token whose decimal exponent exceeds `308` without first checking whether the significand is zero.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{"z": 0e500}'`. Reading A returns `{"outcome": "accept", ...}` (hashing `{"z":0}`); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). A number's rounded `f64` depends on its mathematical value (`0`), not its raw exponent token, matching IEEE 754 decimal-to-binary conversion in standard parsers.

### Point 2: Unescaped DEL (code point U+007F) and C1 control characters (U+0080 through U+009F) in JSON strings
- **Quote:** "`text`, a string holding JSON text (RFC 8259)." and "as RFC 8785 (the JSON Canonicalization Scheme) defines it... strings and numbers written as ECMAScript writes them".
- **Readings:**
  - **Reading A:** Under RFC 8259 Section 7 (`unescaped = %x20-21 / %x23-5B / %x5D-10FFFF`), only `U+0000..U+001F` are forbidden unescaped in JSON input strings; `U+007F` and `U+0080..U+009F` are permitted unescaped on input and, under RFC 8785 Section 3.2.2.2 and ECMAScript `JSON.stringify`, are written directly as raw UTF-8 bytes (unescaped) in canonical output.
  - **Reading B:** Treating `U+007F` or `U+0080..U+009F` as control characters that must be rejected when unescaped or serialized with six-character Unicode escapes (backslash, u, followed by four hex digits).
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` holds an object mapping `"d"` to a string containing escaped `(backslash, u, 007f)` (or raw code point U+007F). Reading A accepts both and hashes raw byte `0x7F` inside `"..."`; Reading B rejects raw U+007F or hashes the six-character escape sequence.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Both RFC 8259 Section 7 and RFC 8785 Section 3.2.2.2 define the escaped ASCII control range strictly as `0x00` through `0x1F`.
