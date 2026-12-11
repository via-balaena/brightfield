# Brightfield: instructions for Claude Code

`SPEC.md` is the source of truth.

The review of v0.14 is in `docs/reviews/spec-v0.14/REVIEW.md`. Its findings are being fixed one layer at a time, most foundational first, following `docs/plan-spec-fixes.md`. Read that plan before starting work, and do only the current layer's work: the lowest-numbered layer whose PR (titled `L<n>: …`) has not merged into `main`.

Questions that are not settled yet, and the experiment or decision that settles each one, are in `docs/open-questions.md`.

## When a layer is finished

A layer is finished when all of the following hold. It is never finished just because a review found nothing more.

These criteria measure the goal, a spec that two independent people would implement the same way; they are not the goal (Goodhart's law). In L2 every behaviour-changing mutation of the identifier code was caught and both runners agreed on every vector, yet fresh reviewers found four readings of its rules that no vector decided (PR #4).

- Each review finding assigned to the layer is closed by a referent: a test vector, test, script or measurement. If it can't be closed yet, it moves to `docs/open-questions.md` with the experiment and phase that settle it.
- Each normative rule in the layer has a rule ID and at least one conformance vector.
- For each new or changed rule, the PR lists the readings its words allow (what a "character" is, which side of a boundary is included, which input it starts from) and the vector that tells each pair of readings apart.
- `brightfield-formats` and the Python reference in `scripts/conformance/` agree on every vector.
- The Quality Gate passes.
- One fresh-reviewer pass has run over the layer's diff, using the review's method for that class. The PR records two numbers: findings, and findings that the layer's own edits created. Don't loop until a pass finds nothing. If the second number is above zero, cut prose instead of adding it.
- The PR lists each closed finding ID with its referent. It says what was searched and how, never that nothing is left.

## Working method

- At the start of a layer, ask the owner the decisions that belong to them, with a recommendation.
- One branch and one PR per layer. Never merge; the owner does.
- When a rule or value changes, grep for every phrasing of the old claim in SPEC.md, this file, schemas, vectors and code, and require zero hits.
- If a later layer forces a change in an earlier one, make the change through the earlier layer's vectors and version bump, inside the later PR, and say so in the PR.
- Spec tooling is Rust (an `xtask` crate). Python is only for the §5.4 uses, including the conformance reference.
- Don't write an explanation that has no referent. "Not known" is better than "probably because".

## Decisions (2026-12-09)

1. **Interleave.** A foundational layer's spec text, its vectors and the `brightfield-formats` code that passes them land together.
2. **Two implementations.** Vectors are computed by Rust and by an independent Python reference. A vector counts only when both agree.
3. **One PR per layer.** Each PR bumps the spec version, and the formats version when a format changes, with a changelog entry.
4. **Statistics by experiment.** For statistics and truth-set design questions, fix contradictions and undefined terms in the text. Settle design questions by experiment, and change the spec when the result is in.
5. **IDs unstable until formats 1.0.** Dictionary and feature IDs record a hash-scheme version. A pre-1.0 formats bump may change them, with the vectors updated in the same PR.

## Decisions (2026-12-10)

6. **The Python reference is written from the text.** From L3, a fresh subagent writes the Python reference for each new or changed rule from SPEC.md and the vectors' inputs. It doesn't read the Rust code, the vectors' `expected` values or Claude's notes, and its tool calls are checked for such reads afterwards. Claude then runs the comparison, and the PR says whether each disagreement was a text ambiguity or a bug, and in which runner. Through L2, Claude wrote both runners.

## From SPEC.md §12

This section is copied from SPEC.md §12. When §12 changes, change this section in the same commit; `cargo xtask claude-md` checks that they match.

- Read `SPEC.md` before starting any task; work one milestone at a time and don't start the next until acceptance criteria pass.
- Keep every crate compiling and `cargo test --workspace` green on CPU after each change. Run `cargo fmt` and `cargo clippy -- -D warnings` before finishing a task.
- Follow the language policy (§5.4): all product code is Rust. Never add Python outside `scripts/`, never call Python from Rust, and add a justified row to the §5.4 table before writing any new script.
- Check the go/no-go criteria (§11) at the end of each phase and write the result in the milestone report.
- **Stop at the review checkpoints.** Don't start Phase 2a until checkpoint 1 in §11 has been run and its Critical and Major findings are fixed in the spec, and don't start Phase 2b until checkpoint 2 has. Say so in the milestone report of the phase before each.
- Prefer building on candle-mi and existing formats over reimplementing them. If candle-mi lacks something, note whether it should be upstreamed. Always depend on candle-mi with `default-features = false`.
- Numerical code needs tests against small hand-computed or reference fixtures; use `proptest` for format round-trips and `insta` snapshots for report output.
- Interventions always modify the real activation as specified in §6.6 (raw decoder rows, input normalization undone), never the dictionary reconstruction. Every new intervention gets a test proving the error term is preserved.
- Format changes start in Appendix B: update the spec text and its changelog, bump the format version per §B.2, update schemas and test vectors in `formats/`, then implement in `brightfield-formats`. Never read or write a format outside `brightfield-formats`.
- `brightfield-formats` must never depend on candle, candle-mi, CUDA, or other Brightfield crates.
- **From Phase 1 onward** (once `brightfield bench` exists), any change to dictionary training or matching must be re-run against `brightfield bench`; **from Phase 3 onward** (once it scores diffs on truth sets), so must any change to diffing or scoring. Put before/after results in the commit message. Don't merge changes that reduce benchmark precision or recall without an explanation.
- Follow §10.7 wording in all generated reports: never call a feature causal without flag `K`.
- Secrets come only from environment variables. Never add a CLI flag or config field for an API key, and never print or persist one.
- Don't add a dependency without noting why in the commit message; prefer pure-Rust crates.
- GPU-dependent tests are gated behind the `cuda` feature and skipped in CI. Load models in bf16 on GPU by default; use fp32 where a test needs it and for difference-store captures (§6.1).
- Diff statistics follow §6.5.3 exactly: resample documents, never tokens; apply the minimum count and effect floor; never report a variant as `PASS` on significance alone.
- Large artifacts (`runs/`, `maps/`, model weights, activation stores) are gitignored.
- When a spec detail is ambiguous, write the question into `docs/open-questions.md` and choose the simplest option rather than guessing silently.
