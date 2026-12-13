# Implementation Report

## Files Read
- Pre-existing specification files: `BRIEF.md`, `appendix-b.md`.
- Self-written files read back during verification and testing: `readings/B.3.md`, `readings/B.4.md`, `readings/B.5.md`, `readings/B.7.md`, `readings/B.9.md`, `readings/later.md`, `l4.py`, `my-tests/id.local-weights-hash.json`, `my-tests/id.generator-hash.json`, `my-tests/output.content-hash.json`, `my-tests/provenance.config-hash.json`, `my-tests/comparability.tokenizer-hash.json` (plus `REPORT.md` for word-count check).
- No files or directories outside `~/forge/blind-gemini-l4` were opened, listed, or searched.

## Files Written
- Readings: `readings/B.3.md`, `readings/B.4.md`, `readings/B.5.md`, `readings/B.7.md`, `readings/B.9.md`, `readings/later.md`.
- Implementation: `l4.py`.
- Self-tests: `my-tests/id.local-weights-hash.json`, `my-tests/id.generator-hash.json`, `my-tests/output.content-hash.json`, `my-tests/provenance.config-hash.json`, `my-tests/comparability.tokenizer-hash.json`.
- Report: `REPORT.md`.

## Readings Listed per Rule and Operation
Counts show ambiguity points and total alternative readings considered (including dismissed readings):

- `rule:json.integer`: 3 points (6 readings)
- `rule:json.canonical`: 14 points (29 readings: 12 points / 25 readings in `B.3.md`, plus 2 points / 4 readings in `later.md`)
- `rule:hash.file-set`: 2 points (4 readings)
- §B.3 Directories in operations (shared input format): 5 points (11 readings)
- `rule:id.local-weights-hash`: 1 point (2 readings)
- `rule:id.local-files`: 3 points (6 readings)
- Operation `id.local-weights-hash`: 1 point (2 readings)
- `rule:id.generator-hash`: 1 point (2 readings)
- `rule:dict.weights-hash`: 3 points (6 readings)
- Operation `id.generator-hash`: 5 points (11 readings)
- `rule:output.content-hash`: 4 points (9 readings)
- Operation `output.content-hash`: 1 point (2 readings)
- `rule:provenance.config-hash`: 1 point (2 readings)
- Operation `provenance.config-hash`: 2 points (4 readings)
- `rule:comparability.tokenizer-sections`: 2 points (4 readings)
- `rule:comparability.tokenizer-hash`: 2 points (4 readings)
- Operation `comparability.tokenizer-hash`: 2 points (4 readings)

Total: 52 points (108 readings).

## Unimplementable Clauses and Unfounded Guesses
- **Unrepresentable in operation inputs:** `rule:id.local-files` and `rule:output.content-hash` refuse directory entries whose names are not valid UTF-8. As §B.4.1 notes for `id.local-weights-hash`, a non-UTF-8 name cannot be represented inside a valid UTF-8 JSON `--compute` input file, so that refusal branch cannot be triggered through the JSON operation interface.
- **Guesses with no textual basis:** None. Every ambiguity was resolved using textual evidence in `appendix-b.md` or its normative references (RFC 8259, RFC 8785, IEEE 754, ECMA-262). In `l4.py --compute`, an optional top-level `expected` key is permitted alongside `op` and `inputs` so `my-tests/<op>.json` files run directly with `--compute`. No tool or safety refusals occurred.
