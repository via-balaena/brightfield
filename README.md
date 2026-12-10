# Brightfield

What brightfield is: not yet written.

**Status:** started 2026-12-09. Nothing works yet.

`main` changes only through a pull request, with signed commits and linear history.
A pull request must be up to date with `main` and pass a GitHub Actions check named Quality Gate:
formatting, a check of `brightfield-formats`' dependency tree against a list of candle, CUDA,
Metal and Brightfield crate names, clippy, the build, the tests, the checks of SPEC.md that
`cargo xtask check` runs, and the Python reference recomputing every conformance vector and
rejecting every invalid vector file, on the compiler `rust-toolchain.toml` pins.
A pull request runs its own copy of `.github/workflows/quality-gate.yml`, so it can change the gate.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
