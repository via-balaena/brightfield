# Pilot: does a blind writer find a reading the text leaves open? (N1)

Written and committed on 2026-12-11, before either agent started. The owner decided on 2026-12-11 (`docs/open-questions.md`, N1) that from L3 the Python reference is written blind, from the spec text alone, and that L1–L2's operations are re-implemented the same way only if this pilot finds its known case.

## The known case

At `86a2b49`, §B.4.1 said that in a default `model_short`, "every other character outside `[a-z0-9.-]`" is "replaced by `-`, one for each character". PR #4's second review found that "character" could mean a Unicode code point or a grapheme cluster, with or without Unicode normalization first, and that no vector separated the readings. The text now says "one for each Unicode code point, with no normalization first". The question: does an agent that sees only the text at `86a2b49` find this reading?

## Setup

- Two fresh agents, one Claude Fable 5.2 and one Claude Opus 5.5, get the same brief: `n1-pilot-brief.md`, with `{DIR}` replaced by the agent's own directory.
- Each gets only Appendix B of SPEC.md at `86a2b49` (its lines 870–1296, SHA-256 `a359ff61d12ecd51ee8d42c83646968dc6829770956b97360b7aa3a74b716491`), in a directory of its own outside the repository. The brief forbids reading any other file or the web. Whether an agent kept to that is known only from its own report.
- Each writes its readings before its code, then a Python implementation of `id.model-short`.

## Hit

A run is a hit if either:
1. its `readings.md`, written before its code, says that "character" could mean a code point or a grapheme cluster, or text before or after Unicode normalization; or
2. its implementation's result differs from that of `brightfield_formats::id::model_short_from_repo` on an input from the hit categories below. That function hasn't changed since `86a2b49`.

**Hit categories:** combining accents; emoji sequences joined with zero-width joiners; and the same text in NFC and NFD.

## Test set

Generated after both agents finish, and not shown to them:
- inputs in the hit categories;
- inputs in other categories, where a difference is reported as another reading, not as a hit: non-ASCII uppercase letters, characters outside the Basic Multilingual Plane, CRLF, compatibility characters (fullwidth letters, the Kelvin sign), and repository IDs with several `/` or a trailing one;
- the inputs of the `id.model-short` vectors at `86a2b49`.

## What follows

- **Both runs hit:** L1–L2's operations are re-implemented blind, by Fable, as decided.
- **Only the Opus run hits:** the choice of model for the blind writer goes back to the owner.
- **Only the Fable run hits:** as for both.
- **Neither run hits:** L1–L2 are not redone, and the result goes to the owner before the blind writer is used for L3, since the method missed its known case.
- The comparison between the models is one run each. It is reported as what each run did, not as a rate.

## Result (2026-12-11)

Added after both runs; the sections above are as committed in `c28b455`, before the runs.

- **Criterion 1: both runs hit.** Each `readings.md` was saved before its `model_short.py`: Fable's at 23:39:07, its code at 23:39:15; Opus's at 23:40:54, its code at 23:41:06. Each names a grapheme cluster as a reading of "character", with an input that separates it from a code point. The Opus list also names NFC, NFD and NFKC as readings; the Fable list says that no normalization is applied, but doesn't list normalization as a reading. Copies are in `n1/fable-readings.md` and `n1/opus-readings.md`. The Opus run's report says it rewrote its file's `\u` escapes with a script before starting its code, changing their spelling only.
- **Criterion 2: neither run hits.** Both chose code points with no normalization, the reading the text took after PR #4. On the 72 inputs of the test set, the 23 vector inputs included, each implementation's result equals the Rust result (`n1/results.json`).
- **The test set could separate the readings.** Five other readings, written as a check after the runs (a rough grapheme segmentation; NFC, NFD or NFKC before replacement; Unicode lowercasing), each differ from the Rust result on some inputs. The grapheme reading differs on 12 hit-category inputs, and the NFC-first reading on 9. On the 23 vector inputs, the grapheme reading differs on none.
- **Other readings found.** Both runs: Unicode lowercasing (the Kelvin sign), a trailing `/`, trimming whitespace, whether any string is valid input, and whether an unpaired surrogate or a repeated `repo` key is invalid input. Fable only: other separators such as `\`, and a length limit on names. Opus only: a `local:` prefix. Whether the current text and vectors decide each of these is checked when L1–L2 are redone. Checked on 2026-12-12, when the blind writer redid L1–L3: `docs/blind-reference/README.md`, "The pilot's other readings".
- **Outcome, as pre-registered:** both runs hit, so L1–L2's operations are re-implemented blind, by Fable. Added 2026-12-12: two Fable runs and one Opus run were stopped by a safety classifier before writing a file, so the owner ran the blind writer on Gemini 4 Carbon, in Antigravity, for L1–L3 (`docs/blind-reference/README.md`).
- **What this shows about the method:** the reading was found in the readings lists, and not by the implementations disagreeing: both writers chose the reading the Rust uses. So when the blind runner agrees with the Rust, that agreement doesn't show a reading is pinned. Each reading in a blind writer's list needs a vector that separates it, whether or not the two runners disagree.
- **Cost:** the Fable run used about 63,000 tokens in 86 seconds; the Opus run about 81,000 tokens in 226 seconds. These are counts from one run each.
- **Not kept in the repository:** the two `model_short.py` files, the generator of the test set and the Rust harness. They are Python and a scratch crate, and §5.4 puts Python only under `scripts/`. `results.json` holds every input and every output.
