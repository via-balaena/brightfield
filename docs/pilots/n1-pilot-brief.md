You are writing an independent implementation of one operation defined in a formats specification, working from the specification's text alone.

Your working directory is `{DIR}`. It holds `appendix-b.md`, an appendix of a specification. Read that file and nothing else: don't open, list or search any other file or directory on this machine, and don't use web search or web fetch. Write only inside `{DIR}`. Use Python 3 and its standard library only.

**Task:** implement the operation `id.model-short`, defined in §B.4.1: its input, its result, and the rules it uses, wherever in the appendix they are defined.

**Step 1, before writing any code:** write `{DIR}/readings.md`. List every point where the text allows more than one reading of what the operation computes. For each point: quote the words; give the readings; give an input on which they give different results; and say which reading you chose, and why. Don't edit this file once you start Step 2. Readings you notice later go in a new file, `{DIR}/readings-later.md`.

**Step 2:** write `{DIR}/model_short.py`. It runs as `python3 -I model_short.py INPUTS.json`, where `INPUTS.json` is a JSON array of operation inputs, each an object as the operation defines its input. It prints to stdout a JSON array holding one result per input, in order, each the operation's result object. For an input that isn't valid input for the operation, it prints `{"invalid_input": true}` in that place.

**Step 3:** test your implementation on inputs you choose, and keep them in `{DIR}/my-inputs.json`.

**Report**, in under 300 words: the files you wrote; every file you read; and each of your readings in one line.
