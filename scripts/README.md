# scripts/

The only place Python is allowed (SPEC.md §5.4). Each script below has a row in §5.4's table.
Brightfield never runs these: they read and write files, and `cargo build` and `cargo test`
work without Python.

| Script | Produces | What Rust lacks | §5.4 row |
|---|---|---|---|
| `conformance/check.py` | Nothing on disk. Given `formats/testdata`, exit status 0 when every file is valid and every recomputed vector matches its `expected` value. Given `--invalid formats/invalid-vectors`, exit status 0 when it rejects every file there for the reason its name gives. Otherwise 1, as for wrong arguments. Given `--compute FILE`, where `FILE` is `{"op": …, "inputs": […]}`, it prints a JSON array of one result per input. | A second implementation of the formats in another language, so that the conformance suite doesn't share one implementation's library defaults (§B.13). It was written blind, from Appendix B and a brief alone, and is kept as written except for `docs/blind-reference/check-py.patch` and the sections that load `conformance/l4.py` and `conformance/l5.py`, L4's and L5's operations, each written blind in a later run and kept as written; `l5.py`'s `id.parse-feature` takes the place of this file's own (N1; `docs/blind-reference/`). | Independent reference for conformance test vectors |
| `goodhart-gate/check.py` | Nothing on disk. Given `crates/goodhart-gate/vectors`, exit status 0 when every file is a valid vector file and every recomputed vector matches its `expected` value. Otherwise 1, or 2 for wrong arguments. | A second implementation of `goodhart-gate`'s pure parts in another language, so that its vectors don't share one implementation's library defaults (`crates/goodhart-gate/SPEC.md`, GQ8). | Independent reference for `goodhart-gate`'s conformance vectors |

Run Python scripts with `python3 -I`, so they never import modules from the working directory.
Each folder pins its dependencies in `requirements.txt`.
