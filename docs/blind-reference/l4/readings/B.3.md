# Readings for Section B.3 (Common conventions)

This file covers the rules and shared operation conventions in Section B.3 that the five implemented operations (`id.local-weights-hash`, `id.generator-hash`, `output.content-hash`, `provenance.config-hash`, and `comparability.tokenizer-hash`) use: `rule:json.integer`, `rule:json.canonical`, `rule:hash.file-set`, and the shared directory input representation ("Directories in operations"). Note: `rule:json.f32-exact` governs how writers serialize stored f32 values to JSON and is not exercised by any of the five operations; `rule:json.hashed-object` is addressed under `id.generator-hash` in `readings/B.4.md` and `provenance.config-hash` in `readings/B.7.md`.

---

## `rule:json.integer`

### Point 1: Leading zeros and leading plus signs
- **Quote:** "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1), so that every implementation reads it exactly. `rule:json.integer`"
- **Readings:**
  - **Reading A:** "a number" refers to a JSON number under RFC 8259 Section 6, which already forbids a leading plus sign and leading zeros (except `0` itself). Therefore `rule:json.integer` only needed to exclude the three remaining forms RFC 8259 allows on integer-valued numbers (fractions, exponents, and `-0`), and forms like `01` or `+1` are rejected.
  - **Reading B:** Because `rule:json.integer` does not repeat the phrase "with no sign, no leading zero (except in 0 itself)" used in `rule:version.syntax` and `rule:id.number`, strings or tokens with leading zeros or a leading plus sign would satisfy `rule:json.integer` where tested as text.
- **Distinguishing input:** In a JSON input file for `id.generator-hash`, a tensor `shape` written `[01]` or `[+1]` is syntactically invalid JSON under Reading A (and rejected if tested as an integer token), whereas a loose non-RFC-8259 integer reader under Reading B would accept it as `[1]`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The heading is "Integers in JSON: a number...", placing the rule inside RFC 8259's `number` grammar, where `+1` and `01` are already illegal.

### Point 2: Integral floats, exponential numbers, negative zero, and booleans in integer-typed operation input fields
- **Quote:** "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1), so that every implementation reads it exactly. `rule:json.integer`" (used by `shape` in `id.generator-hash` via `dict.weights-hash`: "`shape`, an array of integers from 0 to 2^53 − 1").
- **Readings:**
  - **Reading A:** Integer-typed fields in operation inputs require an integer conforming to `rule:json.integer` (not `1.0`, `1e0`, `-0`, or JSON booleans `true` and `false`). Any of those in `shape` makes the input invalid (`{"invalid_input": true}`).
  - **Reading B:** Any JSON value whose mathematical value in JavaScript or Python is an integer in `0..=9007199254740991` (such as `1.0`, `1e0`, `-0`, or in Python `true` because `bool` subclasses `int`) is accepted in `shape`.
- **Distinguishing input:** Operation `id.generator-hash` given an object with `text` set to `'{}'` and `tensors` holding one F32 tensor whose `shape` is `[true]` (or `[1.0]` if present in the input file) and `data` is `"00000000"`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "accept", ...}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Section B.13 explicitly notes that "JSON Schema's `integer` accepts `1.0`, which rule `json.integer` rejects", and JSON booleans are not numbers.

### Point 3: Whether `rule:json.integer` restricts numbers inside hashed JSON documents
- **Quote:** Section B.2: "§B.3's rules for the JSON they hash (`json.integer`, `json.canonical`, `json.f32-exact`, `json.hashed-object`)" alongside Section B.3: "Integers in JSON: a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1)... `rule:json.integer`".
- **Readings:**
  - **Reading A:** `rule:json.integer` defines what counts as an `integer` wherever a schema, manifest field, or vector file requires an integer; arbitrary hashed JSON under `rule:json.canonical` permits any finite-f64 JSON number (including `-0`, fractions, exponents, and integer literals outside `±(2^53 - 1)`), rounding each number to the nearest f64 with ties to even.
  - **Reading B:** Because Section B.2 groups `json.integer` among "§B.3's rules for the JSON they hash", any integer-formatted token outside `±(2^53 - 1)` or `-0` inside hashed JSON breaks the hash rules and is rejected.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{"n": 9007199254740993, "z": -0}'`. Reading A returns `{"outcome": "accept", ...}` (hashing `{"n":9007199254740992,"z":0}`); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). `rule:json.canonical` itself explicitly says "`-0` is written `0`" and "no number that rounds to an infinite f64", and `json.canonicalize` explicitly states "Each number in it is rounded to the nearest f64, ties to even, so `9007199254740993` becomes `9007199254740992`".

