# Report

## Files Read
- `BRIEF.md`
- `appendix-b.md`

No other pre-existing files or directories on the machine were opened, listed, or searched.

## Files Written
- `readings/B.4.md`
- `readings/B.4.1.md`
- `readings/B.4.2.md`
- `readings/B.4.3.md`
- `readings/B.4.5.md`
- `readings/later.md`
- `l5.py`
- `run_tests.py`
- `my-tests/id.model-ref.json`
- `my-tests/id.dict-id.json`
- `my-tests/id.check-collisions.json`
- `my-tests/id.parse-feature.json`
- `my-tests/id.format-feature.json`
- `my-tests/id.resolve-short.json`
- `REPORT.md`

## Readings Listed per Rule and Operation
Counts below show `points (alternative readings)`:

- `rule:json.integer`: 2 (4)
- `rule:id.name`: 4 (8)
- `rule:id.number`: 3 (6)
- Section B.4 opening malformed-or-unsupported rule: 2 (4)
- `rule:id.model-ref`: 1 (2)
- `rule:id.model-short-from-repo`: 3 (6)
- `rule:id.rev7-from-revision`: 1 (2)
- `rule:id.local-weights-hash` (with `rule:id.local-files`): 1 (2)
- `rule:id.synthetic-model` (with `rule:id.generator-hash`): 1 (2)
- `rule:id.planted-model`: 1 (2)
- Operation `id.model-ref`: 4 (9)
- `rule:version.hash-scheme-recorded` and `rule:id.scheme-mark`: 1 (3)
- `rule:id.dict-id-with-scheme`: 1 (2)
- `rule:id.arch`: 1 (2)
- `rule:id.width`: 1 (2)
- `rule:id.hash12` (with `rule:dict.weights-hash`): 1 (2)
- `rule:id.collision`: 1 (2)
- Operation `id.dict-id`: 1 (2)
- Operation `id.check-collisions`: 4 (8) — 3 (6) in `B.4.2.md`, 1 (2) in `later.md`
- `rule:id.feature`: 1 (2)
- `rule:id.site` and `rule:id.site-reserved`: 2 (5) — 1 (3) in `B.4.3.md`, 1 (2) on `rule:id.site` in `later.md`
- Section B.4.4 hooks (`rule:hook.resid-pre`, `rule:hook.attn-out`, `rule:hook.mlp-in`, `rule:hook.mlp-out`, `rule:hook.resid-post`, `rule:hook.synthetic`, `rule:hook.moe-block`): 1 (2)
- `rule:id.index`: 1 (2)
- `rule:id.dict-ref-across-files`: 1 (2)
- `rule:id.short-form`: 1 (2)
- Operation `id.parse-feature`: 1 (2)
- Operation `id.format-feature`: 3 (6)
- Operation `id.resolve-short`: 2 (4)
- `rule:version.syntax`: 2 (4)
- `rule:id.package-ref`: 2 (4)

Total: 51 points (105 alternative readings).

## Unimplementable Requirements or Baseless Guesses
Nothing in the six operations was unimplementable, and nothing required guessing without a textual basis in `appendix-b.md` or `BRIEF.md`. Every candidate ambiguity had supporting evidence in the specification text (documented in `readings/`). For convenience in testing, `l5.py --compute FILE` accepts both `{"op", "inputs"}` files and `my-tests/<op>.json` files carrying the additional `"expected"` array.
