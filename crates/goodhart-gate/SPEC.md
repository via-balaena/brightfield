# goodhart-gate: the one channel between an optimizer and its evaluations

**Status:** Draft v0.1 (see §11 changelog)
**Home:** `crates/goodhart-gate/` in the Brightfield repository, until it moves to a repository of its own (owner, 2026-12-11). It depends on no Brightfield crate.
**Code:** none yet. This version is the contract. The code and its test vectors come in a later pull request (owner, 2026-12-11).

## 1. What it is for

An agent that changes a model, or a recipe for training one, and keeps the changes that score better is an optimizer aimed at its evaluations. The gate is the only way such an agent learns how a model scores. It:

- answers each submission with a decision and a coarse result, never a score (§5, §6);
- compares against a policy and a baseline that a person fixed before the first submission (§3, §5.2);
- counts every submission and caps them (§5.4, §5.5);
- holds anomalies for a person (§5.1);
- logs every call, answer and refusal in a hash chain (§8).

People get the full record. Nothing in it reaches the agent.

**Two audiences.** The agent's answers are decisions for an optimizer. They are not reports for people. Brightfield's own question about reports, whether they must give no verdict or single score, is U3 in its `docs/open-questions.md`.

**Sources:**
- The rules for self-modification in via-balaena/tentzhen's `docs/olmo.md` (pull request #99): the gate exists before the capability, sits where the model cannot write, and logs refused attempts.
- An Eval MCP server design that the owner supplied on 2026-12-11.
- The Ladder mechanism: Blum and Hardt, "The Ladder: A Reliable Leaderboard for Machine Learning Competitions", arXiv 1502.04585, Figure 1.
- Thresholdout: Dwork, Feldman, Hardt, Pitassi, Reingold and Roth, "Generalization in Adaptive Data Analysis and Holdout Reuse", arXiv 1506.02629, Section 4.1.

**What it doesn't do:**
- **It doesn't isolate itself.** Isolation is a deployment requirement (§9) that this crate's code can't check.
- **It doesn't merge anything.** A `promote` makes the trial the new best for the current epoch, and nothing more.
- **It doesn't stop leaks.** Each decision still tells the agent something about the held-out data. The gate makes each decision coarse, counts them and caps them. How much the agent can learn within a budget is `unknown`.

## 2. Terms

- **Agent:** any client given the agent tools (§6).
- **Person:** whoever runs the operator commands (§7).
- **Trial:** a change the agent proposes, trained into one checkpoint per seed by a launcher the agent doesn't control.
- **Trial record:** the file the launcher writes for a trial (§4).
- **Suite:** the scorers and checks a policy names, and the held-out data they read.
  - A **working suite** answers the agent's submissions and is replaced at each rotation.
  - A **sealed suite** is scored only from the operator commands, once (§7).
- **Epoch:** the span from one rotation to the next. Epoch 1 starts at the first registration.
- **Ticket:** the number an accepted submission gets. Tickets are numbered 1, 2, 3, … over the gate's whole life.
- **Best**, written B: the current best target result of the epoch (§5.2).

## 3. The policy: fixed before the first submission

A policy is a JSON object with exactly these keys. A policy with any other key, or a value of another form, is refused. `rule:gate.policy-strict`

| Key | Value |
|---|---|
| `target` | `{"name", "direction"}`: one metric. `direction` is `"lower"` or `"higher"`, the better side. |
| `margin` | η, a decimal greater than zero. |
| `guards` | An array of `{"name", "direction", "tolerance"}`, where `tolerance` is a decimal of at least zero. The array may be empty. |
| `seeds` | An integer from 1 to 1000: how many checkpoints a trial has. |
| `budget` | `{"total", "per_day"}`, integers of at least 1. |
| `gain_ceiling` | A decimal greater than `margin`. |
| `protected_paths` | An array of path prefixes. |
| `scorers` | An array of `{"argv", "metrics"}`. `argv` is a non-empty array of strings, and `metrics` names the metrics that scorer prints. |
| `checks` | An array of `{"name", "argv"}`. |
| `sealed` | An array of `{"id", "scorers"}`, the sealed suites. Their `scorers` have the same form as the top-level `scorers`. |
| `env` | An array of the names of the environment variables passed to scorers and checks. |