---

## `rule:json.canonical`

### Point 1: How nesting depth 32 is counted for containers versus scalar values
- **Quote:** "and no value nested more than 32 deep, counting the top-level value as depth 1. `rule:json.canonical`"
- **Readings:**
  - **Reading A (Value-tree depth):** Every JSON value (object, array, string, number, boolean, or null) has a depth: the top-level value has depth 1, and every element of an array or member value of an object at depth `d` is a JSON value at depth `d + 1`. Thus 32 nested empty arrays (an outermost array at depth 1 down to an empty innermost array at depth 32) has maximum value depth 32 and is accepted, whereas 32 nested arrays whose innermost array holds `0` puts the value `0` at depth 33 and is rejected.
  - **Reading B (Container-only depth):** Only structured containers (objects and arrays) contribute to nesting depth, while scalar values do not add a level beyond their enclosing container. Under this reading, 32 nested arrays whose innermost array holds `0` has container depth 32 and is accepted, and only a 33rd array or object is rejected.
  - **Reading C (32 levels below root):** "nested more than 32 deep" allows 32 levels inside the depth-1 top-level value, rejecting only at depth 34.
- **Distinguishing input:** Operation `id.generator-hash` with `tensors` set to `[]` and `text` set to 31 nested single-key objects wrapping an inner array `[0]` (that is, `{"a": ... [0] ...}` with 31 objects and 1 array, so the array is at depth 32 and `0` is inside it; or for `provenance.config-hash`, `text` set to 32 nested single-key objects `{"a": ... {"a": 0} ...}` where the 32nd object holds scalar `0`). On 32 nested objects `{"a": ... {"a": 0} ...}`, Reading A places `0` at depth 33 and returns `{"outcome": "reject"}`; Reading B and Reading C return `{"outcome": "accept", ...}`. (On 32 nested objects where the 32nd object is empty `{}`, Reading A and Reading B both accept at depth 32.)
- **Choice and rationale:** Chose **Reading A** (dismissed Readings B and C). In RFC 8259 Section 3, `0` is a "JSON value" on equal footing with `{}` and `[]`. The text says "no **value** nested more than 32 deep, counting the top-level **value** as depth 1": if the top-level value has depth 1, a value directly inside it has depth 2, and by induction a value inside 32 enclosing containers has depth 33 (`> 32`). Reading C is contradicted by the explicit base-case anchor "counting the top-level value as depth 1".

### Point 2: Whether object member names add a depth level
- **Quote:** "and no value nested more than 32 deep, counting the top-level value as depth 1. `rule:json.canonical`"
- **Readings:**
  - **Reading A:** In an object at depth `d`, each member maps a name string to a child JSON value at depth `d + 1` (even if the member name itself were assigned a depth, it sits directly inside the depth-`d` object at `d + 1`, no deeper than its paired member value). Thus 31 nested objects whose 31st object holds `{"k": 0}` has `"k"`'s value `0` at depth 32 and is accepted.
  - **Reading B:** Treating an object member `(key, value)` as an intermediate wrapper node at depth `d + 1` and its value at depth `d + 2`, which would make `{"k": 0}` at the root have depth 3 instead of 2.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to 16 nested objects `{"a": {"a": ... {"a": {}} ...}}` (17 `{}` levels total). Reading A assigns max depth 17 and accepts; Reading B assigns depth `1 + 2 * 16 = 33` and rejects.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). RFC 8259 defines `member` as a grammar production `string name-separator value`, not a JSON value; an object's direct child values are its member values at depth `d + 1`.

