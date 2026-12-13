# The L5 blind run

`scripts/conformance/l5.py` computes L5's six operations for the Python reference: `id.model-ref`, `id.dict-id`, `id.check-collisions`, `id.parse-feature`, `id.format-feature` and `id.resolve-short`. A model wrote it from a brief and Appendix B only, as in L3 and L4 (`../README.md`, `../l4/README.md`). `check.py` loads it from its file and adds its operations to its own. Its `id.parse-feature` replaces the one `check.py` had, which read the dictionary-ID grammar from before L5. `l5.py` is byte for byte the file the writer left, SHA-256 `e77feb1e1f2f6d7d69eb87005c8183e07f23eac187ed9294ec34e832881da172`.

## The run

- **Writer:** Gemini 4 Carbon at thinking level High, in Antigravity, run by the owner on 2026-12-12, the route the owner chose at L5's start (`docs/open-questions.md`, L5's decisions).
- **Inputs:**
  - `BRIEF.md`, as the writer read it, SHA-256 `91d4d1583bbb8a9e05496eb13f406ccc8029b8b0574042abe196f3912646f2f6`.
  - `appendix-b.md`, SPEC.md lines 928–1440 of this layer's working tree before its first commit, SHA-256 `aca5b73815fba79b95fcaf9633dd2d85af70e3f016ca389d464eaf4306cb1c9b`. `diff` with SPEC.md shows any change since.
- **Order:** by the files' modification times (CST), the readings were saved at 23:34:55 (`B.4.md`, `B.4.1.md`) and 23:37:01 (`B.4.2.md`, `B.4.3.md`, `B.4.5.md`), and `l5.py` at 23:39:41. `readings/later.md`, which the brief reserves for readings noticed later, was saved at 23:42:16.
- **What it wrote:**
  - `readings/`, with 51 points (`points.md`).
  - `l5.py`. Its `--compute` also accepts an `expected` key and the form `--compute=FILE`, which the brief didn't ask for.
  - `my-tests/`: six `--compute` files with 89 inputs and the results it expected.
  - `run_tests.py`, which writes `my-tests/` and runs `l5.py` on it. It isn't kept here, since §5.4 allows Python only under `scripts/`. SHA-256 `015ab9f62a891e3c8e8fc8095487f45b9203f22a4b7a5c45153da4a70736f77b`.
  - `REPORT.md`.

## First run

These counts were chosen before the run, in the working session; the choice isn't in an earlier commit.

- **A, results:** 0 of the 204 vectors L5's six operations had then give a different result from `l5.py --compute` than from the Rust. Both were run on inputs without expected values (`cargo xtask inputs`).
- **B, its own tests:** the Rust gives each of the 89 inputs in `my-tests/` the result the writer expected.
- **C, invalid inputs:** `l5.py` marks the input of each of the 27 invalid-input files L5 had then as invalid.
- **Altered inputs:** each input with each string given a final newline, and each value wrapped in an array and in an object: 0 of 2,654 differ between `l5.py` and the Rust. With the vectors added below, 0 of 2,743 differ through `check.py --compute`, as do 0 of the 214 vectors.
- **Controls:** a planted difference in a Rust result, the one control chosen before the run, was reported. So were three added during it: a planted wrong expected value in B, a valid input given to C, and a wrong expected value in a copy of `id/resolve-short.json` run through `check.py`.

## From readings to vectors

Each of the 51 points' inputs went through both runners: 0 of 86 inputs disagree, and on each the Rust gives the result of the reading the writer chose. `points.md` gives each point what it became.

- For its points, 10 vectors and 2 invalid-input files were added. After the fresh review Claude added 15 more, and after the second review 4 more, through operations that `check.py` computes with `l5.py`'s code (`points.md`).
- **No vector:** the width `0` in `id.format-feature` (`readings/B.4.3.md`, operation `id.format-feature`, point 3), which the writer also found no input for. `points.md` gives the reason.

## Its own tests

To compute one file of `my-tests/` with the Rust, which ignores the `expected` key, and compare:

```sh
BF_COMPUTE_IN=$PWD/docs/blind-reference/l5/my-tests/id.model-ref.json BF_COMPUTE_OUT=/tmp/out.json \
  cargo test -p brightfield-formats --test conformance -- --ignored --exact compute
python3 -I -c 'import json,sys; e=json.load(open(sys.argv[1]))["expected"]; r=json.load(open(sys.argv[2])); print(sum(a!=b for a,b in zip(e,r)), "of", len(e), "differ")' \
  docs/blind-reference/l5/my-tests/id.model-ref.json /tmp/out.json
```
