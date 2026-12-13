# The blind Python reference (N1)

`scripts/conformance/check.py` was written by a model given only a brief and Appendix B. The brief told it to read nothing else, and its report says it didn't (`REPORT.md`). This folder holds what that writer was given and what it wrote, except its Python, and the patch the layer's fresh review led to. N1 in `docs/open-questions.md` is the decision behind it.

`scripts/conformance/l4.py` and `l5.py`, which `check.py` loads for L4's and L5's operations, were written the same way in later runs; `l4/` and `l5/` hold their records.

## The run

- **Writer:** Gemini 4 Carbon at thinking level High, in Antigravity, run by the owner on 2026-12-12.
- **Before it:** three runs on Claude models were stopped by a safety classifier before writing a file. Two ran on Fable 5.2, with no category shown. One ran on Opus 5.5, and its stop named the category `reasoning_extraction`. What in the brief or the task set them off isn't known.
- **Inputs:**
  - `BRIEF.md`. This copy differs from the one the writer read in line 6 only, where the working directory's absolute path is written as `~/forge/blind-gemini`. SHA-256 of the original: `0f59ff23615c51b53fab1312d56c6753308cabb59d670b20466c5f8cda76cc3d`.
  - `appendix-b.md`, kept here: SPEC.md lines 913–1375 at `9cd8849`, SHA-256 `040575ffb8b368fd7492801e30755b4a655727e1fe4dfafe7c3007d7f11bc83a`. The `l3-schemas` branch, which holds `9cd8849` and the other commits this folder names, is kept after the merge.
- **Order:** the readings were saved before the code. By the files' modification times: `readings/B.2.md` at 01:14:21, the other five section files at 01:17:45, `check.py` at 01:24:54. `readings/later.md`, which the brief reserves for readings noticed later, was saved at 01:28:00.
- **What it wrote:**
  - `readings/`, with 75 points: 8 in §B.2, 14 in §B.3, 24 in §B.4, 10 in §B.6, 7 in §B.12, 10 in §B.13 and 2 in `later.md`. Each point names two or three readings and an input on which they differ.
  - `REPORT.md`.
  - `my-tests/`: 13 vector files with 92 vectors, and 17 invalid files.
  - `check.py`, SHA-256 `7f0dd74339a017b538fd2b8438dec37c3bf98ada7e9bb8f9e067e597e200c71f`. `scripts/conformance/check.py` is that file with `check-py.patch` applied (below), and, from L4 and L5, sections that load `l4.py` and `l5.py` (`l4/README.md`, `l5/README.md`). `l5.py`'s `id.parse-feature` takes the place of this file's own.
  - `build_tests.py`, which generated `my-tests/` (SHA-256 `879911fc9988e75f95ecf5007db9e8495df4940a647c29b747ce0a6fef318163`). It isn't kept, because §5.4 puts Python only under `scripts/`.

## First run

These three counts were chosen before the comparison ran. That choice was made in the working session and isn't in an earlier commit.

- **A, results:** 0 of the 385 vectors at `9cd8849` give a different result from `check.py --compute` than from the Rust. Both were run on inputs without expected values (`cargo xtask inputs`).
- **B, vector files:** `check.py formats/testdata` reported nothing and exited 0.
- **C, invalid files:** `check.py --invalid formats/invalid-vectors` misjudged 0 of 58.
- **Controls:** each of these was reported: a planted difference in one result, two planted wrong `expected` values, a valid file planted among the invalid ones, and a misnamed invalid file.

## From readings to vectors

The N1 pilot showed that runners agreeing doesn't show a reading is pinned (`docs/pilots/n1-pilot.md`, Result). So every point needed a vector that separates its readings, whether or not the runners disagreed. `points.md` gives each of the 75 points a row saying what it became.

- **Points outside §B.13:** 63 of them have an input that a vector can hold, 76 inputs in all, since some points give two. Both runners computed each input. One of them, `json.hashed-object` point 2, was missed when the inputs were first collected, and was added after the rest.
  - They disagreed on one: a tensor of shape [2^53−1, 2^53−1, 0] with no data. The Rust conformance harness called the input invalid, because it multiplied the dimensions with overflow checking before it reached the 0. The spec's size for that tensor is 0 bytes. The harness was fixed in `ff8d566`.
  - 9 inputs were already vectors. For 19 more, an existing vector separates the same readings with another input. The other 48 became 45 vectors and 3 invalid-input files. Each new vector's `note` names its point. One more vector, `synth/check/e-lowercase-f32`, tests a value that one reading names in its text but not in its input, and the fresh review's vectors added two to B.12's point 3, whose vector tested only one of its three comparisons.
