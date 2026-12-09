# scripts/

The only place Python is allowed (SPEC.md §5.4). Each script below has a row in §5.4's table.
Brightfield never runs these: they read and write files, and `cargo build` and `cargo test`
work without Python.

| Script | Produces | What Rust lacks | §5.4 row |
|---|---|---|---|
| `conformance/check.py` | Nothing on disk. Exit status 0 when it recomputes every vector in `formats/testdata/` and matches its `expected` value; 1 otherwise. | A second implementation of the formats in another language, so that the conformance suite doesn't share one implementation's library defaults (§B.13). | Independent reference for conformance test vectors |

Run Python scripts with `python3 -I`, so they never import modules from the working directory.
Each folder pins its dependencies in `requirements.txt`.
