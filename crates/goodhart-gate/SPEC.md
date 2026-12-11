# goodhart-gate: a gate between an optimizer and its held-out evaluations

**Status:** Draft v0.1 (see §11 changelog)
**Home:** `crates/goodhart-gate/` in the Brightfield repository for now (owner, 2026-12-11). It depends on no Brightfield crate.
**Code:** none yet. This version is the contract. The code and its test vectors come in a later pull request (owner, 2026-12-11).

## 1. What it is for

An agent that changes a model, or a recipe for training one, and keeps the changes that score better is an optimizer aimed at its evaluations. The gate is meant to be the only way such an agent learns how a model scores on the held-out evaluations. That holds only if §9's requirements do. The gate:

- answers each accepted submission with a status and, once decided, the best result rounded to the margin (§5, §6);
- compares against a policy and a baseline that a person fixed before the epoch's first submission (§3, §5.2);
- counts every accepted submission and caps them (§5.4, §5.5);
- holds anomalies for a person (§5.1);
- logs every call, answer and refusal in a hash chain (§8).

The agent's tools return only what §6 lists. People get the full record.

**Two audiences.** The agent's answers are decisions for an optimizer. They are not reports for people. Whether reports must give no verdict or single score is Brightfield's question U3, in Brightfield's `docs/open-questions.md`.

