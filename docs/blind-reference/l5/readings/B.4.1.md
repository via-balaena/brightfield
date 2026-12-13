# Readings for Section B.4.1 (Model Reference)

This file records every point where the specification text for Section B.4.1's rules (`rule:id.model-ref`, `rule:id.model-short-from-repo`, `rule:id.rev7-from-revision`, `rule:id.local-weights-hash`, `rule:id.local-files`, `rule:id.generator-hash`, `rule:id.synthetic-model`, `rule:id.planted-model`) and operation `id.model-ref` admits more than one reading, including readings considered and dismissed.

---

## `rule:id.model-ref`

### Point 1: Exact length and case of `rev7`
- **Quote:** "`<model_short>@<rev7>`, where `rev7` is 7 lowercase hex characters. `rule:id.model-ref`"
- **Readings:**
  - **Reading A:** `rev7` must be strictly 7 characters from `[0-9a-f]`; uppercase hex characters (`[A-F]`), fewer than 7 hex characters, or more than 7 hex characters (such as a full 40-character hash) break `rule:id.model-ref` and are malformed.
  - **Reading B:** Uppercase hex characters or longer hex prefixes (8 to 40 characters, as git CLI allows) are accepted when parsing a model reference in `id.parse-feature`.
- **Differentiating input:** For `id.parse-feature`, `{"text": "gemma-2-2b@A1B2C3D/0.resid_post/relu-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B accepts.
- **Chosen reading and why:** **Reading A.** The specification states "7 lowercase hex characters" with no variability. Reading B is dismissed.

---

## `rule:id.model-short-from-repo`

### Point 1: ASCII-only lowercasing versus full Unicode lowercasing
- **Quote:** "`model_short` defaults to the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none, with ASCII letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first"
- **Readings:**
  - **Reading A:** Only ASCII uppercase letters (`A` through `Z`, code points U+0041 through U+005A) are lowercased to `a` through `z`; every non-ASCII code point (including Unicode letters whose Unicode lowercase mapping is ASCII, such as U+212A Kelvin sign or U+0130 Latin capital letter I with dot above) is outside `[a-z0-9.-]` and is replaced by a single `-`.
  - **Reading B:** Calling standard Unicode `.lower()` first maps U+212A to ASCII `'k'` and maps U+0130 to two code points (`'i'` followed by U+0307, which then becomes `"i-"`).
- **Differentiating input:** For `id.model-ref`, `kind: "hub"`, `alias: null`, `revision: "0123456789abcdef0123456789abcdef01234567"`, and `repo` equal to `"org/"` followed by the code point U+212A (Kelvin sign) followed by `"model"`. Under Reading A, U+212A becomes `'-'`, producing `"-model"`, which breaks `rule:id.name`, so the result is `{"outcome": "reject"}`. Under Reading B, `.lower()` turns U+212A into `'k'`, producing `"kmodel"`, so the result is `{"outcome": "accept", ...}` with `model_short: "kmodel"`.
- **Chosen reading and why:** **Reading A.** The rule specifically states "with ASCII letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first". Reading B violates both "ASCII letters" and "one for each Unicode code point" (on U+0130) and is dismissed.

### Point 2: Replacement granularity and consecutive disallowed characters
- **Quote:** "and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first"
- **Readings:**
  - **Reading A:** Each disallowed Unicode scalar value (including supplementary-plane code points above U+FFFF and adjacent symbols like `"__"`) is replaced by exactly one `-`, without collapsing consecutive `-` characters and without counting UTF-8 bytes or UTF-16 surrogate pairs.
  - **Reading B:** Consecutive disallowed characters collapse into a single `-`, or supplementary code points produce two `-` characters (UTF-16 code units) or four `-` characters (UTF-8 bytes).
- **Differentiating input:** For `id.model-ref`, `kind: "hub"`, `alias: null`, `revision: "0123456789abcdef0123456789abcdef01234567"`, and `repo` equal to `"org/m"` followed by the code point U+1F600 followed by `"1"`. Reading A accepts with `model_short: "m-1"`; UTF-16 or UTF-8 counting in Reading B produces `"m--1"` or `"m----1"`. (And on `repo: "org/a__b"`, Reading A produces `"a--b"` while collapsing in Reading B produces `"a-b"`.)
- **Chosen reading and why:** **Reading A.** "one for each Unicode code point" explicitly resolves UTF-8/UTF-16 ambiguity and forbids collapsing. Reading B is dismissed.

### Point 3: Repository IDs with no `/`, multiple `/`, or a trailing `/`
- **Quote:** "`model_short` defaults to the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none"
- **Readings:**
  - **Reading A:** Splitting at the last `/` takes the substring strictly after that `/` (or the entire `repo` string when `/` does not occur). Thus `"Model"` gives `"model"`, `"a/b/c/Model"` gives `"model"`, and `"org/"` gives `""` (which is not a name, so when `alias` is `null` it is rejected).
  - **Reading B:** A Hub `repo` must have the exact two-segment Hugging Face form `<owner>/<repo>` with exactly one `/` and non-empty `<owner>`.
- **Differentiating input:** For `id.model-ref`, `{"kind": "hub", "repo": "StandaloneModel", "revision": "0123456789abcdef0123456789abcdef01234567", "alias": null}` (or `repo: "a/b/StandaloneModel"`). Reading A returns `{"outcome": "accept", ...}` with `model_short: "standalonemodel"`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** The text explicitly provides for zero slashes ("or the whole ID if it has none") and multiple slashes ("after its last `/`"). Reading B is dismissed.

---

## `rule:id.rev7-from-revision`

### Point 1: Exact revision format (lengths 40 or 64, lowercase hex, including all-zero commit IDs)
- **Quote:** "`rev7` is the first 7 characters of the repository revision, which is the full git commit ID: 40 lowercase hex characters, or 64 in a repository that uses SHA-256 object IDs. It is not one of this appendix's SHA-256 hashes. `rule:id.rev7-from-revision`"
- **Readings:**
  - **Reading A:** A valid `revision` is any string of length 40 or length 64 made solely of `[0-9a-f]`, including 40 `"0"` characters or 64 `"0"` characters; uppercase hex or any other length (such as 7, 39, 41, or 63) is rejected with `{"outcome": "reject"}`.
  - **Reading B:** Git's null object ID (40 `"0"` characters or 64 `"0"` characters) is rejected because git reserves all-zero OIDs for absent refs, or uppercase hex is lowercased automatically.
- **Differentiating input:** For `id.model-ref`, `{"kind": "hub", "repo": "org/m", "revision": "0000000000000000000000000000000000000000", "alias": null}`. Reading A returns `{"outcome": "accept", ...}` with `rev7: "0000000"`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** The specification defines "full git commit ID" purely syntactically ("40 lowercase hex characters, or 64 in a repository that uses SHA-256 object IDs"), as confirmed by operation `id.rev7` ("when the string is a full git commit ID as rule `id.rev7-from-revision` describes"). Reading B is dismissed.

---

## `rule:id.local-weights-hash` (and `rule:id.local-files`)

### Point 1: Precomputed `local_weights_hash` and `model_repo` construction in `id.model-ref`
- **Quote:** "Local models: `--model-name` is required and becomes `model_short`. `rev7` is the first 7 hex characters of the model directory's local weights hash: the file-set hash (Section B.3) of its identity files, each with its name as its path. The comparability key records `model_repo: "local:<model-name>"` and the full hash as `model_revision`. `rule:id.local-weights-hash`"
- **Readings:**
  - **Reading A:** In `id.model-ref` (`kind: "local"`), `rule:id.local-files` is already upstream (tested by `id.local-weights-hash`); `id.model-ref` accepts any 64-character lowercase hex string `local_weights_hash` and any `name` satisfying `rule:id.name`, producing `model_short = name`, `rev7 = local_weights_hash[:7]`, `model_ref = name + "@" + rev7`, `model_repo = "local:" + name`, and `model_revision = local_weights_hash`.
  - **Reading B:** `name` in `local:<model-name>` cannot be `.` or `..` or contain dots in ways restricted for directory entries (note `.` and `..` already fail `rule:id.name` because they start with `.`, whereas `"a.."` passes `rule:id.name`), so `"a.."` would be rejected on Windows-style path grounds.
- **Differentiating input:** For `id.model-ref`, `{"kind": "local", "name": "a..", "local_weights_hash": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}`. Reading A accepts with `model_repo: "local:a.."`; Reading B rejects.
- **Chosen reading and why:** **Reading A.** `name` is an user-supplied `--model-name` identifier (not a directory path), and `id.model-ref` explicitly says it rejects only "when `alias`, `name` or `case_id` isn't a name". Reading B is dismissed.

---

## `rule:id.synthetic-model` (and `rule:id.generator-hash`)

### Point 1: `model_short` and `model_repo` for synthetic models
- **Quote:** "Synthetic models (truth-set generators): `model_short` is the case ID, and `rev7` is the first 7 hex characters of the generator hash ... Its `model_repo` is `bench:<package>@<version>/<case_id>`, where `<package>@<version>` is the package's reference (Section B.4.5), and its `model_revision` is the full generator hash. `rule:id.synthetic-model`"
- **Readings:**
  - **Reading A:** `model_short` is `case_id` alone (not including the package name), while `model_repo` is `"bench:" + package + "/" + case_id` (where the input `package` field already holds `<package>@<version>`), and `model_revision` is `generator_hash`.
  - **Reading B:** `model_short` includes the package name (such as `<package>-<case_id>`) to disambiguate cases across packages.
- **Differentiating input:** For `id.model-ref`, `{"kind": "synthetic", "package": "toy-v0@0.1", "case_id": "sparse-1", "generator_hash": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}`. Reading A returns `model_short: "sparse-1"` and `model_ref: "sparse-1@0123456"`; Reading B returns `model_short: "toy-v0-sparse-1"`.
- **Chosen reading and why:** **Reading A.** The specification explicitly states "`model_short` is the case ID". Reading B is dismissed.

---

## `rule:id.planted-model`

### Point 1: Exact set and case sensitivity of planted `model` names
- **Quote:** "Its `model_short` is `<case_id>-<model>` and its `model_repo` is `bench:<package>@<version>/<case_id>/<model>`, where `<package>@<version>` is the package's reference (Section B.4.5) and `<model>` is the name of the model's directory: `a`, `b` or `sham`. `rule:id.planted-model`"
- **Readings:**
  - **Reading A:** `model` must be one of the exact lowercase strings `"a"`, `"b"`, or `"sham"`; any other string (such as `"A"`, `"B"`, `"SHAM"`, `"b-prime"`, or `"c"`) causes `id.model-ref` to return `{"outcome": "reject"}`.
  - **Reading B:** Any `rule:id.name` directory name (as in version 0.7 of the changelog before 0.8 fixed the three names) or uppercase `"A"`/`"B"` is accepted.
- **Differentiating input:** For `id.model-ref`, `{"kind": "planted", "package": "planted-v1@1.0", "case_id": "c1", "model": "c", "local_weights_hash": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"}`. Reading A returns `{"outcome": "reject"}`; Reading B accepts.
- **Chosen reading and why:** **Reading A.** Both `rule:id.planted-model` and `id.model-ref` ("or when `model` isn't `a`, `b` or `sham`") and the 0.8 changelog ("A planted model's directory is no longer among the names, since its name is fixed") restrict `model` to those exact three strings. Reading B is dismissed.

---

## Operation `id.model-ref`

### Point 1: Malformed `local_weights_hash` or `generator_hash` (`invalid_input` versus `reject`)
- **Quote:** "Operation `id.model-ref` (Section B.13): the input is an object with a key `kind`, one of `hub`, `local`, `planted` and `synthetic`, and exactly these other keys for it: `hub`: `repo` and `revision`, strings, and `alias`, a string or null; `local`: `name`, a string, and `local_weights_hash`; `planted`: `package`, `case_id` and `model`, strings, and `local_weights_hash`; `synthetic`: `package` and `case_id`, strings, and `generator_hash`. Each hash is 64 lowercase hex characters. ... The result is `{"outcome": "reject"}` when this section refuses the model: when `alias`, `name` or `case_id` isn't a name, when `alias` is null and the default `model_short` isn't a name, when `revision` isn't a full git commit ID, when `package` isn't a package reference (Section B.4.5), or when `model` isn't `a`, `b` or `sham`."
- **Readings:**
  - **Reading A:** "Each hash is 64 lowercase hex characters" is part of the input type specification for `local_weights_hash` and `generator_hash` (which have no other type annotation in the bullet list, unlike `revision`, which is typed as `strings` in the bullet list and listed in the `reject` conditions). Therefore, if `local_weights_hash` or `generator_hash` is not a string of 64 lowercase hex characters (for example `"xyz"` or 64 uppercase `"A"` characters), the input is invalid (`{"invalid_input": true}`), whereas a malformed `revision` string produces `{"outcome": "reject"}`.
  - **Reading B:** Any string in `local_weights_hash` or `generator_hash` is a valid input, and a string that is not 64 lowercase hex characters causes `id.model-ref` to return `{"outcome": "reject"}`.
- **Differentiating input:** For `id.model-ref`, `{"kind": "local", "name": "my-model", "local_weights_hash": "not-hex"}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** Three pieces of text confirm Reading A: (1) every other field in the four bullets has an explicit `, strings` or `, a string or null` type annotation, while `local_weights_hash` and `generator_hash` get their type solely from "Each hash is 64 lowercase hex characters"; (2) the rejection sentence exhaustively lists every condition for `{"outcome": "reject"}` and omits `local_weights_hash` and `generator_hash`; and (3) `id.dict-id` and `id.check-collisions` use the identical phrase "`weights_hash`, 64 lowercase hex characters" as an input precondition (`id.dict-id` has no `"reject"` outcome at all). Reading B is dismissed.

### Point 2: Unrecognized `kind` versus unrecognized `model`
- **Quote:** "the input is an object with a key `kind`, one of `hub`, `local`, `planted` and `synthetic`, and exactly these other keys for it ... The result is `{"outcome": "reject"}` when this section refuses the model: ... or when `model` isn't `a`, `b` or `sham`."
- **Readings:**
  - **Reading A:** An object whose `kind` is not one of `"hub"`, `"local"`, `"planted"`, or `"synthetic"` violates the input specification and yields `{"invalid_input": true}`, whereas a `planted` input whose `model` is a string other than `"a"`, `"b"`, or `"sham"` is valid input and yields `{"outcome": "reject"}`.
  - **Reading B:** Any string `kind` yields `{"outcome": "reject"}` (or conversely any `model` outside `a`, `b`, `sham` yields `{"invalid_input": true}`).
- **Differentiating input:** For `id.model-ref`, `{"kind": "custom", "name": "m", "local_weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A gives `{"invalid_input": true}`; Reading B gives `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** `kind` is constrained inside "the input is...", whereas `model` is typed as a string in "the input is..." and checked in "The result is `{"outcome": "reject"}` when...". Reading B is dismissed.

### Point 3: Constraints on Hub `repo` when `alias` is non-null
- **Quote:** "The result is `{"outcome": "reject"}` when this section refuses the model: when `alias`, `name` or `case_id` isn't a name, when `alias` is null and the default `model_short` isn't a name, when `revision` isn't a full git commit ID, when `package` isn't a package reference (Section B.4.5), or when `model` isn't `a`, `b` or `sham`."
- **Readings:**
  - **Reading A:** `repo` in a `hub` input may be any JSON string; when `alias` is non-null (and is a valid `rule:id.name`), `repo` is not required to produce a valid default `model_short`, is not required to be non-empty, and is recorded verbatim as `model_repo`.
  - **Reading B:** `repo` must still be non-empty (or have non-empty text after its last `/`), even when `alias` is supplied.
  - **Reading C:** `repo` must not begin with `"local:"` or `"bench:"` (to prevent collision with local, planted, and synthetic `model_repo` strings in Section B.9 comparability keys).
- **Differentiating input:** For `id.model-ref`, `{"kind": "hub", "repo": "", "revision": "0123456789abcdef0123456789abcdef01234567", "alias": "my-alias"}` (and `repo: "local:foo"` with `alias: "my-alias"`). Reading A accepts both (with `model_repo: ""` and `model_repo: "local:foo"`); Reading B rejects `repo: ""`; Reading C rejects `repo: "local:foo"`.
- **Chosen reading and why:** **Reading A.** Neither Section B.4.1 nor `id.model-short` places any independent grammar or prefix prohibition on a repository ID, and `id.model-ref` explicitly conditions the `repo` check on "`when alias is null and the default model_short isn't a name`". Readings B and C add unstated rules and are dismissed.

### Point 4: Empty string `alias: ""` versus `alias: null`
- **Quote:** "where a Hub model's `model_short` is `alias` when that isn't null. The result is `{"outcome": "reject"}` when this section refuses the model: when `alias`, `name` or `case_id` isn't a name, when `alias` is null and the default `model_short` isn't a name..."
- **Readings:**
  - **Reading A:** Only JSON `null` means "no alias"; when `alias` is `""` (empty string), `alias` is not null, is checked against `rule:id.name`, fails, and yields `{"outcome": "reject"}`.
  - **Reading B:** `alias: ""` is treated as an absent alias (falling back to the default `model_short` from `repo`), or "when `alias`, `name` or `case_id` isn't a name" literally rejects `alias: null` because `null` isn't a name.
- **Differentiating input:** For `id.model-ref`, `{"kind": "hub", "repo": "google/gemma-2-2b", "revision": "0123456789abcdef0123456789abcdef01234567", "alias": ""}`. Reading A returns `{"outcome": "reject"}`; the empty-string-fallback variant of Reading B returns `{"outcome": "accept", ...}` with `model_short: "gemma-2-2b"`.
- **Chosen reading and why:** **Reading A.** The specification explicitly tests `null` ("when that isn't null" / "when `alias` is null"), which also shows that "when `alias` ... isn't a name" applies when `alias` is a string (not `null`). Reading B is dismissed.