- **One scorer per metric.** Every metric named in `target` or `guards` is printed by exactly one scorer. `rule:gate.policy-metrics`
- **The hash.** A policy's hash is the SHA-256 of its file's bytes, in lowercase hex. `rule:gate.policy-hash`
- **Only a person sets it.** A policy is registered only by the operator commands, and only when an epoch starts (§7). The agent tools take no policy input. `rule:gate.policy-person-only`
- **It can't change unseen.** Before answering any agent call, the server hashes the policy file again. If the hash differs from the one registered for the epoch, it answers `{"refused": "unavailable"}` and logs the refusal. `rule:gate.policy-unchanged`
- **Each decision names its policy.** Every decision's log entry records the hash of the policy it was made under. `rule:gate.decision-records-policy`

### 3.1 Decimals

Every score, margin, tolerance and result is written as a decimal: a JSON string matching `-?(0|[1-9][0-9]{0,11})(\.[0-9]{1,12})?`. A decimal whose value is zero is written without `-`. `rule:gate.decimal`

The gate computes with decimals exactly, as fractions, never in floating point. Means over seeds are fractions too. `rule:gate.exact`

With these limits, and `seeds` at most 1000, the comparisons and rounding of §5 can be done in signed 128-bit integers. A test with the largest allowed values will hold this once there is code.

A result B is written with exactly as many digits after the point as `margin` has in the policy. It may need one more digit before the point than the grammar allows. `rule:gate.result-form`

## 4. Inputs, and who writes them

- **The trial record.** The launcher writes it to `<trials>/<trial_id>.json`, where the server is started with `<trials>`. The record is a JSON object with exactly these keys:
  - `trial_id`;
  - `parent_id`, a trial ID or `null`;
  - `checkpoints`, an array of paths, one per seed;
  - `touched_paths`, the repository paths the trial's change modifies;
  - `data_manifest`, a path.

  The agent supplies only `trial_id`. `rule:gate.trial-record`
- **Trial IDs** match `[a-z0-9][a-z0-9-]{0,62}`. `rule:gate.trial-id`
- **Scorers.** The gate runs each scorer once per checkpoint, with the checkpoint's path appended to its `argv` and only the environment variables `env` names. The scorer prints one JSON object, whose keys are exactly its `metrics` and whose values are decimals, and exits with status 0. Anything else is a scorer error. `rule:gate.scorer-io`
- **Checks.** The gate runs each check once per trial, with the trial's `data_manifest` appended to its `argv` and the same environment. Exit status 0 means pass and 1 means fail. Any other status, or a signal, is a check error. `rule:gate.check-io`

A decontamination check against the held-out data is one of the policy's `checks`. No agent tool reports its result (§6).

## 5. The decision

### 5.1 Steps

Let k be `seeds`, η be `margin` and B be the best (§5.2).

- **Before a ticket.** Each of these refusals gives no ticket and uses no budget, and each is logged:
  - a trial ID that breaks `gate.trial-id`, has no trial record, or was accepted before in this epoch;
  - a trial record that breaks `gate.trial-record`;
  - a record whose `checkpoints` doesn't have exactly k entries;
  - a submission that the budget refuses (§5.4).

  `rule:gate.refusals`
- **Run everything.** For an accepted submission, the gate runs every check and every scorer, even when an earlier one has decided the outcome, so that the person's record is complete.
- **Means.** For each metric, its mean is the mean of its k values.
- **The first matching outcome.** The decision is the first of these that applies. `rule:gate.steps`
  1. **Held** (`protected-path`): a path in `touched_paths` lies under an entry of `protected_paths`. A path P lies under an entry Q when P equals Q, or P starts with Q followed by `/`, so `data` covers `data/x` and not `database/x`.
  2. **Held** (`check-error`, then `scorer-error`): a check error, then a scorer error.
  3. **Reject:** a check failed.
  4. **Reject:** some guard's mean is worse than its baseline value by more than its tolerance.
  5. **Reject:** the target's mean isn't better than B by more than η.
  6. **Inconclusive:** some seed's target value isn't better than B by more than η.
  7. **Held** (`gain-ceiling`): the target's mean is better than B by more than `gain_ceiling`.
  8. **Promote:** none of the above applies. B becomes the target's mean rounded (§5.2).
- **Better.** For direction `lower`, x is better than y by more than d when x < y − d. For direction `higher`, it is when x > y + d. `rule:gate.better`
- **Worse.** For direction `lower`, x is worse than y by more than d when x > y + d. For direction `higher`, it is when x < y − d. `rule:gate.worse`
- **A held ticket waits for a person.** The agent sees it as `pending`. A person rules it `promote` or `reject` (§7). Ruling `promote` is refused unless the target's mean exists and is better than the current B by more than η. When it is allowed, B becomes that mean rounded. `rule:gate.held`

