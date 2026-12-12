# Readings of `id.model-short` (§B.4.1), written before any code

Source: `appendix-b.md` only. Rules used: `id.model-short-from-repo` (§B.4.1), `id.name` (§B.4), the operation sentence in §B.4.1, and §B.13 for what a vector input may hold.

Inputs below are written as the JSON string value of `repo`. "U+XXXX" names a code point.

## R1. What a "character" is

> "every other character outside `[a-z0-9.-]` replaced by `-`, one for each character"

Readings:
- (a) a Unicode code point (scalar value);
- (b) a UTF-8 byte;
- (c) a UTF-16 code unit;
- (d) a grapheme cluster (user-perceived character).

Inputs that differ:
- `a` + U+00E9 (é): (a), (c), (d) give `a-`; (b) gives `a--`.
- `a` + U+1F600 (emoji): (a), (d) give `a-`; (c) gives `a--`; (b) gives `a----`.
- `ae` + U+0301 (combining acute): (a), (c) give `ae-`; (d) gives `a-`; (b) gives `ae--`.

Chosen: (a), code point. §B.3 says text is UTF-8, whose unit of meaning is the code point; bytes and UTF-16 units are encodings of a character, not characters; graphemes need Unicode tables the text never mentions. No normalization is applied first (the text names none).

## R2. Which letters are "lowercased"

> "with ASCII letters lowercased"

Readings:
- (a) only `A`–`Z` map to `a`–`z`; every non-ASCII character, cased or not, is "every other character" and becomes `-`;
- (b) full Unicode lowercasing first, then replacement, so a non-ASCII character whose lowercase form is ASCII survives.

Input that differs: U+212A (KELVIN SIGN) alone. (a): `-`, not a name, reject. (b): lowercases to `k`, accept `k`. Likewise `a` + U+212A: (a) `a-`, (b) `ak`.

Chosen: (a). The text says "ASCII letters".

## R3. Whether the transformation applies when the ID has no `/`

> "the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none, with ASCII letters lowercased and every other character ... replaced"

Readings:
- (a) "with ... lowercased ... replaced" modifies the repository name in both cases;
- (b) it attaches only to the nearest phrase or only to the first, so one of the two cases is used untransformed.

Input that differs: `Foo`. (a): accept `foo`. (b, whole ID untransformed): `Foo` is not a name, reject. Under the other variant of (b), `x/Foo` rejects.

Chosen: (a). The second example (`HuggingFaceTB/SmolLM2-135M` → `smollm2-135m`) shows the with-slash case is transformed, and nothing gives a reason to treat the no-slash case differently.

## R4. Split first or replace first

Same sentence as R3.

Readings:
- (a) take the part after the last `/`, then transform it;
- (b) transform the whole ID (turning `/` into `-`), then there is no `/` left.

Input that differs: `google/gemma-2-2b`. (a): `gemma-2-2b`. (b): `google-gemma-2-2b`.

Chosen: (a). The text's own example decides it.

## R5. An ID that ends in `/`, or is empty

> "the part of the repository ID after its last `/`" ... "If the result isn't a name" ... "`{"outcome": "reject"}` when that isn't a name"

Readings for `google/`:
- (a) the part after the last `/` is the empty string; empty is not a name (`[a-z0-9][a-z0-9.-]*` needs one character); reject;
- (b) a trailing `/` is ignored, giving `google`, accept;
- (c) it is not a repository ID at all, so not valid input (see R6).

Input that differs: `google/` — (a) reject, (b) accept `google`, (c) invalid input. The empty string: (a) reject, (c) invalid input.

Chosen: (a). It is the literal reading of "after its last `/`".

## R6. What "a string holding a repository ID" requires of the string

> "the input is an object with exactly one key, `repo`, a string holding a repository ID"

Readings:
- (a) any string is valid input; "repository ID" says what the string stands for, not a syntax;
- (b) only strings with some repository-ID syntax (for example non-empty, at most one `/`, a restricted character set) are valid input; others are invalid input, not reject.

Inputs that differ: `a/b/c` — (a) accept `c`; (b) invalid input. `a b` — (a) accept `a-b`; (b) invalid input. Empty string — (a) reject; (b) invalid input.

Chosen: (a). The appendix defines no repository-ID syntax, and the rule explicitly handles "every other character", so it expects arbitrary characters. Invalid input is then only: not an object, not exactly the one key `repo`, or a value that is not a string (plus R7).

## R7. Strings and objects a vector file could not hold

> §B.13: a vector file has "no duplicate keys, no unpaired surrogates in strings"; `input` is "valid input for the operation".

The operation sentence does not say whether a `repo` holding an unpaired surrogate (JSON `"a\ud800"`), or an input object written with `repo` twice, is valid input.

Readings:
- (a) an unpaired surrogate is one character outside the class, replaced by `-`; `a` + lone U+D800 gives accept `a-`;
- (b) it is not valid input (it is not a Unicode string and no vector file may carry it): invalid input.

And for `{"repo": "a", "repo": "b"}`: (a) last value wins, accept `b`; (b) first wins, accept `a`; (c) invalid input.

Chosen: invalid input in both cases, because §B.13 excludes both from every file that can carry an input. This is the choice I am least sure of; the operation text itself decides nothing here.

## R8. No trimming, and which slash

> "after its last `/`"

Readings:
- (a) the string is used exactly as given; only U+002F is `/`;
- (b) surrounding whitespace is trimmed; or look-alike separators (`\`, U+FF0F fullwidth solidus) also split.

Inputs that differ: ` gemma` (leading space) — (a) `-gemma`, reject; (b) accept `gemma`. `org\Model` — (a) accept `org-model`; (b) accept `model`.

Chosen: (a). The text names no trimming and one separator.

## R9. Whether a name has a length limit or an end constraint

> "lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`)"

Readings:
- (a) exactly the regex: any length ≥ 1, may end in `.` or `-`, may hold `..` or `--`;
- (b) some unstated limit (a maximum length; no trailing `-`), by analogy with other naming schemes.

Inputs that differ: `Model_` — (a) accept `model-`; (b) reject. A 10,000-character run of `a` — (a) accept; (b) reject.

Chosen: (a). The regex is given and states no limit.

## R10. "digits" in a name

> "lowercase ASCII letters, digits"

Readings: (a) ASCII digits only; (b) any Unicode decimal digit.

This cannot change a result of this operation: the replacement step has already turned every character outside `[a-z0-9.-]` into `-` before the name test. Input U+0663 (ARABIC-INDIC DIGIT THREE): replaced by `-` under both, reject. Listed for completeness; (a) chosen, from the regex.

## Consequence of the choices

After the transformation every character is in `[a-z0-9.-]`, so "is a name" reduces to: non-empty and the first character is in `[a-z0-9]`.
