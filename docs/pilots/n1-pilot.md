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