### Point 3: Duplicate object member names before versus after escape decoding
- **Quote:** "Hashed JSON has no duplicate member names"
- **Readings:**
  - **Reading A:** Member names are compared as decoded Unicode strings (after unescaping JSON escape sequences), so an object containing both `"a"` and the six-character escape sequence (backslash, u, 0061) has duplicate member names and is rejected.
  - **Reading B:** Member names are compared as raw source substrings prior to escape decoding, only rejecting byte-identical raw key tokens.
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` holds a JSON object with two keys: literal `"a"` mapped to `1`, and escaped `(backslash, u, 0061)` mapped to `2`. Reading A returns `{"outcome": "reject"}`; Reading B would either fail during canonicalization or emit invalid duplicate keys.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Under RFC 8259 Section 7 and RFC 8785 Section 3.2.3, `"a"` and `(backslash, u, 0061)` represent the exact same member name `"a"`, and JCS cannot serialize an object with two identical canonical member names.

### Point 4: Escaped UTF-16 surrogate pairs versus lone surrogates
- **Quote:** "Hashed JSON has no duplicate member names, no unpaired surrogates"
- **Readings:**
  - **Reading A:** A high-surrogate escape (backslash, u, D800 through DBFF) immediately followed by a low-surrogate escape (backslash, u, DC00 through DFFF) in a JSON string is a valid paired surrogate per RFC 8259 Section 7; it decodes to the corresponding supplementary Unicode scalar value (U+10000..U+10FFFF) and is serialized in canonical JSON as its raw 4-byte UTF-8 sequence. Only a high surrogate not immediately followed by a low surrogate, or a low surrogate not preceded by a high surrogate, is an unpaired surrogate and rejected.
  - **Reading B:** Every surrogate escape (backslash, u, D800 through DFFF) is rejected, even when properly paired.
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` holds an object `{"s": "..."}` where the string value consists of the twelve characters `(backslash, u, D83D, backslash, u, DE00)` (encoding U+1F600). Reading A returns `{"outcome": "accept", ...}` (hashing the raw UTF-8 bytes of U+1F600); Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). RFC 8259 represents supplementary characters via UTF-16 surrogate-pair escapes, and the specification pointedly says "no **unpaired** surrogates", permitting paired ones.

### Point 5: Numbers above `MAX_F64` that still round to finite `MAX_F64`
- **Quote:** "no number that rounds to an infinite f64" and (in `json.canonicalize`) "Each number in it is rounded to the nearest f64, ties to even".
- **Readings:**
  - **Reading A:** A JSON number is rejected for overflow if and only if IEEE 754 binary64 round-to-nearest, ties-to-even produces `+Infinity` or `-Infinity` (magnitude at least `(2 - 2^-53) * 2^1023`, approximately `1.797693134862315808e+308`). A number strictly greater than `MAX_F64` (`(2 - 2^-52) * 2^1023`) but strictly below `(2 - 2^-53) * 2^1023`, such as `1.79769313486231575e+308`, rounds to finite `MAX_F64` and is accepted.
  - **Reading B:** Any number whose exact decimal value exceeds `MAX_F64` is rejected.
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{"x": 1.79769313486231575e+308}'`. Reading A accepts (canonicalizing `x` to `1.7976931348623157e+308`); Reading B rejects.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The text literally says "rounds to an infinite f64", which directly invokes the result of IEEE 754 rounding.

