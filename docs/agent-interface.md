# Agent interface and community use

A design note from 2026-12-10. It is not part of SPEC.md and nothing in it is normative. Questions U1–U4 in `docs/open-questions.md` decide what becomes spec text, and at which layer.

## Why

The owner asked how Brightfield could fit into what people already do with open models: download one from Hugging Face and run it in a coding harness. The owner also asked how it could catch on responsibly, "in the mindset that if everyone feels they are in on something, it increases overall safety of the community", and said "the goodhart risk we need to take into account the most" (see CLAUDE.md, "When a layer is finished").

## Where it fits

A downloaded fine-tune raises the question Brightfield's diff modes answer: what changed from the base model to the fine-tune. §8's example pair is a base model and its instruction-tuned version, SmolLM2-135M and SmolLM2-135M-Instruct (SPEC.md:357). `same-dict` applies the base model's dictionary to both models (SPEC.md:241), so a dictionary of one base model can be applied to each of its fine-tunes, subject to `same-dict`'s validity check (SPEC.md:251).

Proposal: the corpus can be the prompts the user's own harness sends (its system prompt, its tool definitions and the user's tasks), so the diff covers the inputs the model is given in use. That data is the user's and stays on their machine. How a corpus is identified in provenance is still open (P1-10a, L6), so this note doesn't say what gets recorded.

## What is missing for "seamless"

- **The CLI.** `crates/brightfield-cli/src/main.rs` prints "Hello, world!". Nothing in this note can be built yet.
- **Model size.** The hardware target is models up to about 2–3B parameters at bf16 on a 12 GB GPU (§3, SPEC.md:38). 8B models need a cloud GPU. Quantized capture fits locally but changes activations (§13, SPEC.md:654), so quantization is part of the comparability key, and quantized outputs are never merged with others without being marked (§7.6, §B.9; SPEC.md:353, 1118).
- **Dictionaries.** A diff needs a dictionary of the base model. §10.9 plans to publish reference maps for common open models, where licenses allow.

## How people take part (proposal)

- **Contributing dictionaries and maps** of base models. The content-hashed IDs and comparability keys that L3–L6 specify are what let someone check that a map they downloaded is the one it claims to be.
- **Replicating results** from their provenance. Reruns are expected to match within documented numerical tolerances (§7.4, SPEC.md:347).
- **Reviewing labels.** Labels are generated automatically and can be reviewed by people (§4, SPEC.md:64).
- **Contributing truth-set cases.** A case published for everyone to develop against can't also be held back (S22).

## Goodhart's law (proposal: U1–U3)

The risk is that a report becomes a certificate: publishers tune their models until it finds nothing, and users read "nothing found" as "safe".

1. **No verdicts, badges or single scores.** When a diff makes no calls, the report says so next to the detection rate measured for that mode on held-back `planted-v1` cases (S22) and the unexplained residual (§10.8). (U3)
2. **Every run is recorded**, so repeated attempts can be counted, whether a person or an agent made them. (U2)
3. **Results carry their flags and §10.7's wording.** A feature is called causal only with flag `K` (SPEC.md:530). An agent interface returns the flags and the wording, not bare numbers. (U1)

## Harnesses (proposal: U1)

Build for formats that every harness loads, not for one harness: first a skill (a SKILL.md that drives the CLI), then an MCP server, `brightfield mcp`. The rules above then live in one place, Brightfield, not in one plugin per harness.

From each harness's documentation, read on 2026-12-10; none of this has been tested:

| Harness | MCP servers | Skills (SKILL.md) |
|---|---|---|
| Goose | Its extensions are MCP servers | Scans `~/.agents/skills/` and `.agents/skills/`, and also `~/.claude/skills/` and `.claude/skills/` |
| DeepSeek Harness (DSH) | stdio and Streamable HTTP, set in a Cordis overlay YAML file | Its page shows it loading a SKILL.md; which folders it scans isn't documented |
| Claude Code | Yes | Yes |

Proposed test order: Goose, then DSH, whose README says it is a developer preview and that compatibility-breaking changes will come. DSH plugins are TypeScript modules. `cordis-rs` (github.com/dshbox/cordis-rs), a third-party Rust port of Cordis, doesn't mention loading Rust plugins into DSH. So far, the only route found from Rust into DSH is an MCP server.

## Dual use (U4)

Knockout ablates and steers features (§6.6) and is built in Phase 2a (SPEC.md:586). The FVF example in §B.11.3 includes a call labelled "refusal phrasing" (SPEC.md:1201). Removing a model's refusals by ablating one direction in its activations is a published technique (Arditi et al., 2024, "Refusal in Language Models Is Mediated by a Single Direction"). Whether ablating Brightfield's features does the same hasn't been measured. A search of SPEC.md on 2026-12-10 found no "misuse", "dual use", "abliteration", "harm", "safety", "disclosure" or "malicious". What Brightfield's documentation says about this, and what an agent interface exposes, are question U4.