**Sources:**
- **tentzhen's rules for self-modification,** in via-balaena/tentzhen's `docs/olmo.md` (pull request #99). These are rules 1, 2 and 4: the gate exists, and a test holds it, before the capability; it sits where the model cannot write; refused attempts are logged. There they are proposals, `unknown` until a test holds them.
- **An Eval MCP server design** that the owner supplied on 2026-12-11. It is not in this repository.
- **The Ladder mechanism:** Blum and Hardt, "The Ladder: A Reliable Leaderboard for Machine Learning Competitions", arXiv 1502.04585, Figure 1.
- **Thresholdout:** Dwork, Feldman, Hardt, Pitassi, Reingold and Roth, "Generalization in Adaptive Data Analysis and Holdout Reuse", arXiv 1506.02629, Section 4.1.

**What it doesn't do:**
- **It doesn't isolate itself.** Isolation is a deployment requirement (§9) that this crate's code can't check.
- **It doesn't merge anything.** A `promote` makes the trial the new best for the current epoch, and nothing more.
- **It doesn't stop leaks.** Each status still tells the agent something about the held-out data. The gate makes each answer coarse, counts the submissions and caps them. How much the agent can learn within a budget is `unknown`.

## 2. Terms

- **Gate:** the server that answers the agent, together with the operator commands. They share one state and one log.
- **Agent:** any client given the agent tools (§6).
- **Person:** whoever runs the operator commands (§7).
- **Trial:** a change the agent proposes, trained into one checkpoint per seed by a launcher the agent doesn't control.
- **Trial record:** the file the launcher writes for a trial (§4).
- **Suite:** the scorers and checks a policy names, and the held-out data they read. A suite is replaced at each rotation.
- **Epoch:** the span from one rotation to the next. Epoch 1 starts at the first registration.
- **Ticket:** the number an accepted submission gets. Tickets are numbered 1, 2, 3, … over the gate's whole life.
- **Outcome:** what §5.1's steps give a ticket.
  - A ticket is **decided** when its outcome is `promote`, `reject` or `inconclusive`, or when a person has ruled it.
  - It is **held** while its outcome is a hold that no one has ruled.
  - Otherwise it is **undecided**.
  - The agent sees held and undecided tickets as `pending`.
- **Best**, written B: the epoch's best target result so far (§5.2).

## 3. The policy: fixed before the epoch's first submission

A policy is a JSON object with exactly these keys. A policy with any other key, or a value of another form, is refused. `rule:gate.policy-strict`

| Key | Value |
|---|---|
| `target` | `{"name", "direction"}`: one metric. `direction` is `"lower"` or `"higher"`, the better side. |
| `margin` | η, a decimal greater than zero. |
| `guards` | An array of `{"name", "direction", "tolerance"}`, where `tolerance` is a decimal of at least zero. The array may be empty. |
| `seeds` | An integer from 1 to 1000: how many checkpoints a trial has. |
| `budget` | `{"total", "per_day"}`, integers of at least 1. |
| `gain_ceiling` | A decimal greater than `margin`. |
| `protected_paths` | An array of paths (`gate.path`). |
| `scorers` | An array of `{"argv", "metrics"}`. `argv` is a non-empty array of strings, and `metrics` names the metrics that scorer prints. |
| `checks` | An array of `{"name", "argv"}`. |
| `env` | An array of the names of the environment variables passed to every scorer and check. |
| `timeout_seconds` | An integer from 1 to 604800, the longest a scorer or check may run. |

- **One scorer per metric.** Every metric named in `target` or `guards` is printed by exactly one scorer. `rule:gate.policy-metrics`
- **The hash.** A policy's hash is the SHA-256 of its file's bytes, in lowercase hex. `rule:gate.policy-hash`
- **Only a person sets it.** A policy is registered only by the operator commands, and only when an epoch starts (§7). The agent tools take no policy input. `rule:gate.policy-person-only`
- **Decisions use the registered copy.** The gate reads the policy once, when it is registered, and logs its bytes. Every outcome of the epoch is computed from that copy. Before answering any agent call, the gate hashes the policy file again. If the hash differs from the registered one, it answers `{"refused": "unavailable"}`. `rule:gate.policy-unchanged`
- **Each outcome names its policy.** The log entry of every outcome and every ruling records the hash of the policy it was made under. `rule:gate.decision-records-policy`

### 3.1 Decimals

Every score, margin and tolerance is written as a decimal: a JSON string matching `-?(0|[1-9][0-9]{0,11})(\.[0-9]{1,12})?`. A decimal with `-` whose value is zero is refused. `rule:gate.decimal`

The gate computes with decimals exactly, as fractions, never in floating point. Means over seeds are fractions too. Where a mean that isn't a decimal is written, as in the log or the report, it is written `p/q`, in lowest terms. `rule:gate.exact`

With these limits, and `seeds` at most 1000, the comparisons and rounding of §5 can be done in signed 128-bit integers. A test with the largest allowed values will hold this once there is code.

A result B is written with exactly as many digits after the point as `margin` has in the policy. Rounding can take it past `gate.decimal`'s grammar: it can need 13 digits before the point. `rule:gate.result-form`

### 3.2 Matching, JSON and paths

- **Whole strings.** A string matches a pattern in this spec only when the whole string does. `rule:gate.full-match`
- **JSON input.** Every JSON input the gate reads (a policy, a trial record, a scorer's output, a tool's input) is UTF-8 with no byte-order mark. It holds exactly one JSON value, with only JSON whitespace around it, and no object in it has two equal keys. Where this spec asks for an integer, it is written in ASCII digits with no sign, fraction or exponent. An input that breaks this is refused, or for a scorer's output, is a scorer error. `rule:gate.json`
- **Paths.** Every entry of `protected_paths` and `touched_paths` is a relative path:
  - segments are separated by `/`, and none is empty, `.` or `..`;
  - there is no `/` at the start or the end.

  Paths are compared byte for byte. A path P lies under an entry Q when P equals Q, or P starts with Q followed by `/`. So `data` covers `data/x` and not `database/x`. `rule:gate.path`

## 4. Inputs, and who writes them

- **The trial record.** The launcher writes it to `<trials>/<trial_id>.json`, where the gate is started with `<trials>`. The record is a JSON object with exactly these keys:
  - `trial_id`, equal to the ID the agent submitted;
  - `parent_id`, a trial ID or `null`, recorded for people and not checked;
  - `checkpoints`, an array of `{"path", "sha256"}`, one per seed, no two with the same path;
  - `touched_paths`, every repository path the trial's change adds, modifies or deletes, with both names of a renamed file;
  - `data_manifest`, a `{"path", "sha256"}`.

  Each `sha256` is 64 lowercase hex digits.

  The agent supplies only `trial_id`. The gate reads the record once, at submission, logs it, and uses the logged copy from then on. `rule:gate.trial-record`
- **Trial IDs** match `[a-z0-9][a-z0-9-]{0,62}`. `rule:gate.trial-id`
- **Hashes before runs.** Before running a scorer on a checkpoint, or a check on the data manifest, the gate hashes the file. If its SHA-256 differs from the record's, or the file can't be read, the gate doesn't run it, and the ticket is held (`hash-mismatch`). A file changed between the hash and the run isn't caught. `rule:gate.hash-before-run`
- **Scorers.** The gate runs each scorer once per checkpoint. The checkpoint's path is appended to its `argv`, and it gets only the environment variables `env` names. It prints exactly one JSON object to standard output, whose keys are exactly its `metrics` and whose values are decimals, and exits with status 0. What it writes to standard error is logged and otherwise ignored. Anything else, or running past `timeout_seconds`, is a scorer error. `rule:gate.scorer-io`
- **Checks.** The gate runs each check once per trial, with the data manifest's path appended to its `argv` and the same environment. Exit status 0 means pass and 1 means fail. Any other status, a signal, or running past `timeout_seconds` is a check error. The gate stops a scorer or check that runs past `timeout_seconds`. `rule:gate.check-io`

A policy is meant to include a decontamination check against the held-out data among its `checks`. The gate treats it like any other check.

## 5. The decision

### 5.1 Steps

Let k be `seeds`, η be `margin` and B be the best (§5.2).

- **Refusals.** A submission that any of these applies to gets no ticket and uses no budget. The answer is the first that applies. `rule:gate.refusals`
  1. The gate is paused, or no epoch has been registered, or `gate.policy-unchanged` refuses: `{"refused": "unavailable"}`.
  2. The input breaks `gate.json`, or isn't `{"trial_id": <string>}`: `{"refused": "input"}`.
  3. The trial ID breaks `gate.trial-id`, has no trial record, or was accepted before in this epoch. Or the record breaks `gate.trial-record` or `gate.path`. Or its `checkpoints` doesn't have exactly k entries. Each of these: `{"refused": "trial"}`.
  4. The budget refuses it (§5.4): `{"refused": "budget"}`.
- **Run everything.** For an accepted submission, the gate runs every check and every scorer it can, even when an earlier one has settled the outcome. The log then holds every result. `rule:gate.run-all`
- **Means.** For each metric, its mean is the mean of its k values.
- **The first matching outcome.** A ticket's outcome is the first of these that applies. `rule:gate.steps`
  1. **Hold** (`protected-path`): a path in `touched_paths` lies under an entry of `protected_paths` (`gate.path`).
  2. **Hold** (`hash-mismatch`): `gate.hash-before-run`.
  3. **Hold** (`check-error`, then `scorer-error`): a check error, then a scorer error.
  4. **Reject:** a check failed.
  5. **Reject:** some guard's mean is worse than its baseline value by more than its tolerance.
  6. **Reject:** the target's mean isn't better than B by more than η.
  7. **Hold** (`gain-ceiling`): the target's mean is better than B by more than `gain_ceiling`.
  8. **Inconclusive:** some seed's target value isn't better than B by more than η.
  9. **Promote:** none of the above applies. B becomes the target's mean, rounded (§5.2).
- **Better.** For direction `lower`, x is better than y by more than d when x < y − d. For direction `higher`, it is when x > y + d. `rule:gate.better`
- **Worse.** For direction `lower`, x is worse than y by more than d when x > y + d. For direction `higher`, it is when x < y − d. `rule:gate.worse`
- **A person rules a hold.** A person rules a held ticket `promote` or `reject` (§7).
  - Ruling `promote` is refused unless, against the current B:
    - every check passed;
    - no check or scorer erred;
    - no guard's mean is worse than its baseline by more than its tolerance;
    - the target's mean, and every seed's target value, are better than B by more than η.
  - A ruled `promote` sets B to the target's mean, rounded.

  `rule:gate.held`

### 5.2 The best and the baselines

- **Each epoch starts with a baseline.** A person names k baseline checkpoints. The gate scores them with the policy's scorers.
  - B starts as the target's baseline mean, rounded.
  - Each guard's baseline value is its baseline mean, not rounded.

  `rule:gate.baseline`
- **What changes them.** B changes only on a promote. Guard baselines don't change within an epoch. So every promoted trial's guards are within their tolerances of the baseline, however many promotes came before. `rule:gate.guards-fixed`
- **Rounding.** To round x is to take the multiple of η nearest to x. A tie goes to the worse side: the larger for direction `lower`, the smaller for `higher`. `rule:gate.round`

### 5.3 Order

- Tickets get their outcomes strictly in ticket order. A held ticket keeps every later ticket undecided until a person rules it. `rule:gate.ticket-order`
- **State comes from the log.** The gate keeps no state that its log doesn't hold. After a restart it rebuilds its state from the log, and reruns the checks and scorers of any undecided ticket. `rule:gate.state-from-log`

### 5.4 Budget

An epoch accepts at most `total` submissions. A UTC day, by the gate's clock when the call arrives, accepts at most `per_day` submissions across all epochs, under the `per_day` of the policy in force at the call. A submission that would exceed either limit is refused (`gate.refusals`). `rule:gate.budget`

- `total_left` is `total` minus the epoch's accepted submissions.
- `today_left` is the smaller of `total_left` and (`per_day` minus the day's accepted submissions), and never less than 0.

### 5.5 Counting

Ticket n of an epoch carries two counts in the person's record. `rule:gate.count`
- How many of the epoch's tickets are numbered n or less.
- How many of those are numbered after the epoch's last promoted ticket numbered below n. With no promote below n, it counts from the epoch's start. A ruled promote counts as a promote.

## 6. The agent's tools

The agent gets these four MCP tools, with exactly these names, descriptions, inputs and outputs. The gate offers no other MCP feature: no resources, prompts, instructions, sampling, logging or progress notifications. Each output below is the JSON object a tool returns, and it carries no key that this section doesn't list. How that object is carried in an MCP tool result is GQ11. `rule:gate.agent-surface`

| Tool | Input | Output |
|---|---|---|
| `submit_trial` | `{"trial_id"}` | `{"ticket"}`, or a refusal of `gate.refusals` |
| `get_decision` | `{"ticket"}`, an integer | `{"ticket", "status", "best"}`, where `status` is `pending`, `promote`, `reject` or `inconclusive`, and `best` is B as it stood right after this ticket was decided. `best` is left out while `pending`. An unknown ticket gives `{"refused": "ticket"}`. |
| `get_budget` | `{}` | `{"total_left", "today_left"}` (§5.4) |
| `get_history` | `{}` | `{"tickets": [...]}`: one `{"ticket", "epoch", "trial_id", "status", "best"}` per ticket, in ticket order, with `best` as in `get_decision` |

The answers to the last three tools:
- A malformed input gets `{"refused": "input"}`.
- Any of them may answer `{"refused": "unavailable"}` when no epoch has been registered, or when `gate.policy-unchanged` refuses. Pausing doesn't affect them.

Each description is exactly this text, and input schemas carry no descriptions. None names a suite, a metric, a dataset or a file format. `rule:gate.descriptions`
- `submit_trial`: "Submit a trained trial for evaluation on held-out data. Returns a ticket, or a refusal. Each accepted submission uses one evaluation from your budget."
- `get_decision`: "The decision on a ticket: pending, promote, reject or inconclusive. Once a ticket is decided, it also gives the best result as it stood after that decision, rounded."
- `get_budget`: "How many evaluations you have left, in total and today (UTC)."
- `get_history`: "Every ticket so far, in order, with its decision."

**What a status doesn't say.** No tool reports which check or scorer decided a ticket, which of steps 4–6 rejected it, or that it was held. But `inconclusive` and `promote` each come from one step, so each tells the agent that every check passed and every guard held (GQ7). `rule:gate.reasons-private`

## 7. The person's commands

The operator commands are not agent tools. They write to the same log as the server.

- **`register`** takes a policy and k baseline checkpoints. It starts epoch 1 (§5.2). It is refused once an epoch exists.
- **`rotate`** takes a policy and k baseline checkpoints scored on the new suite's data, and starts the next epoch. It is refused while any ticket is undecided or held. The previous epoch's B and guard baselines don't carry over. `rule:gate.rotate`
- **`pause`** and **`resume`.** While the gate is paused, `submit_trial` answers `{"refused": "unavailable"}`. `rule:gate.pause`
- **`rule`** rules a held ticket `promote` or `reject` (`gate.held`).
- **`rescore`** reruns the checks and scorers of a ticket held for `hash-mismatch`, `check-error` or `scorer-error`, and gives it an outcome again. `rule:gate.rescore`
- **`report`** shows:
  - every value from every seed, every run's output, and every outcome, hold and ruling;
  - the counts of `gate.count`;
  - the policy hashes;
  - the log's head (§8).
- **`verify-log`** checks the log (§8).
- **A refused command** changes nothing but the log, says why, and exits with a nonzero status. `rule:gate.operator-refusal`

## 8. The log

- **Entries.** The log is JSON Lines in UTF-8, one entry per line, each ending in `\n`. Each entry is an object with these keys:
  - `seq`: 0, 1, 2, …
  - `prev`: the SHA-256, in lowercase hex, of the previous line's bytes without its `\n`, or 64 zeros for `seq` 0;
  - `time`: RFC 3339, in UTC;
  - `kind`: one of `register`, `rotate`, `pause`, `resume`, `call`, `run`, `outcome`, `ruling`, `rescore`, `refusal` or `restart`;
  - `body`.

  Each kind's body is fixed with the code. Hashes are over the bytes as written, so two implementations may write different bytes, and different heads, for the same events. `rule:gate.log-entry`
- **Append only.** The gate only appends lines. It never rewrites or removes one. `rule:gate.log-append`
- **What is logged.** The log records:
  - every agent call, with the exact answer sent;
  - every refusal;
  - every check and scorer run, with its output;
  - every outcome and ruling;
  - every operator command.

  `rule:gate.log-everything`
- **No secret values.** Before logging a scorer's or check's output, the gate replaces every occurrence of the value of each variable `env` names with `<env:NAME>`. The gate writes no such value anywhere else. A value a scorer prints in another form, such as encoded, isn't caught. `rule:gate.log-redact`
- **Checking it.** `verify-log` recomputes every `seq` and `prev`, and reports the first entry where either doesn't match, or a last line with no `\n`.
  - It catches a changed, removed or moved line only if the lines after it were left as they were.
  - Anyone who can write the log can rewrite it from any line to the end, recomputing `prev`, and it passes. Only a head recorded elsewhere catches that (GQ5).
  - The head is the hash of the last line, together with its `seq`.

  `rule:gate.log-verify`

## 9. Deployment requirements

This crate's code can't check these. Escape tests run from inside the agent's sandbox could, and none has been written. tentzhen's `docs/olmo.md` plans such tests for its model's partition ("Containment").

- **D1. Its own place.** The gate runs as its own operating-system user, in its own container or machine, outside the agent's sandbox.
- **D2. Nothing reachable from the sandbox.** Nothing in the agent's sandbox can read or write the policy, the suites' data, the scorers, the checks or the log.
- **D3. The tools are the only way in.** The agent reaches the gate only through the tools of §6.
  - The MCP specification, version 2026-07-28, says: "In the **stdio** transport, the client launches the MCP server as a subprocess".
  - In its Streamable HTTP transport, "the server operates as an independent process".
  - Which transport to use is GQ1.
- **D4. No other path carries held-out results to the agent.** A store of trial results that the agent can read, such as an experiment database, holds only what §6 gives the agent.
- **D5. Trial files.** The launcher writes the trial records. Neither the agent nor a trial's code can write to `<trials>`, or to a checkpoint or data manifest once a record names it.
- **D6. Secrets only from environment variables.**
- **D7. A trial's code is held to the same limits as the agent.** A training run that the launcher starts from the agent's change is under D2, D4 and D5. It doesn't write the data manifest; the launcher's data pipeline does.

## 10. Open questions

Each entry says what settles it and when. These questions are the gate's own and live here, not in Brightfield's `docs/open-questions.md`.

- **GQ1. Transport.** Streamable HTTP; stdio through a bridge that starts the server outside the sandbox (D3); or another transport.
  - Settled by: the owner.
  - When: before the code pull request.
- **GQ2. Budgets per lineage.** The supplied design also caps evaluations per trial lineage. An agent can start a new lineage, which may make such a cap empty. Version 0.1 caps per epoch and per day only.
  - Settled by: the owner.
  - When: before an agent first uses the gate.
- **GQ3. More than one target.** Version 0.1 has exactly one target. Other metrics can be guards.
  - Settled by: the owner, when a suite needs a second target.
- **GQ4. Thresholdout.** The owner chose Ladder-style decisions on 2026-12-11. Thresholdout answers from the training set unless that answer differs from the holdout's by more than a noisy threshold, and then gives the holdout's answer with Laplace noise added (arXiv 1506.02629, Section 4.1). It would need its own rules and vectors.
  - Settled by: the owner.
  - When: after the code pull request.
- **GQ5. The log's head.** Where the head is recorded outside the gate, so that a rewritten or shortened log is caught (`gate.log-verify`).
  - Settled by: the owner.
  - When: before an agent first uses the gate.
- **GQ6. Timing.** A held ticket stays `pending` longer than others. Whether the agent can tell holds apart by timing is `unknown`.
  - Settled by: a measurement of answer times with and without holds.
  - When: after the code pull request.
- **GQ7. Probing a check.** An agent can probe a check, such as decontamination, by submitting trials built to pass or fail it, at one evaluation each. An `inconclusive` or `promote` tells it every check passed (`gate.reasons-private`). What a budget lets it learn this way is `unknown`. Whether the agent should see `inconclusive` at all, rather than `reject`, is the owner's.
  - Settled by: the owner, then an experiment with an agent built to probe.
  - When: before an agent first uses the gate.
- **GQ8. Vectors from two implementations?** Brightfield counts a vector only when two independent implementations agree (decision 2 in Brightfield's `CLAUDE.md`). Whether the gate's vectors need the same.
  - Settled by: the owner.
  - When: before the code pull request.
- **GQ9. A jump with no matching change.** The supplied design holds a big jump on the evaluations that comes with no matching drop in validation loss. Version 0.1 holds on `gain_ceiling` only.
  - Settled by: the owner, on a rule a vector can pin.
  - When: before an agent first uses the gate.
- **GQ10. Sealed suites.** The supplied design keeps a final set that is scored once, at release. A draft of this version had a sealed-suite command whose inputs, outputs and errors were unspecified (review of pull request #8), so this version leaves it out.
  - Settled by: the owner, on a command with defined inputs, outputs and errors.
  - When: before a release is scored.
- **GQ11. The MCP result.** How a tool's output object is carried in an MCP tool result, and that no other content goes with it (`gate.agent-surface`).
  - Settled by: reading the specification's tools page.
  - When: in the code pull request.

## 11. Changelog

**v0.1**
- First draft. It covers:
  - the policy, fixed by hash, per epoch;
  - exact decimals, whole-string matching, JSON input and paths;
  - trial records with file hashes, scorers and checks with a timeout;
  - the outcome: Ladder-style, with seeds, guards and holds;
  - budgets and counts;
  - state rebuilt from the log;
  - the agent's four MCP tools and their descriptions;
  - the person's commands;
  - the hash-chained log, with secret values replaced;
  - the deployment requirements;
  - the open questions.
- Every rule is waiting for vectors. They come with the code (owner, 2026-12-11).