### Point 6: Leading byte-order mark (code point U+FEFF) in JSON `text`
- **Quote:** "`text`, a string holding JSON text (RFC 8259)." and Section B.13: "A vector file is UTF-8 JSON, without a byte-order mark... The reasons are `json` (not UTF-8 JSON as above: a byte-order mark, an unpaired surrogate, or text that isn't JSON)".
- **Readings:**
  - **Reading A:** A `text` string beginning with the code point U+FEFF is not valid RFC 8259 `JSON-text` (whose `ws` production in RFC 8259 Section 2 permits only U+0020, U+0009, U+000A, and U+000D) and is rejected (`{"outcome": "reject"}`). (By contrast, U+FEFF inside a quoted JSON string literal is an ordinary Unicode scalar value and is accepted.)
  - **Reading B:** Relying on RFC 8259 Section 8.1 ("implementations that parse JSON texts MAY ignore the presence of a byte order mark"), a leading U+FEFF in `text` is stripped and accepted.
- **Distinguishing input:** Operation `provenance.config-hash` where `text` is the three-character string consisting of U+FEFF followed by `{}`. Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", ...}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). RFC 8259 Section 2's grammar excludes U+FEFF from `JSON-text`, RFC 8259 Section 8.1 forbids adding a BOM, Section B.13 explicitly treats a BOM as non-JSON, and standard JSON string parsers (`serde_json::from_str`, Python `json.loads`) reject a leading U+FEFF in a string.

### Point 7: Carriage return (U+000D) as JSON whitespace versus "Unix line endings"
- **Quote:** Section B.3 bullet 1: "Text: UTF-8, Unix line endings." alongside "`text`, a string holding JSON text (RFC 8259)." and Section B.4.1: "neither the whitespace and member order of `generator.json` nor the header of `embedding.safetensors` changes it."
- **Readings:**
  - **Reading A:** JSON `text` inputs are parsed according to RFC 8259 Section 2, where whitespace `ws` explicitly includes carriage return (U+000D) as well as line feed (U+000A), horizontal tab (U+0009), and space (U+0020); canonicalization strips all unquoted RFC 8259 whitespace.
  - **Reading B:** "Text: UTF-8, Unix line endings" forbids U+000D in `text`, causing JSON with CRLF line endings to be rejected.
- **Distinguishing input:** Operation `provenance.config-hash` where `text` consists of `{`, U+000D, U+000A, and `}`. Reading A accepts and hashes `{}`; Reading B rejects.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Bullet 1 carries no rule ID and states the convention for text files written in these formats (such as FVF), whereas the JSON operations explicitly cite RFC 8259 and `rule:json.canonical`, and Section B.4.1 states that whitespace in `generator.json` does not affect the hash.

### Point 8: Unicode normalization of strings and member names
- **Quote:** "strings and numbers written as ECMAScript writes them, so `-0` is written `0`, 10^−7 is written `1e-7`, and `é` is written as itself, not escaped."
- **Readings:**
  - **Reading A:** Strings and member names are unescaped to their exact sequence of Unicode scalar values without Unicode normalization (NFC/NFD), as RFC 8785 Sections 3.2.2.2 and 3.2.4 specify. For example, `(backslash, u, 00e9)` becomes single code point U+00E9, while U+0065 followed by U+0301 remains those two code points, and an object with both as keys has two distinct keys.
  - **Reading B:** Strings are NFC-normalized so decomposed `e` plus combining acute (U+0065, U+0301) is rewritten to U+00E9.
- **Distinguishing input:** Operation `provenance.config-hash` where `text` holds an object whose key is `"e"` followed by combining acute U+0301 (`(backslash, u, 0301)`). Reading A hashes the UTF-8 bytes of U+0065 followed by U+0301; Reading B hashes U+00E9 (and would reject an object containing both U+00E9 and U+0065+U+0301 as duplicate keys).
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). RFC 8785 explicitly specifies no Unicode normalization; "`é` is written as itself, not escaped" contrasts raw UTF-8 output with ASCII six-character Unicode escape sequences (backslash, u, followed by four hex digits).