- **§B.13, vector files:**
  - Point 1: the Rust conformance harness's loader and the earlier `check.py` both accepted any string in `rules`, though §B.13 defines a rule ID's form. Fixed in `ff8d566`, with `shape--rule-not-an-id.json` and `shape--rule-with-prefix.json`.
  - Points 2, 3, 7 and 8 have vectors in `version/vector-file-edge-cases.json`, and point 8's second input has `json--lone-surrogate-in-key.json`. Point 7's vector holds U+FEFF as raw bytes inside a string; the existing `byte-order-mark` vector holds it as an escape.
  - Point 5 has `input--input-not-an-object.json`.
  - Points 6 and 9 already had invalid files: `depth--33.json` and `number--negative-zero.json`.
- **No vector yet:**
  - Point 1's third reading, that each segment starts with a letter or that only a fixed list of IDs is allowed. `cargo xtask trace` rejects a repository vector that cites a rule SPEC.md doesn't define, and none of the 48 defined IDs has a segment starting with a digit.
  - Point 4, `"expected": null`. It makes a valid file, so it doesn't belong among the invalid files. But no result matches it, so no passing vector can hold it.
  - Point 10, `true` against `1`. A vector holding it must fail to match, so no passing vector can hold it.
  - §B.4, `dict.weights-hash` point 4, an `encoder` nested deeper than 32. A vector file's own depth limit rejects that file first.
  - `later.md`'s `--compute` point. It is about the brief's harness, not the appendix.

## The patch

The layer's fresh review (two reviewers, at `a07f838`) found four defects in the writer's `check.py`. Each is a Python mistake where the text is clear and the Rust follows it, not a reading:

- Its six regular expressions end in `$` and are called with `.match`. Python's `$` also matches just before a final newline, so an `arch`, a name, a site, an integer or a rule ID followed by a newline passed. This reached L2's operations as well as L3's.
- `dict.check-tensors` with an `arch` or `objective` that isn't a string, and `dict.encode` with an `encoder.arch` that isn't one, crashed it with a `TypeError` instead of giving invalid input.

The owner approved patching it here rather than returning it to the writer. `check-py.patch` holds the whole change to the writer's code: `\Z` for `$` in the six expressions, and three `is_str` checks on two lines. The vectors and invalid files that catch each defect were added with it: the vectors whose IDs end in `trailing-newline`, in `dict/check-encoder.json`, `id/parse-feature.json`, `id/package-ref.json` and `json/read-integer.json`, `shape--rule-trailing-newline.json`, and `input--check-tensors-arch-not-a-string.json`, `input--check-tensors-objective-not-a-string.json` and `input--encode-arch-not-a-string.json`. On them, the original reported 7 mismatches, accepted `shape--rule-trailing-newline.json` and crashed on the other three; the patched file and the Rust agree.

Reverting any one of the patch's nine changes makes `check.py formats/testdata` or `check.py --invalid formats/invalid-vectors` fail.

## Its own tests

The Rust gives every one of the 92 vectors in `my-tests/valid/` its `expected` value. It rejects each of the 17 files in `my-tests/invalid/` for the reason its name gives. A planted wrong `expected` and a planted valid file were each reported. To rerun:

```sh
d=$(mktemp -d)
ln -s "$PWD/docs/blind-reference/my-tests/valid" "$d/testdata"
ln -s "$PWD/docs/blind-reference/my-tests/invalid" "$d/invalid-vectors"
BF_FORMATS_DIR=$d cargo test -p brightfield-formats --test conformance every_vector_matches -- --nocapture
BF_FORMATS_DIR=$d cargo test -p brightfield-formats --test conformance every_invalid_file -- --nocapture
```

## The pilot's other readings

The pilot's writers listed other readings of `id.model-short` besides "character" (`docs/pilots/n1-pilot.md`, Result). That record left them to be checked when L1–L2 were redone; this run is that redo. Each is now decided by a vector or can't reach the operation:

- Unicode lowercasing: `kelvin-sign`. A trailing `/`: `trailing-slash`.
- Trimming whitespace: `leading-space-not-trimmed` and `trailing-space-not-trimmed`. A backslash as a separator: `backslash-not-a-separator`. A length limit on names: `thousand-characters`. A `local:` prefix: `local-prefix-not-special`.
- Whether any string is valid input: `empty` returns a reject, not invalid input. A `repo` that isn't a string, an extra key and a missing `repo` have the three `input--model-short-*.json` files.
- An unpaired surrogate or a repeated `repo` key can't reach the operation, because §B.13 rejects such a file first (`json--` and `duplicate-key--` files).
