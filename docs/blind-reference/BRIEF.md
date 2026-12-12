# Brief: a blind reference implementation of a formats specification

You are writing an independent reference implementation of a formats specification, working from the specification's text alone. Another implementation exists; yours is valuable precisely because it is written without seeing it, so where the text can be read more than one way, your reading is evidence.

## Where you may look
- Your working directory is `~/forge/blind-gemini`. It holds this brief and `appendix-b.md`, the specification's normative appendix.
- Read those two files and nothing else. Don't open, list or search any other file or directory on this machine. The folders next to this one hold other projects, including the other implementation of this specification; looking at them would end the experiment.
- Don't use web search, web fetch or a browser. Don't run git.
- Write only inside your working directory.
- Use Python 3 and its standard library only. The program runs as `python3 -I check.py …`.

## Special characters
- In the readings files, describe special characters and escape sequences in words. For example, write "a lone high surrogate (backslash, u, D800)" or "the code point U+FEFF", never the escape itself.
- In code and in test files, build such strings in a way that doesn't depend on how your editing tools treat backslashes, such as `chr(0xD800)`, or `json.dumps` with `ensure_ascii=True`.
- If a tool or a safety system refuses or stops any step, stop the task. Don't retry and don't reword. Say in your report what you were writing when it happened.

## What to implement
1. **The operations** the appendix defines for conformance testing:
   - `version.check` (§B.2);
   - `json.canonicalize`, `json.format-number` and `json.read-integer` (§B.3);
   - `id.model-short` and `id.rev7` (§B.4.1), `dict.weights-hash` (§B.4.2), `id.parse-feature` (§B.4.3) and `id.parse-package-ref` (§B.4.5);
   - `dict.check-tensors`, `dict.check-encoder` and `dict.encode` (§B.6.3);
   - `synth.check` (§B.12.4).

   Each one's input, result and the rules it uses are wherever the appendix defines them.
2. **Vector files** as §B.13 defines them: what makes a file valid, and how a vector's result is matched against its `expected`.

## Interface: `check.py`
- `python3 -I check.py DIR`: every `*.json` file under `DIR`, recursively, is a vector file. A file that breaks §B.13's rules for vector files is reported as invalid. For a valid file, compute every vector's result and match it against `expected` as §B.13 says. Print one line for each invalid file and each mismatch; exit 0 only if every file is valid and every result matches, otherwise exit 1.
- `python3 -I check.py --invalid DIR`: every `*.json` file under `DIR` must be rejected as a vector file, for the reason its name gives. A file's name starts with a reason code followed by `--`. Each file has one defect. The codes:
  - `json`: the bytes aren't JSON as §B.13 requires of a vector file (UTF-8, no byte-order mark, no unpaired surrogate in a string, and otherwise valid JSON);
  - `duplicate-key`: an object holds two members with the same name;
  - `number`: a number other than the integers §B.13 allows;
  - `depth`: a value nested deeper than §B.13 allows;
  - `shape`: the file's keys or the types of its values break §B.13's rules for a vector file;
  - `duplicate-id`: two vectors in the file have the same `id`;
  - `op`: `op` names an operation this program doesn't implement;
  - `input`: a vector's `input` isn't valid input for its operation.

  Print each file that is accepted or rejected for another reason; exit 0 only if every file is rejected for the reason its name gives.
- `python3 -I check.py --compute FILE`: `FILE` is a JSON object `{"op": OP, "inputs": [...]}`. Print a JSON array holding one result per input, in order: the operation's result object, or `{"invalid_input": true}` for an input that isn't valid input for `OP`.

## Steps
1. **Before writing any code**, write your readings, one file per section, under `readings/`: `readings/B.2.md`, `readings/B.3.md`, `readings/B.4.md`, `readings/B.6.md`, `readings/B.12.md` and `readings/B.13.md`. For each rule ID (the `rule:` code spans) these operations use, and each operation above, list every point where the text allows more than one reading of what it computes, accepts or rejects. For each point: quote the words; give the readings; give an input on which they give different results; and say which reading you chose, and why. Be exhaustive: a reading you consider and dismiss still belongs in the list, with why you dismissed it. Don't edit these files once you start writing code; the order is checked from the files' modification times. Readings you notice later go in `readings/later.md`.
2. Write `check.py`.
3. Test it on vector files you write yourself, in §B.13's format, under `my-tests/`, including invalid files under `my-tests/invalid/` named as above.

## Report
Write `REPORT.md` in your working directory, in under 500 words: the files you wrote; every file you read; how many readings you listed for each rule or operation; and anything in the text you could not implement, or had to guess at with no basis in the text.
