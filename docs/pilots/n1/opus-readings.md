# Readings of `id.model-short` (Appendix B, §B.4.1)

Written before any code. Text used: §B.4.1 (`rule:id.model-short-from-repo` and
"Operation `id.model-short`"), §B.4 (`rule:id.name`), §B.3 (text is UTF-8),
§B.13 (vector files).

Inputs are written as JSON string literals, escapes included, so `"a\u00e9"` is
the two characters `a` and U+00E9.

Fixed by the text, one reading only (used by every choice below):
- Split at the last `/` first, then map characters. The example
  `google/gemma-2-2b` -> `gemma-2-2b` rules out mapping first (which would turn
  `/` into `-` and leave no `/`).
- Uppercase ASCII letters are lowercased, not replaced (`SmolLM2` -> `smollm2`).
- Runs are not collapsed: "one for each character".
- After the mapping every character is in `[a-z0-9.-]`, so the result fails to
  be a name (`[a-z0-9][a-z0-9.-]*`) only when it is empty or starts with `.` or
  `-`. Full match versus prefix match of the pattern gives the same answer here.

## 1. What a "character" is

Quote: "every other character outside `[a-z0-9.-]` replaced by `-`, one for each
character".

Readings:
- (a) a Unicode code point (scalar value);
- (b) a UTF-16 code unit;
- (c) a UTF-8 byte;
- (d) an extended grapheme cluster.

Inputs where they differ:
- `"a\u00e9"`: (a) `a-`, (b) `a-`, (c) `a--`, (d) `a-`.
- `"a\ud83d\ude00"` (U+1F600, outside the BMP): (a) `a-`, (b) `a--`, (c) `a----`, (d) `a-`.
- `"ae\u0301"` (`e` + COMBINING ACUTE ACCENT): (a) `ae-`, (b) `ae-`, (c) `ae--`, (d) `a-`.

Chosen: (a). It is the unit a decoded JSON string is made of, whatever encoding
carried it; (b) and (c) each depend on an encoding the rule does not mention,
and (d) needs Unicode segmentation rules, and a Unicode version, that the
appendix does not name.

## 2. Which letters are lowercased

Quote: "with ASCII letters lowercased".

Readings:
- (a) only `A`-`Z` become `a`-`z`; every non-ASCII character is replaced by `-`;
- (b) a Unicode lowercase mapping (a language's `lower()` / `toLowerCase()`,
  full mapping) is applied, then characters outside the set are replaced;
- (c) as (b) but with Unicode's simple (one-to-one) lowercase mapping.

Inputs where they differ:
- `"a\u212a"` (KELVIN SIGN, lowercase is ASCII `k`): (a) `a-`, (b) `ak`, (c) `ak`.
- `"a\u0130"` (LATIN CAPITAL I WITH DOT ABOVE; full lowercase `i` U+0307,
  simple lowercase `i`): (a) `a-`, (b) `ai-`, (c) `ai`.

Chosen: (a). The rule names ASCII letters only.

## 3. Unicode normalization before mapping

Quote: none. The rule maps "the repository ID" character by character and no
normalization form is named in §B.3 or §B.4.

Readings: (a) no normalization; (b) NFC first; (c) NFD first; (d) NFKC (or
NFKD) first.

Inputs where they differ:
- `"ae\u0301"`: (a) `ae-`, (b) `a-`.
- `"a\u00e9"`: (a) `a-`, (c) `ae-`.
- `"a\uff21"` (FULLWIDTH LATIN CAPITAL A): (a) `a-`, (d) `aa`.
- `"org\uff0fmodel"` (FULLWIDTH SOLIDUS): (a) `org-model`, (d) `model`.

Chosen: (a). No normalization step is stated.

## 4. Which strings are valid input

Quote: "`repo`, a string holding a repository ID".

Readings:
- (a) every JSON string is valid input; the only failure is the operation's own
  `{"outcome": "reject"}` when the result isn't a name;
- (b) the string must be a well-formed repository ID (for example the Hugging
  Face Hub form `[namespace/]name`: at most one `/`, characters
  `[A-Za-z0-9._-]`, non-empty parts); anything else is invalid input.

Inputs where they differ:
- `"a/b/c"`: (a) accept `c`, (b) invalid input.
- `"Org/My Model"`: (a) accept `my-model`, (b) invalid input.
- `""`: (a) reject, (b) invalid input.

Chosen: (a). The appendix defines no grammar for repository IDs, and the rule
itself provides for IDs with no `/` and for characters outside `[a-z0-9.-]`.

## 5. Unpaired surrogates

Quote: "a string" (§B.4.1); "Text: UTF-8" (§B.3); vector files have "no
unpaired surrogates in strings" (§B.13). A JSON text can still spell one, as
`"\ud800"`.

Readings:
- (a) not valid input;
- (b) valid; the surrogate is one character outside the set and becomes `-`;
- (c) valid; the decoder replaces it with U+FFFD, which becomes `-`.

Input where they differ: `"a\ud800"`: (a) invalid input, (b) accept `a-`,
(c) accept `a-`. (`"\ud800a"`: (a) invalid input, (b) and (c) reject.)

Chosen: (a). §B.3 makes text UTF-8, which cannot encode a lone surrogate, and
§B.13 keeps them out of vector files.

## 6. An empty part after the last `/`

Quote: "the part of the repository ID after its last `/`, or the whole ID if it
has none".

Readings:
- (a) literally the part after the last `/`, which may be empty;
- (b) trailing `/` ignored: the last non-empty part;
- (c) when that part is empty, fall back to the whole ID.

Inputs where they differ:
- `"org/model/"`: (a) reject, (b) accept `model`, (c) accept `org-model-`.
- `"org/"`: (a) reject, (b) accept `org`, (c) accept `org-`.

Chosen: (a). "none" refers to `/`, and no trimming is stated.

## 7. Surrounding whitespace

Quote: "a string holding a repository ID".

Readings: (a) used as given, so whitespace is a character outside the set;
(b) leading and trailing whitespace trimmed first.

Input where they differ: `" org/model "`: (a) accept `model-`, (b) accept `model`.

Chosen: (a). No trimming is stated.

## 8. Duplicate `repo` members in the input object

Quote: "the input is an object with exactly one key, `repo`".

Readings: (a) invalid input; (b) the last member wins (Python's `json`, many
other parsers); (c) the first member wins.

Input where they differ: `{"repo": "A", "repo": "B"}`: (a) invalid input,
(b) accept `b`, (c) accept `a`.

Chosen: (a). The object has two members, and §B.13 forbids duplicate keys in
vector files.

## 9. A `local:` value

Quote: "a string holding a repository ID" (§B.4.1); for local models "the
comparability key records `model_repo: "local:<model-name>"`" (§B.4.1), and
§B.9 calls `model_repo` the "Full repository ID".

Readings: (a) the hub default rule applies to every string; (b) a `local:`
value is a local model's repository ID, whose `model_short` is `<model-name>`.

Input where they differ: `"local:my-model"`: (a) accept `local-my-model`,
(b) accept `my-model`.

Chosen: (a). The operation returns "the default `model_short`", and the text
gives a default only for hub models; for local models `--model-name` is
required.
