# scripts/

The only place Python is allowed (SPEC.md §5.4). Each script below has a row in §5.4's table.
Brightfield never runs these: they read and write files, and `cargo build` and `cargo test`
work without Python.

| Script | Produces | What Rust lacks | §5.4 row |
|---|---|---|---|
| `conformance/check.py` | Nothing on disk. Given `formats/testdata`, exit status 0 when every file is valid and every recomputed vector matches its `expected` value. Given `--invalid formats/invalid-vectors`, exit status 0 when it rejects every file there for the reason its name gives. Otherwise 1, or 2 for wrong arguments. | A second implementation of the formats in another language, so that the conformance suite doesn't share one implementation's library defaults (§B.13). | Independent reference for conformance test vectors |

Run Python scripts with `python3 -I`, so they never import modules from the working directory.
Each folder pins its dependencies in `requirements.txt`.
