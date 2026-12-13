# Brief: a blind reference implementation of five operations of a formats specification

You are writing an independent reference implementation of five operations of a formats specification, working from the specification's text alone. Another implementation exists; yours is valuable precisely because it is written without seeing it, so where the text can be read more than one way, your reading is evidence.

## Where you may look
- Your working directory is `~/forge/blind-gemini-l4`. It holds this brief and `appendix-b.md`, the specification's normative appendix.
- Read those two files and nothing else. Don't open, list or search any other file or directory on this machine. The folders next to this one hold other work on this specification, including the other implementation; looking at them would end the experiment.
- Don't use web search, web fetch or a browser. Don't run git.
- Write only inside your working directory.
- Use Python 3 and its standard library only. The program runs as `python3 -I l4.py …`.

## Special characters
- In the readings files, describe special characters and escape sequences in words. For example, write "a lone high surrogate (backslash, u, D800)" or "the code point U+FEFF", never the escape itself.
- In code and in test files, build such strings in a way that doesn't depend on how your editing tools treat backslashes, such as `chr(0xD800)`, or `json.dumps` with `ensure_ascii=True`.
- If a tool or a safety system refuses or stops any step, stop the task. Don't retry and don't reword. Say in your report what you were writing when it happened.

## What to implement
The operations the appendix defines for conformance testing:
- `id.local-weights-hash` and `id.generator-hash` (§B.4.1);
- `output.content-hash` (§B.5);
- `provenance.config-hash` (§B.7);
- `comparability.tokenizer-hash` (§B.9).

Each one's input, result and the rules it uses are wherever the appendix defines them, including §B.3 (canonical JSON, the file-set hash, and how an operation's input gives a directory) and §B.4.2 (the weights hash). You don't need the appendix's other operations, or its vector files (§B.13).

## Interface: `l4.py`
`python3 -I l4.py --compute FILE`: `FILE` is a JSON object `{"op": OP, "inputs": [...]}`, where `OP` is one of the five operations. Print a JSON array holding one result per input, in order: the operation's result object, or `{"invalid_input": true}` for an input that isn't valid input for `OP`. The file holds no number other than an integer.

## Steps
1. **Before writing any code**, write your readings, one file per section, under `readings/`: `readings/B.3.md`, `readings/B.4.md`, `readings/B.5.md`, `readings/B.7.md` and `readings/B.9.md`. For each rule ID (the `rule:` code spans) these operations use, and each operation above, list every point where the text allows more than one reading of what it computes, accepts or rejects. For each point: quote the words; give the readings; give an input on which they give different results; and say which reading you chose, and why. Be exhaustive: a reading you consider and dismiss still belongs in the list, with why you dismissed it. Don't edit these files once you start writing code; the order is checked from the files' modification times. Readings you notice later go in `readings/later.md`.
2. Write `l4.py`.
3. Test it on inputs you write yourself, under `my-tests/`: for each operation, a file `my-tests/<op>.json` in the `--compute` format with one more key, `expected`, an array of the results you expect, in order. Check that `l4.py` gives them.

## Report
Write `REPORT.md` in your working directory, in under 500 words: the files you wrote; every file you read; how many readings you listed for each rule or operation; and anything in the text you could not implement, or had to guess at with no basis in the text.
