# Readings for §B.13 Conformance (Vector files and matching)

§B.13 defines no `rule:` IDs of its own; the points below cover §B.13's rules for vector files, result matching, and `check.py`'s invalid-vector reason classification.

## Vector file format and reason codes

### Point 1: Syntax of rule IDs in a vector's `rules` array
- **Quote:** "An ID is two or more segments joined by `.`; each segment is lowercase ASCII letters and digits, with single hyphens between words, as in `version.syntax`." and "Each vector is an object with `id`, a string unique in its file; `rules`, a non-empty array of the IDs it tests; `input`, valid input for the operation; `expected`; optionally `note`, a string; and no other keys. Both implementations reject a file that breaks any of this"
- **Readings:**
  - **Reading A:** Each element of `rules` must be a string matching §B.13's rule-ID grammar `^[a-z0-9]+(-[a-z0-9]+)*([.][a-z0-9]+(-[a-z0-9]+)*)+$` (at least two dot-separated segments, lowercase ASCII letters and digits with single internal hyphens, and without the `"rule:"` prefix); otherwise the file is rejected with reason `shape`.
  - **Reading B:** Any string (or any non-empty string) is accepted in `rules` by `shape` without checking the rule-ID lexical grammar.
  - **Reading C:** Each segment must additionally start with a lowercase letter (`^[a-z][a-z0-9]*(-[a-z0-9]+)*([.][a-z][a-z0-9]*(-[a-z0-9]+)*)+$`), or must belong to a hardcoded list of rule IDs in Appendix B.
- **Distinguishing input:** A vector file containing `"rules": ["rule:version.syntax"]` or `"rules": ["not_valid"]` is rejected with reason `shape` under Reading A and Reading C, and accepted under Reading B; `"rules": ["v2.1a"]` is accepted under Reading A and rejected under Reading C.
- **Choice:** Reading A. Dismissed Reading B because §B.13 defines the exact lexical form of an ID immediately before requiring "`rules`, a non-empty array of the IDs it tests ... Both implementations reject a file that breaks any of this". Dismissed Reading C because §B.13 writes "lowercase ASCII letters and digits, with single hyphens between words" without a leading-letter restriction (unlike §B.4 where leading-letter rules are always explicit), and hardcoding only a subset of Appendix B's rules would reject valid cross-section rule references.

### Point 2: Duplicate rule IDs inside one vector's `rules` array
- **Quote:** "`id`, a string unique in its file; `rules`, a non-empty array of the IDs it tests"
- **Readings:**
  - **Reading A:** Duplicate rule ID strings within a single vector's `rules` array (such as `["version.syntax", "version.syntax"]`) are allowed.
  - **Reading B:** Duplicate entries in `rules` are rejected as `shape`.
- **Distinguishing input:** A vector file whose vector has `"rules": ["version.syntax", "version.syntax"]` is accepted under Reading A, and rejected as `shape` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because uniqueness is explicitly stated for `id` ("unique in its file") right next to `rules` and omitted for `rules`.

### Point 3: Empty string `""` for `id` or `note`
- **Quote:** "Each vector is an object with `id`, a string unique in its file; `rules`, a non-empty array of the IDs it tests; `input`, valid input for the operation; `expected`; optionally `note`, a string; and no other keys."
- **Readings:**
  - **Reading A:** `id` and `note` may be any JSON string (including `""`, provided at most one vector in the file has `id: ""`).
  - **Reading B:** `id` must be a non-empty string, rejecting `id: ""` with `shape`.
- **Distinguishing input:** A vector file with one vector having `"id": ""` is accepted under Reading A, and rejected with `shape` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because §B.13 consistently writes "non-empty" whenever emptiness is forbidden (`vectors`, `rules`).