### 5.2 The best and the baselines

- **Each epoch starts with a baseline.** A person names k baseline checkpoints. The gate scores them with the policy's scorers:
  - B starts as the target's baseline mean, rounded.
  - Each guard's baseline value is its baseline mean, not rounded.

  `rule:gate.baseline`
- **What changes them.** B changes only on a promote. Guard baselines don't change within an epoch, so guard regressions are measured against the baseline, not against B's trial, and they can't accumulate from one promote to the next. `rule:gate.guards-fixed`
- **Rounding.** To round x is to take the multiple of η nearest to x. A tie goes to the worse side: the larger for direction `lower`, the smaller for `higher`. `rule:gate.round`

### 5.3 Order

Tickets are decided strictly in ticket order. A held ticket blocks every later ticket, which stays `pending`, until a person rules it. `rule:gate.ticket-order`

### 5.4 Budget

An epoch accepts at most `total` submissions. A UTC day, by the server's clock when the call arrives, accepts at most `per_day`, whatever the epoch. A submission that would exceed either limit is refused with `{"refused": "budget"}`. `rule:gate.budget`

### 5.5 Counting

Every decision in the person's record carries two counts. `rule:gate.count`
- The number of the epoch's tickets up to and including this one.
- The number since the epoch's last promote, including this one. With no promote yet, it counts from the epoch's start.

## 6. The agent's tools

The agent gets exactly these four tools, with these names, descriptions, inputs and outputs. No answer carries a key that this section doesn't list. Any tool may answer `{"refused": "unavailable"}` (`gate.policy-unchanged`). `rule:gate.agent-surface`

| Tool | Input | Output |
|---|---|---|
| `submit_trial` | `{"trial_id"}` | `{"ticket"}`, or `{"refused": "trial"}` for the first three refusals of `gate.refusals`, or `{"refused": "budget"}` |
| `get_decision` | `{"ticket"}` | `{"ticket", "status", "best"}`, where `status` is `pending`, `promote`, `reject` or `inconclusive`, and `best` is B after this ticket's decision. `best` is left out while `pending`. An unknown ticket gives `{"refused": "ticket"}`. |
| `get_budget` | `{}` | `{"total_left", "today_left"}` |
| `get_history` | `{}` | `{"tickets": [...]}`: one `{"ticket", "epoch", "trial_id", "status", "best"}` per ticket, in ticket order, with `best` as in `get_decision` |

Each description is exactly this text. None names a suite, a metric, a dataset or a file format. `rule:gate.descriptions`
- `submit_trial`: "Submit a trained trial for evaluation on held-out data. Returns a ticket, or a refusal. Each accepted submission uses one evaluation from your budget."
- `get_decision`: "The decision on a ticket: pending, promote, reject or inconclusive. Once a ticket is decided, it also gives the current best result, rounded."
- `get_budget`: "How many evaluations you have left, in total and today (UTC)."
- `get_history`: "Every ticket so far, in order, with its decision."

**A failed check is a plain reject.** No tool reports which check, scorer or step decided a ticket, or why it was held. `rule:gate.reasons-private`

## 7. The person's commands

The operator commands are a separate program. None of them is an agent tool.

- **`register`** takes a policy and k baseline checkpoints. It starts epoch 1 (§5.2).
- **`rotate`** takes a policy and k baseline checkpoints scored on the new working suite's data, and starts the next epoch. It is refused while any ticket is undecided or held. The previous epoch's B and guard baselines don't carry over. `rule:gate.rotate`
- **`rule`** rules a held ticket `promote` or `reject` (`gate.held`).
- **`rescore`** reruns the checks and scorers of a ticket held for `check-error` or `scorer-error`, and decides it again.
- **`seal-score`** scores checkpoints on a sealed suite. Each sealed suite `id` is scored at most once over the gate's life. A second attempt is refused and logged. `rule:gate.sealed-once`
- **`report`** shows everything:
  - every value from every seed;
  - check results;
  - holds and their reasons;
  - the counts of `gate.count`;
  - the policy hashes;
  - the log's head (§8).
- **`verify-log`** checks the log (§8).

## 8. The log

