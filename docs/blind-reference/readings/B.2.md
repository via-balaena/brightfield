# Readings for §B.2 Versioning

## `rule:version.syntax`

### Point 1: Version `0.0`
- **Quote:** "a version is `MAJOR.MINOR`: two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them. A reader rejects a file whose version string has any other form."
- **Readings:**
  - **Reading A:** `"0.0"` is a well-formed version string because both `MAJOR` and `MINOR` are independently allowed to be `0`.
  - **Reading B:** `"0.0"` is malformed because draft format versions in the changelog start at `0.1` and a `0.0` format version is never used.
- **Distinguishing input:** `version.check` with `{"implemented": ["0.6"], "file": "0.0"}` returns `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the syntax rule explicitly specifies the inclusive domain `0 to 4294967295` for each integer with no exclusion of `0.0`.

### Point 2: Leading or trailing whitespace and non-ASCII digits
- **Quote:** "two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them."
- **Readings:**
  - **Reading A:** Any leading or trailing whitespace (such as a space or a newline character U+000A) or non-ASCII Unicode decimal digit makes the version string malformed.
  - **Reading B:** Leading or trailing ASCII whitespace is trimmed before checking `MAJOR.MINOR`.
- **Distinguishing input:** `version.check` with `{"implemented": ["1.0"], "file": " 1.0"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "accept"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because "and nothing else around them" and "ASCII digits" explicitly forbid surrounding whitespace and non-ASCII characters.

## `rule:version.zero-major-exact`

### Point 1: Scope of "while MAJOR is `0`" for multi-version readers
- **Quote:** "while MAJOR is `0`, any change may break compatibility, so a reader accepts a `0.x` file only if it implements exactly that version."
- **Readings:**
  - **Reading A:** The condition applies whenever the file's `MAJOR` is `0`: a reader accepts a `0.x` file if and only if that exact `"0.x"` string appears in `implemented`, regardless of whether the reader also implements `1.y` or higher versions.
  - **Reading B:** Once a reader implements a `1.0` or higher version, `0.x` versions are no longer accepted, or `0.x` rules apply only to pre-1.0 readers.
- **Distinguishing input:** `version.check` with `{"implemented": ["0.6", "1.0"], "file": "0.6"}` returns `{"outcome": "accept"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the second clause states the exact rule: "a reader accepts a `0.x` file only if it implements exactly that version."

## `rule:version.same-major-any-minor`

### Point 1: Accepting both older and newer MINOR versions when MAJOR >= 1
- **Quote:** "From 1.0: MINOR changes are additive (new optional fields, new enum values readers may treat as unknown), so a reader that implements any version of a MAJOR accepts every MINOR version of that MAJOR, older or newer."
- **Readings:**
  - **Reading A:** For `MAJOR >= 1`, if `implemented` contains any `"M.k"` with `M == file_major`, every well-formed `"M.m"` (whether `m < k`, `m == k`, or `m > k`) is accepted.
  - **Reading B:** Standard semantic versioning behavior where a reader implementing `1.2` accepts `1.0`..`1.2` (older or equal) and rejects `1.3` (newer).
- **Distinguishing input:** `version.check` with `{"implemented": ["1.2"], "file": "1.3"}` returns `{"outcome": "accept"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the text explicitly adds "older or newer" (consistent with §B.1's forward-compatible design where readers ignore unknown fields).

## `rule:version.reject-unsupported`

### Point 1: Malformed `file` when `implemented` implements no matching versions
- **Quote:** "A reader rejects every other well-formed version, with an error that names the format, the file's version, and the versions it implements."
- **Readings:**
  - **Reading A:** Only well-formed versions (satisfying `version.syntax`) that are not accepted by `version.zero-major-exact` or `version.same-major-any-minor` are rejected as `unsupported`; malformed strings are always rejected as `malformed` first.
  - **Reading B:** If `implemented` is empty (`[]`), every `file` is immediately `unsupported`.
- **Distinguishing input:** `version.check` with `{"implemented": [], "file": "bad"}` returns `{"outcome": "reject", "reason": "malformed"}` under Reading A, and `{"outcome": "reject", "reason": "unsupported"}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because `version.reject-unsupported` explicitly applies to "every other well-formed version", and `version.check` checks `version.syntax` on `file` before returning `unsupported`.

## `rule:version.hash-scheme-recorded`

Not used by `version.check` or any other operation in the conformance interface (0 points).

## Operation `version.check`

### Point 1: Malformed version string inside `implemented`
- **Quote:** "the input is an object with exactly two keys: `implemented`, an array of the well-formed version strings a reader implements, and `file`, the string a file declares as its version. A vector whose input has any other form is invalid. The result is `{"outcome": "accept"}`; or `{"outcome": "reject", "reason": "malformed"}` when `file` breaks rule `version.syntax`; or `{"outcome": "reject", "reason": "unsupported"}`."
- **Readings:**
  - **Reading A:** If any element of `implemented` is not a string satisfying `rule:version.syntax`, the input itself is invalid (rejected as an `input` defect in vector files, or returning `{"invalid_input": true}` in `--compute`).
  - **Reading B:** A malformed string inside `implemented` causes `version.check` to return `{"outcome": "reject", "reason": "malformed"}`, or malformed entries in `implemented` are ignored.
- **Distinguishing input:** `--compute` on `version.check` with `{"implemented": ["1.0.0"], "file": "1.0"}` produces `{"invalid_input": true}` under Reading A, and `{"outcome": "reject", "reason": "malformed"}` (or `unsupported`) under Reading B.
- **Choice:** Reading A. Dismissed Reading B because the specification deliberately contrasts "`implemented`, an array of the well-formed version strings" with "`file`, the string", followed immediately by "A vector whose input has any other form is invalid", and restricts `"reason": "malformed"` to "when `file` breaks rule `version.syntax`".

### Point 2: Empty `implemented` array
- **Quote:** "`implemented`, an array of the well-formed version strings a reader implements, and `file`, the string a file declares as its version. A vector whose input has any other form is invalid."
- **Readings:**
  - **Reading A:** An empty array `[]` is valid input for `implemented` (yielding `malformed` if `file` breaks `version.syntax`, and `unsupported` otherwise).
  - **Reading B:** `implemented` must be non-empty because a reader in practice implements at least one version, so `[]` is invalid input.
- **Distinguishing input:** `--compute` on `version.check` with `{"implemented": [], "file": "1.0"}` produces `{"outcome": "reject", "reason": "unsupported"}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because whenever Appendix B forbids empty arrays (such as `vectors` and `rules` in §B.13), it explicitly writes "a non-empty array"; here it writes "an array".

### Point 3: Duplicate entries in `implemented`
- **Quote:** "`implemented`, an array of the well-formed version strings a reader implements"
- **Readings:**
  - **Reading A:** Duplicate well-formed version strings in `implemented` (such as `["1.0", "1.0"]`) are valid input.
  - **Reading B:** Duplicate entries in `implemented` make the input invalid because "the well-formed version strings a reader implements" implies a set without duplicates.
- **Distinguishing input:** `--compute` on `version.check` with `{"implemented": ["1.0", "1.0"], "file": "1.0"}` produces `{"outcome": "accept"}` under Reading A, and `{"invalid_input": true}` under Reading B.
- **Choice:** Reading A. Dismissed Reading B because whenever Appendix B requires distinct elements in an array (such as tensor names in §B.4.2 or vector `id`s in §B.13), it states the uniqueness requirement explicitly.