### Point 4: Type of `expected` in `shape` validation
- **Quote:** "`input`, valid input for the operation; `expected`; optionally `note`, a string; and no other keys."
- **Readings:**
  - **Reading A:** Any JSON value allowed in a vector file (object, array, string, integer, boolean, or null) is valid for `expected` at the vector-file `shape` level (if it does not equal the operation's result object, it fails vector matching rather than `shape`; only omitting the `"expected"` key fails `shape`).
  - **Reading B:** `expected` must be a JSON object (since every operation returns a JSON object), so `"expected": null` or `"expected": 1` is rejected as `shape`.
- **Distinguishing input:** In `--invalid` mode, a vector file with `"expected": null` is accepted as a valid vector file (causing a mismatch in normal mode, not a `shape` rejection) under Reading A, and rejected with `shape` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because §B.13 specifies explicit types for `id`, `rules`, `input`, and `note`, while deliberately omitting any type restriction on `expected`.

### Point 5: Boundary between `shape`, `op`, and `input`
- **Quote:** "`shape`: the file's keys or the types of its values break §B.13's rules for a vector file ... `op`: `op` names an operation this program doesn't implement; `input`: a vector's `input` isn't valid input for its operation."
- **Readings:**
  - **Reading A:** If `"op"` is missing or its value is not a string (such as `"op": 123`), the defect is `shape`; if `"op"` is a string not among the 13 implemented operations (such as `"op": "other.op"` or `"op": ""`), the defect is `op`. Similarly, if `"input"` is missing from a vector object, the defect is `shape`; if `"input"` is present with a non-object value (such as `"input": 123` or `"input": null`), the defect is `input`.
  - **Reading B:** `"op": ""` is `shape` rather than `op`, or `"input": 123` is `shape` because all implemented operations take object inputs.
- **Distinguishing input:** An invalid vector file with valid envelope keys and `"input": 123` for `version.check` is rejected with reason `input` under Reading A, and `shape` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because §B.13 places no vector-file-wide type constraint on `input` other than "valid input for the operation" (and §B.2 states "the input is an object with ... A vector whose input has any other form is invalid"), while `"op"`'s vector-file type is string and any unimplemented operation name string fails `op`.

### Point 6: Nesting depth counting in vector files
- **Quote:** "and no value nested more than 32 deep, counting the top-level object as depth 1."
- **Readings:**
  - **Reading A:** Every JSON value (containers and scalar primitives alike) has a depth starting at 1 for the top-level vector-file object: `vectors` is depth 2, each vector object is depth 3, `input` / `expected` is depth 4, and any value inside `input` or `expected` at depth 33 triggers `depth` (whereas an empty `[]` or `{}` at depth 32 is valid).
  - **Reading B:** Only container nesting (`[` and `{`) counts toward the 32 limit, allowing a scalar inside a depth-32 container.
- **Distinguishing input:** A vector file where `expected` (at depth 4) holds 28 nested single-element arrays wrapping `0` (putting the innermost array at depth 32 and `0` at depth 33) is rejected with `depth` under Reading A, and accepted as a valid vector file under Reading B.
- **Choice:** Reading A, for the same reasons as `rule:json.canonical` Point 1 in `readings/B.3.md`.

### Point 7: Byte-order mark vs U+FEFF inside strings
- **Quote:** "A vector file is UTF-8 JSON, without a byte-order mark"
- **Readings:**
  - **Reading A:** Rejects a byte-order mark at the beginning of the file's byte stream (such as the 3-byte UTF-8 BOM `0xEF`, `0xBB`, `0xBF`) with reason `json`, while allowing the code point U+FEFF inside JSON string literals (either UTF-8 encoded or written with backslash, u, `feff` / `FEFF`), as needed by vectors testing U+FEFF handling.
  - **Reading B:** Rejects any occurrence of U+FEFF anywhere in the file.
- **Distinguishing input:** A vector file for `json.canonicalize` whose `"text"` string contains U+FEFF is accepted under Reading A, and rejected as `json` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because U+FEFF is a byte-order mark only at the start of a byte stream (RFC 8259 §8.1); inside a JSON string it is an ordinary Unicode scalar value.

### Point 8: Unpaired surrogates in object keys and paired surrogate escapes
- **Quote:** "no unpaired surrogates in strings"
- **Readings:**
  - **Reading A:** Applies to all JSON strings in the vector file (both object member names and string values). An escaped UTF-16 surrogate pair (high surrogate `D800`..`DBFF` immediately followed by low surrogate `DC00`..`DFFF`) is paired, decodes to a valid supplementary scalar value `U+10000`..`U+10FFFF`, and is accepted; any lone high surrogate, lone low surrogate, or raw UTF-8 encoding of a surrogate code point is rejected with reason `json`.
  - **Reading B:** Any surrogate escape (even a valid high-plus-low surrogate pair) is rejected, or only string values (not object keys) are checked for lone surrogates.
- **Distinguishing input:** A vector file containing a properly paired surrogate escape (backslash, u, `D83D` followed by backslash, u, `DE00`) in `note` is accepted under Reading A and rejected as `json` under Reading B; a vector file with a lone high surrogate escape in an object key inside `expected` is rejected as `json` under Reading A and accepted under the value-only variant of Reading B.
- **Choice:** Reading A. Dismissed Reading B because RFC 8259 §7 defines surrogate pairs as the JSON escape mechanism for supplementary characters (making them paired, not unpaired), and object keys are JSON strings.

### Point 9: Negative zero `-0` in a vector file (`number` vs `json` vs accepted)
- **Quote:** "no number other than an integer (§B.3, rule `json.integer`)"
- **Readings:**
  - **Reading A:** `-0` is syntactically valid RFC 8259 JSON, so it passes the `json` check and is rejected with reason `number` because `rule:json.integer` states "no minus sign on zero". (By contrast, `01` and `+1` are not valid RFC 8259 JSON and are rejected with reason `json`.)
  - **Reading B:** `-0` is parsed into integer `0` by a standard JSON loader and silently accepted, or rejected as `json`.
- **Distinguishing input:** In `--invalid` mode, a vector file containing `-0` in `expected` is rejected with reason `number` under Reading A, and either accepted or rejected with reason `json` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because RFC 8259 §6 permits `-0` as a JSON number while `rule:json.integer` explicitly excludes `-0`.

## Result matching

### Point 10: Boolean vs integer equality (`true` vs `1`, `false` vs `0`)
- **Quote:** "Matching: a result matches `expected` when the two are the same JSON value."
- **Readings:**
  - **Reading A:** Values match only when their JSON types and contents are identical (`true` does not match `1`; `false` does not match `0`; objects compare equal when they have the same key-value pairs regardless of member order; arrays compare element-by-element in order).
  - **Reading B:** Host-language loose equality where boolean `True == 1` and `False == 0` is used.
- **Distinguishing input:** A vector for `json.read-integer` on `{"text": "1"}` with `"expected": {"outcome": "accept", "value": true}` fails matching under Reading A, and erroneously matches under Reading B.
- **Choice:** Reading A. Dismissed Reading B because boolean `true` and number `1` are distinct JSON values in RFC 8259.
