# Agent interface and community use

A design note from 2026-12-10. It is not part of SPEC.md and nothing in it is normative. Questions U1–U4 in `docs/open-questions.md` decide what becomes spec text.

## Why

The owner asked how Brightfield could fit into what people already do with open models: download one from Hugging Face and run it in a coding harness. The owner also asked how it could catch on responsibly, "in the mindset that if everyone feels they are in on something, it increases overall safety of the community", and said "the goodhart risk we need to take into account the most" (see CLAUDE.md, "When a layer is finished").

## Where it fits

A downloaded fine-tune raises the question Brightfield's diff modes answer: what changed from the base model to the fine-tune. §8's example pair is a base model and its instruction-tuned version, SmolLM2-135M and SmolLM2-135M-Instruct. `same-dict` applies the base model's dictionary to both models (§6.5), so a dictionary of one base model can be applied to those of its fine-tunes that meet §6.5.1's requirements.

Proposal: the corpus can be the prompts the user's own harness sends (its system prompt, its tool definitions and the user's tasks). Whether such prompts make a usable corpus hasn't been measured. How a corpus is identified in provenance is still open (P1-10a, L6), so this note doesn't say what gets recorded.

## What is missing for "seamless"

- **The CLI.** `crates/brightfield-cli/src/main.rs` prints "Hello, world!". Nothing in this note can be built yet.
- **Model size.** Local development, on an Apple M4 Pro through Metal and a 12 GB GPU through CUDA, is limited to models up to about 2–3B parameters at bf16 (§3). Larger models need cloud GPUs (§13). Quantized capture fits locally but changes activations (§13), and quantization is part of the comparability key (§7.6, §B.9).
- **Dictionaries.** A diff needs a dictionary of the base model. §10.9 plans to publish reference maps for common open models, where licenses allow.

## How people take part (proposal)

Where contributions go in v1 is open: §3 puts a shared feature database outside v1.

- **Contributing dictionaries and maps** of base models. A dictionary's ID is computed from its weights and encoder settings (§B.4.2). Nothing yet checks a map's labels or statistics, or the model and corpus its manifest names.
- **Replicating results** from their provenance (§7.4). Replication needs the corpus, so a diff on a corpus that isn't shared can't be replicated by others.
- **Reviewing labels.** Labels are generated automatically and can be reviewed by people (§4).
- **Contributing truth-set cases.** A case published for everyone to develop against can't also be held back (S22).

## Goodhart's law (proposal: U1–U3)

The risk is that a report becomes a certificate: publishers tune their models until it finds nothing, and users read "nothing found" as "safe".

1. **No verdicts, badges or single scores.** What a report says when a diff makes no calls, and what this rule forbids, are open (U3).
2. **Every run is recorded**, so repeated attempts can be counted. Who counts, what a count is keyed on, and where the record lives are open (U2).
3. **Results carry their flags and §10.7's wording.** A feature is called causal only with flag `K` (§10.7). An agent interface returns the flags and the wording, not bare numbers. (U1)

## Harnesses (proposal: U1)

Build for formats that every harness loads, not for one harness: first a skill (a SKILL.md that drives the CLI), then an MCP server, `brightfield mcp`.

From each harness's documentation, read on 2026-12-10; none of this has been tested:

| Harness | MCP servers | Skills (SKILL.md): folders scanned |
|---|---|---|
| Goose | Its extensions are MCP servers | Include `~/.agents/skills/`, `.agents/skills/`, `~/.claude/skills/` and `.claude/skills/` |
| DeepSeek Harness (DSH) | stdio and Streamable HTTP, set in a Cordis overlay YAML file | `.dsh/skills/` and `.agents/skills/` in the project, configured folders, then `~/.dsh/skills/` and `~/.agents/skills/` by default (`docs/subsystems/skills.md` in its repo) |
| Claude Code | Yes | Include `~/.claude/skills/` and `.claude/skills/` |

No default folder is scanned by all three: `.agents/skills/` serves Goose and DSH, and `.claude/skills/` serves Goose and Claude Code. The same SKILL.md has to be installed where each harness looks.

Proposed tests: each harness in the table, starting with Goose and then DSH, whose README says it is a developer preview and that compatibility-breaking changes will come. DSH plugins are npm packages. `cordis-rs` (github.com/dshbox/cordis-rs), a Rust port of Cordis, doesn't mention loading Rust plugins into DSH. So far, the only route found from Rust into DSH is an MCP server.

## Dual use (U4)

Knockout ablates and steers features (§6.6) and is built in Phase 2a (§11). The `same-dict` FVF example in §B.11.3 includes a call labelled "refusal phrasing". Removing a model's refusals by ablating one direction in its activations is a published technique (Arditi et al., 2024, "Refusal in Language Models Is Mediated by a Single Direction"). Whether ablating Brightfield's features does the same hasn't been measured. A search of SPEC.md on 2026-12-10 found no "misuse", "dual use", "abliteration", "harm", "safety", "disclosure" or "malicious". What Brightfield's documentation says about this, and what an agent interface exposes, are question U4.
