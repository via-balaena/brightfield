# The L4 blind run

`scripts/conformance/l4.py` computes L4's five operations for the Python reference: `id.local-weights-hash`, `id.generator-hash`, `output.content-hash`, `provenance.config-hash` and `comparability.tokenizer-hash`. A model wrote it from a brief and Appendix B only, as in L3 (`../README.md`). `check.py` loads it from its file and adds its operations to its own; `l4.py` is byte for byte the file the writer left, SHA-256 `bfb7a5c24bb29ce2afdf3f05a638ecffc046a6eb66a71cc2de592e1ac1503d64`.

## The run

- **Writer:** Gemini 4 Carbon at thinking level High, in Antigravity, run by the owner on 2026-12-12.
- **Before it:** the owner chose a Claude subagent first. It was given the same appendix, and the same brief but for its working directory's path, and stopped at its first step: a safety check withheld the result of reading the brief, and it wrote nothing. No category was shown. What set it off isn't known. It is the fourth Claude run stopped this way (`../README.md` lists the first three).
- **Inputs:**
  - `BRIEF.md`, as the writer read it, SHA-256 `0312b630a0107d6db740d3a0eab0a2a7c8dfd9c9fd99131643334a0c39e05be4`.
  - `appendix-b.md`, SPEC.md lines 923–1408 before this layer's first commit, SHA-256 `e5cf08966074d750921327a5fb8c3560bceb47c1ba58f3566e015fa766dc1927`. Appendix B has changed since; one sentence of §B.5 came from the readings (`points.md`), and `diff` with SPEC.md shows every change.
- **Order:** by the files' modification times (CST), the readings were saved at 19:55:36 (`B.5.md`, `B.7.md`, `B.9.md`) and 19:56:26 (`B.3.md`, `B.4.md`), and `l4.py` at 19:59:45. `readings/later.md`, which the brief reserves for readings noticed later, was saved at 20:02:53.
- **What it wrote:**
  - `readings/`, with 52 points (`points.md`).
  - `l4.py`. Its `--compute` also accepts an `expected` key, which the brief didn't ask for.
  - `my-tests/`: five `--compute` files with 104 inputs and the results it expected.
  - `REPORT.md`. This copy differs from the writer's in line 6 only, where the working directory's absolute path is written as `~/forge/blind-gemini-l4`. SHA-256 of the original: `a08590fac6a9401f113bb93ac320ab63e8c1523d470e09c74e0227d8288d0fee`.

## First run

These counts were chosen before the run, in the working session; the choice isn't in an earlier commit.

- **A, results:** 0 of the 85 vectors L4 had then give a different result from `l4.py --compute` than from the Rust. Both were run on inputs without expected values (`cargo xtask inputs`).
- **B, its own tests:** the Rust gives each of the 104 inputs in `my-tests/` the result the writer expected.
- **Altered inputs:** each input with each string given a final newline, and each value wrapped in an array and in an object: 0 of 3,472 differ between `l4.py` and the Rust. With the vectors added below, 0 of 4,055 differ, through `l4.py` and through `check.py --compute`.
- **Controls:** a planted difference in a Rust result, the one control chosen before the run, was reported. So were two added during it: a planted wrong expected value, and a copy of `l4.py` that strips whitespace from paths, on which 63 of 1,171 altered inputs differ.

## From readings to vectors

Each of the 52 points' inputs, with the vectors and invalid-input files below, went through both runners: 0 of 116 inputs disagree. `points.md` gives each point what it became.

- For its points, 31 vectors and 12 invalid-input files were added. No invalid-input file covered L4's operations until then, so 14 more were added with them: 11 for the rest of the rules of an operation's directory input (§B.3), such as exact keys, the four kinds, hex data, repeated paths and an entry's parent, and 3 for inputs of the wrong form.
- **A vector that said one thing and held another:** `comparability/tokenizer-hash` `deeper-than-32-outside-sections` held 32 levels, not the 33 its note gave, so both runners accepted it, correctly. The points of `readings/B.9.md` on depth led to it. It is now `depth-32-outside-sections`, and a new `deeper-than-32-outside-sections` holds 33 levels and is refused. The cross-check of the vectors' notes, a script not kept, compared only "Same hash as" and "Differs from" claims; it now also checks a note's depth against its input, and found this vector on the old files.
- **No vector:** a name holding U+0000 (B.3, directories, point 3), and a leading zero or plus sign in an input file (B.3, `json.integer`, point 1), which L2's and L3's vectors decide as text. `points.md` gives the reasons.
- **The text:** §B.5 said "every entry whose name starts with `.`" after "directly in the directory", which one reading attached to both. It now says "every entry, at any depth, whose name starts with `.`".

## Its own tests

To compute one file of `my-tests/` with the Rust, which ignores the `expected` key, and compare:

```sh
BF_COMPUTE_IN=$PWD/docs/blind-reference/l4/my-tests/provenance.config-hash.json BF_COMPUTE_OUT=/tmp/out.json \
  cargo test -p brightfield-formats --test conformance -- --ignored --exact compute
python3 -I -c 'import json,sys; e=json.load(open(sys.argv[1]))["expected"]; r=json.load(open(sys.argv[2])); print(sum(a!=b for a,b in zip(e,r)), "of", len(e), "differ")' \
  docs/blind-reference/l4/my-tests/provenance.config-hash.json /tmp/out.json
```