- **Entries.** The log is JSON Lines in UTF-8, one entry per line, each ending in `\n`. Each entry is an object with these keys:
  - `seq`: 0, 1, 2, …
  - `prev`: the SHA-256, in lowercase hex, of the previous line's bytes without its `\n`, or 64 zeros for `seq` 0;
  - `time`: RFC 3339, in UTC;
  - `kind`;
  - `body`.

  `rule:gate.log-entry`
- **Append only.** The server only appends lines. It never rewrites or removes one. `rule:gate.log-append`
- **What is logged.** The log records:
  - every agent call, with the exact answer sent;
  - every refusal;
  - every check and scorer run, with its output;
  - every decision;
  - every operator command.

  The value of an environment variable is never logged. `rule:gate.log-everything`
- **Checking it.** `verify-log` recomputes every `seq` and `prev`, and reports the first entry where either doesn't match. An edited, dropped or moved line is caught at the line that follows it. An edit to the last line, or removed lines at the end, are caught only by comparing with a head recorded elsewhere. The head is the hash of the last line, together with its `seq`. `rule:gate.log-verify`

## 9. Deployment requirements

This crate's code can't check these. Escape tests run from inside the agent's sandbox could. None has been written. Such tests are what tentzhen's `docs/olmo.md` plans for its model's partition ("Containment").

- **D1. Its own place.** The gate runs as its own operating-system user, in its own container or machine, outside the agent's sandbox.
- **D2. Nothing readable from the sandbox.** Nothing in the agent's sandbox can read the policy, the suites' data, the scorers, the checks or the log.
- **D3. The tools are the only way in.** The agent reaches the gate only through the tools of §6.
  - The MCP specification, version 2026-07-28, says: "In the **stdio** transport, the client launches the MCP server as a subprocess". A stdio server that the agent's client starts inside the sandbox therefore runs inside it.
  - In its Streamable HTTP transport, "the server operates as an independent process".
  - Which transport crosses the boundary is GQ1.
- **D4. No other path carries scores to the agent.** A store of trial results that the agent can read, such as an experiment database, holds the tickets, decisions and results of §6 and nothing else.
- **D5. The launcher writes the trial records.** The agent can't write to `<trials>`.
- **D6. Secrets only from environment variables.** Secrets come only from environment variables, which are passed only to the scorers and checks that `env` names.

## 10. Open questions

- **GQ1. Transport.** Streamable HTTP, or stdio through a bridge that starts the server outside the sandbox (D3). The owner decides before the code pull request.
- **GQ2. Budgets per lineage.** The supplied design also caps evaluations per trial lineage. An agent can start a new lineage, which may make such a cap empty. Version 0.1 caps per epoch and per day only.
- **GQ3. More than one target.** Version 0.1 has exactly one target. Other metrics can be guards.
- **GQ4. Thresholdout.** The owner chose Ladder-style decisions on 2026-12-11. Thresholdout answers with noise drawn from a secret source, and needs its own rules and vectors. Whether a suite may choose it is `unknown`.
- **GQ5. The log's head.** Where a head is recorded outside the gate, so that removed lines at the end are caught (`gate.log-verify`), is `unknown`.
- **GQ6. Timing.** A held ticket stays `pending` longer than others. Whether the agent can tell holds apart by timing is `unknown`.
- **GQ7. Probing a check.** An agent can still probe a check, such as decontamination, by submitting trials built to pass or fail it, at one evaluation each. What a budget lets it learn this way is `unknown`.
- **GQ8. Vectors from two implementations?** Brightfield counts a vector only when two independent implementations agree (its decision 2). Whether the gate's vectors need the same is the owner's to decide.
- **GQ9. A jump with no matching change.** The supplied design holds "a big eval jump with no matching drop in validation loss". Version 0.1 holds on `gain_ceiling` only. Whether to add that rule, and how to state it, is open.
- **GQ10. Timeouts.** A timeout for scorers and checks isn't set.

## 11. Changelog

**v0.1**
- First draft. It covers:
  - the policy, fixed by hash, per epoch;
  - exact decimals;
  - trial records, scorers and checks;
  - the decision: Ladder-style, with seeds, guards and holds;
  - budgets and counts;
  - the agent's four tools and their descriptions;
  - the person's commands;
  - the hash-chained log;
  - the deployment requirements;
  - the open questions.
- Every rule is waiting for vectors. They come with the code (owner, 2026-12-11).