### Point 9: Hexadecimal letter case in control-character escapes in canonical JSON output
- **Quote:** "as RFC 8785 (the JSON Canonicalization Scheme) defines it... strings and numbers written as ECMAScript writes them"
- **Readings:**
  - **Reading A:** Control characters in U+0000..U+001F other than U+0008 (backspace: backslash, b), U+0009 (tab: backslash, t), U+000A (line feed: backslash, n), U+000C (form feed: backslash, f), and U+000D (carriage return: backslash, r) are written with **lowercase** hexadecimal digits `(backslash, u, 00xx)` (for instance, vertical tab U+000B as `backslash, u, 000b`), as both RFC 8785 Section 3.2.2.2 and ECMAScript `JSON.stringify` specify.
  - **Reading B:** Control-character escapes use uppercase hex digits (such as `backslash, u, 000B`), as seen in RFC 8785's prose table summary if misread against its normative rule.
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` holds an object mapping `"v"` to the escape `(backslash, u, 000B)`. Reading A hashes `{"v":"<backslash, u, 000b>"}`; Reading B hashes `{"v":"<backslash, u, 000B>"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Both RFC 8785 Section 3.2.2.2 ("MUST be serialized using lowercase hexadecimal Unicode notation") and ECMAScript `JSON.stringify` mandate lowercase hex.

### Point 10: Object member sorting by UTF-16 code units versus Unicode code points or UTF-8 bytes
- **Quote:** "object members sorted by the UTF-16 code units of their names"
- **Readings:**
  - **Reading A:** Member names are sorted lexicographically by their sequence of unsigned 16-bit UTF-16 code units (equivalent to big-endian UTF-16 byte order). Consequently, a supplementary character such as U+1F600 (whose high surrogate is 0xD83D) sorts **before** a BMP character in U+E000..U+FFFF such as U+E000 (code unit 0xE000), because `0xD83D < 0xE000`.
  - **Reading B:** Sorting member names by Unicode scalar values (code points) or UTF-8 bytes (where U+E000 `0xE000` sorts before U+1F600 `0x1F600`), or by little-endian UTF-16 bytes (`0x00FF` vs `0x0100` swapped).
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` is an object with two keys: single-character key U+E000 (escaped as backslash, u, E000) and single-character key U+1F600 (escaped as backslash, u, D83D followed by backslash, u, DE00). Reading A places U+1F600 first in canonical JSON; Reading B places U+E000 first.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Both the appendix text ("by the UTF-16 code units of their names") and RFC 8785 Section 3.2.3 explicitly specify unsigned 16-bit UTF-16 code-unit comparison.

### Point 11: Escaped solidus (forward slash `/`, U+002F) in JSON strings
- **Quote:** "as RFC 8785 (the JSON Canonicalization Scheme) defines it... strings and numbers written as ECMAScript writes them"
- **Readings:**
  - **Reading A:** On input, the two-character escape (backslash, forward slash) is valid RFC 8259 JSON and decodes to U+002F (`/`). On canonical output, U+002F is written unescaped as literal `/` (never escaped), as required by RFC 8785 Section 3.2.2.2 and ECMAScript `JSON.stringify`.
  - **Reading B:** Preserving or emitting `(backslash, forward slash)` in canonical output, or rejecting `(backslash, forward slash)` on input.
- **Distinguishing input:** Operation `provenance.config-hash` whose `text` maps `"p"` to a string containing `(backslash, forward slash)`. Reading A accepts and hashes `{"p":"/"}`; Reading B either rejects or hashes an escaped slash.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). RFC 8259 Section 7 permits escaping solidus on input, while RFC 8785 Section 3.2.2.2 mandates unescaped `/` in canonical output.

### Point 12: ECMAScript number formatting boundaries versus host-language float formatting
- **Quote:** "as RFC 8785 (the JSON Canonicalization Scheme) defines it... strings and numbers written as ECMAScript writes them, so `-0` is written `0`, 10^−7 is written `1e-7`"
- **Readings:**
  - **Reading A:** Numbers follow ECMA-262 `Number::toString` (RFC 8785 Section 3.2.2.3): integer-valued floats with magnitude below `10^21` have no decimal point (`1.0` becomes `1`, `1e20` becomes `100000000000000000000`), `1e21` becomes `1e+21`, fixed-point small numbers go down to `1e-6` (`0.000001`) while `1e-7` becomes `1e-7`, and single-digit exponents have no leading zero (`1e-7`, never `1e-07`).
  - **Reading B:** Using a host language's default shortest-round-trip float formatter (such as Python `repr`, which formats `1.0` as `1.0`, `1e-5` as `1e-05`, and `1e16` as `1e+16`, or Rust `ryu`/`Display` without ECMAScript exponent thresholds).
- **Distinguishing input:** Operation `provenance.config-hash` with `text` set to `'{"a": 1.0, "b": 1e-6, "c": 1e20}'`. Reading A hashes `{"a":1,"b":0.000001,"c":100000000000000000000}`; Reading B produces a different string and hash.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Both RFC 8785 and the text's explicit reference to ECMAScript require ECMA-262 `Number::toString`.

---

## `rule:hash.file-set`

### Point 1: Hashing an empty file list (zero files)
- **Quote:** "File-set hash: SHA-256 over a list of files, each with a path: for each file, in order of the UTF-8 bytes of the paths, the path's byte length (u64 little-endian) and bytes, the file's byte length (u64 little-endian), and the SHA-256 of the file's bytes, as its 32 bytes. `rule:hash.file-set`"
- **Readings:**
  - **Reading A:** An empty list of files appends zero records to SHA-256 and yields the SHA-256 digest of the empty byte sequence (`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`).
  - **Reading B:** "a list of files" requires at least one file and refuses an empty file set.
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": []}` (or containing only `manifest.json`). Reading A returns `{"outcome": "accept", "content_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). `rule:hash.file-set` specifies a per-element loop over a list with no non-emptiness precondition; when an operation requires specific files to exist (as `rule:id.local-files` does), it states that refusal explicitly.

### Point 2: Binary framing (no file-count prefix and raw 32-byte per-file digest without a 32-byte length prefix)
- **Quote:** "Hashes that this appendix defines: SHA-256, written as lowercase hex." and "for each file, in order of the UTF-8 bytes of the paths, the path's byte length (u64 little-endian) and bytes, the file's byte length (u64 little-endian), and the SHA-256 of the file's bytes, as its 32 bytes. `rule:hash.file-set`"
- **Readings:**
  - **Reading A:** Nothing precedes the first file record (no u64 file count), and for each file the stream is strictly: 8-byte u64 LE `len(path_utf8)`, `path_utf8`, 8-byte u64 LE `len(file_bytes)`, and the 32 raw binary digest bytes `sha256(file_bytes)` (no extra u64 `32` before the digest, and not 64 ASCII hex bytes).
  - **Reading B:** Prepending a u64 LE file count, prepending u64 `32` before the digest, or feeding 64 lowercase hex characters for the per-file SHA-256.
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": [{"path": "a", "kind": "file", "link": false, "data": ""}]}`. Reading A hashes `8 + 1 + 8 + 32 = 49` bytes; Reading B hashes a different byte sequence and yields a different `content_hash`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The text explicitly enumerates every field in order and clarifies "as its 32 bytes" to override the hex-output convention for intermediate per-file digests.

---

## Directories in operations (Section B.3 shared input specification)

### Point 1: Presence of `data` on a symbolic link resolving to a file (`kind: "file", link: true`)
- **Quote:** "each an object with exactly the keys `path`, `kind` and `link`, and `data` for a file... `link` is true when the entry is a symbolic link, and its `kind` is then what the link resolves to."
- **Readings:**
  - **Reading A:** `data` is required whenever `kind` is `"file"` (both `link: false` and `link: true`) and forbidden whenever `kind` is `"directory"`, `"missing"`, or `"other"`.
  - **Reading B:** `data` is allowed only on regular non-link files (`kind: "file", link: false`), and omitted when `link: true`.
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": [{"path": "a", "kind": "file", "link": true, "data": "00"}]}`. Reading A accepts this as valid input and hashes the 1-byte file `"a"`; Reading B rejects it as `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Entries carry no symlink target path; because `kind` on a symlink is "what the link resolves to" and both directory hash rules say a symlink counts as the file it resolves to, `kind: "file", link: true` must carry `data` so its bytes can be hashed.

### Point 2: Empty string `""` as `path`
- **Quote:** "`path` is the entry's path relative to the directory: its names joined by `/`, each name non-empty and neither `.` nor `..`."
- **Readings:**
  - **Reading A:** A relative entry path has one or more `/`-separated names, each non-empty, so `path: ""` (as well as leading `/`, trailing `/`, or `//`) has an empty name and is invalid input (`{"invalid_input": true}`).
  - **Reading B:** `path: ""` represents zero names joined by `/` (an entry for the root directory itself) and is valid input.
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": [{"path": "", "kind": "directory", "link": false}]}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "accept", ...}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Top-level entries like `"manifest.json"` have no `/`, showing that the root directory itself is not an entry in `entries`, and splitting `""` on `/` yields an empty name.

### Point 3: Characters permitted inside a path segment name (U+0000 NUL and U+005C backslash)
- **Quote:** "`path` is the entry's path relative to the directory: its names joined by `/`, each name non-empty and neither `.` nor `..`." and Section B.4.1: "A name that isn't UTF-8 can't be given in this input."
- **Readings:**
  - **Reading A:** In the abstract JSON `entries` format, any non-empty UTF-8 string without `/` that is neither `"."` nor `".."` is a valid segment name (including one containing U+0000 NUL or a backslash character U+005C).
  - **Reading B:** Segment names containing the code point U+0000 (NUL) are rejected as `{"invalid_input": true}` because POSIX directory entries cannot contain NUL bytes.
  - **Reading C:** Backslash (U+005C) is treated as an alternate path separator or forbidden in segment names.
- **Distinguishing input:** Operation `output.content-hash` with a single file entry whose `path` consists of `"a"`, U+0000, `"b"` (or `"a"`, backslash U+005C, `"b"` without a parent `"a"` directory entry), `kind: "file"`, `link: false`, `data: ""`. Reading A accepts both as valid single-segment filenames; Reading B returns `{"invalid_input": true}` on the U+0000 path; Reading C returns `{"invalid_input": true}` on the backslash path due to missing parent `"a"`.
- **Choice and rationale:** Chose **Reading A** (dismissed Readings B and C). Section B.3 gives an explicit, self-contained syntactic definition of `entries` for cross-language test vectors without OS filesystem calls: `/` is the sole separator ("its names joined by `/`") and the sole per-name restrictions stated are "each name non-empty and neither `.` nor `..`".

### Point 4: Ordering of parent directory entries relative to child entries in `entries`
- **Quote:** "and the part of a path before its last `/`, when it has one, is the path of an entry of kind `directory` that isn't a link."
- **Readings:**
  - **Reading A:** Order-independent membership condition: the parent directory entry may appear either before or after its child entries in the `entries` JSON array.
  - **Reading B:** The parent directory entry must appear at an earlier index in `entries` than any child under it.
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": [{"path": "d/f", "kind": "file", "link": false, "data": ""}, {"path": "d", "kind": "directory", "link": false}]}`. Reading A returns `{"outcome": "accept", ...}`; Reading B returns `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The specification states an existential property ("is the path of an entry...") without any array-order requirement.

### Point 5: Empty hex string `""` for `data` on a zero-byte file
- **Quote:** "`data` is a file's bytes as lowercase hex, two digits for each byte."
- **Readings:**
  - **Reading A:** A 0-byte file has `2 * 0 = 0` lowercase hex digits, so `data: ""` is valid input representing an empty file.
  - **Reading B:** `data` must be non-empty (at least two hex digits).
- **Distinguishing input:** Operation `output.content-hash` with `{"entries": [{"path": "empty", "kind": "file", "link": false, "data": ""}]}`. Reading A returns `{"outcome": "accept", ...}`; Reading B returns `{"invalid_input": true}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Zero-byte files are standard valid files, and two digits per byte yields zero characters for zero bytes.
