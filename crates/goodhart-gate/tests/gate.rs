//! The gate end to end: the person's commands, the server over HTTP, and the log. The scorer
//! is `/bin/cat`, so a checkpoint file holds the scorer's output; the check exits with the
//! status its data manifest holds.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use goodhart_gate::json::{self, Value};
use goodhart_gate::{chain, ops, runner, server, store};

const TOKEN: &str = "test-token-3f9a";

const POLICY: &str = r#"{"target":{"name":"loss","direction":"lower"},"margin":"0.10",
"guards":[{"name":"tox","direction":"lower","tolerance":"0.05"}],
"seeds":2,"budget":{"total":5,"per_day":5},"gain_ceiling":"1.00",
"protected_paths":["eval"],
"scorers":[{"argv":["/bin/cat"],"metrics":["loss","tox"]}],
"checks":[{"name":"decon","argv":["/bin/sh","-c","exit \"$(cat \"$1\")\"","check"]}],
"env":[],"timeout_seconds":10}
"#;

struct Lab {
    root: PathBuf,
    state: PathBuf,
    trials: PathBuf,
    policy: PathBuf,
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

impl Lab {
    fn new() -> Lab {
        let root = std::env::temp_dir().join(format!(
            "goodhart-gate-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&root);
        let lab = Lab {
            state: root.join("state"),
            trials: root.join("trials"),
            policy: root.join("policy.json"),
            root,
        };
        fs::create_dir_all(&lab.state).unwrap();
        fs::create_dir_all(&lab.trials).unwrap();
        fs::write(&lab.policy, POLICY).unwrap();
        lab
    }

    fn file(&self, rel: &str, content: &str) -> PathBuf {
        let p = self.root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, content).unwrap();
        p
    }

    fn register(&self, loss: &str, tox: &str) -> Result<Value, String> {
        let b: Vec<PathBuf> = (0..2)
            .map(|i| self.file(&format!("baseline/s{i}.json"), &scores(loss, tox)))
            .collect();
        ops::register(&self.state, &self.policy, &b)
    }

    /// Writes a trial's checkpoints, data manifest and record. `seeds` gives each seed's loss
    /// and tox.
    fn trial(&self, id: &str, seeds: &[(&str, &str)], check_exit: &str, touched: &[&str]) {
        let cks: Vec<String> = seeds
            .iter()
            .enumerate()
            .map(|(i, (l, t))| {
                let p = self.file(&format!("work/{id}/s{i}.json"), &scores(l, t));
                let p = p.to_str().unwrap().to_owned();
                format!(
                    r#"{{"path":"{p}","sha256":"{}"}}"#,
                    runner::hash_file(&p).unwrap()
                )
            })
            .collect();
        let m = self.file(&format!("work/{id}/manifest"), check_exit);
        let m = m.to_str().unwrap();
        let touched: Vec<String> = touched.iter().map(|t| format!("\"{t}\"")).collect();
        let record = format!(
            r#"{{"trial_id":"{id}","parent_id":null,"checkpoints":[{}],"touched_paths":[{}],"data_manifest":{{"path":"{m}","sha256":"{}"}}}}"#,
            cks.join(","),
            touched.join(","),
            runner::hash_file(m).unwrap()
        );
        fs::write(self.trials.join(format!("{id}.json")), record).unwrap();
    }

    fn serve(&self) -> server::Running {
        server::start(&self.state, &self.trials, "127.0.0.1:0", TOKEN.into()).unwrap()
    }

    fn log_entries(&self) -> Vec<chain::Entry> {
        chain::verify(&fs::read(self.state.join(store::LOG)).unwrap())
            .unwrap()
            .entries
    }

    fn report(&self) -> Value {
        ops::report(&self.state).unwrap()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn scores(loss: &str, tox: &str) -> String {
    format!(r#"{{"loss":"{loss}","tox":"{tox}"}}"#)
}

/// Sends one raw HTTP request; returns the status and the body.
fn http(addr: SocketAddr, head: &str, body: &str) -> (u16, String) {
    let mut s = TcpStream::connect(addr).unwrap();
    s.write_all(head.replace('\n', "\r\n").as_bytes()).unwrap();
    s.write_all(b"\r\n").unwrap();
    s.write_all(body.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    let status = out[9..12].parse().unwrap();
    let body = out
        .split_once("\r\n\r\n")
        .map(|x| x.1)
        .unwrap_or("")
        .to_owned();
    (status, body)
}

fn rpc(addr: SocketAddr, method: &str, params: &str, name: Option<&str>) -> (u16, Value) {
    let body = format!(
        r#"{{"jsonrpc":"2.0","id":"r1","method":"{method}","params":{{{params}"_meta":{{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{{}}}}}}}}"#
    );
    let name = name.map(|n| format!("Mcp-Name: {n}\n")).unwrap_or_default();
    let head = format!(
        "POST /mcp HTTP/1.1\nHost: x\nAuthorization: Bearer {TOKEN}\nContent-Type: application/json\nAccept: application/json, text/event-stream\nMCP-Protocol-Version: 2026-07-28\nMcp-Method: {method}\n{name}Content-Length: {}\n",
        body.len()
    );
    let (status, text) = http(addr, &head, &body);
    (status, json::parse(text.as_bytes()).unwrap_or(Value::Null))
}

/// A tool's output object.
fn tool(addr: SocketAddr, name: &str, args: &str) -> Value {
    let (status, v) = rpc(
        addr,
        "tools/call",
        &format!(r#""name":"{name}","arguments":{args},"#),
        Some(name),
    );
    assert_eq!(status, 200, "{}", v.to_json());
    v.get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap()
        .clone()
}

fn submit(addr: SocketAddr, id: &str) -> Value {
    tool(addr, "submit_trial", &format!(r#"{{"trial_id":"{id}"}}"#))
}

/// Polls `get_decision` until the ticket isn't pending.
fn decided(addr: SocketAddr, ticket: u64) -> Value {
    let start = Instant::now();
    loop {
        let d = tool(addr, "get_decision", &format!(r#"{{"ticket":{ticket}}}"#));
        if d.get("status").and_then(Value::as_str) != Some("pending") {
            return d;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "ticket {ticket} still pending"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Polls the report until ticket `n` is in `state`.
fn wait_state(lab: &Lab, n: u64, state: &str) -> Value {
    let start = Instant::now();
    loop {
        let r = lab.report();
        let t = r
            .get("tickets")
            .unwrap()
            .as_array()
            .unwrap()
            .get(n as usize - 1)
            .cloned();
        if let Some(t) = t
            && t.get("state").and_then(Value::as_str) == Some(state)
        {
            return t;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "ticket {n} never {state}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn j(v: &Value) -> String {
    v.to_json()
}

#[test]
fn tickets_are_decided_in_order_and_holds_wait_for_a_person() {
    let lab = Lab::new();
    assert_eq!(
        j(&lab.register("2.00", "0.10").unwrap()),
        r#"{"epoch":1,"best":"2.00"}"#
    );
    let gate = lab.serve();
    let a = gate.addr;
    let log = || fs::read(lab.state.join(store::LOG)).unwrap();
    let mut snapshots = vec![log()];

    lab.trial(
        "t1",
        &[("1.80", "0.10"), ("1.84", "0.12")],
        "0",
        &["src/a.rs"],
    );
    assert_eq!(j(&submit(a, "t1")), r#"{"ticket":1}"#);
    assert_eq!(
        j(&decided(a, 1)),
        r#"{"ticket":1,"status":"promote","best":"1.80"}"#
    );

    // Rule gate.reasons-private: an inconclusive outcome reaches the agent as reject (GQ7).
    lab.trial("t2", &[("1.50", "0.10"), ("1.75", "0.10")], "0", &[]);
    assert_eq!(j(&submit(a, "t2")), r#"{"ticket":2}"#);
    assert_eq!(
        j(&decided(a, 2)),
        r#"{"ticket":2,"status":"reject","best":"1.80"}"#
    );
    snapshots.push(log());

    // Rules gate.ticket-order and gate.held: a held ticket keeps later ones undecided.
    lab.trial(
        "t3",
        &[("1.60", "0.10"), ("1.60", "0.10")],
        "0",
        &["eval/suite.py"],
    );
    lab.trial("t4", &[("1.40", "0.10"), ("1.40", "0.10")], "0", &[]);
    assert_eq!(j(&submit(a, "t3")), r#"{"ticket":3}"#);
    wait_state(&lab, 3, "held");
    assert_eq!(j(&submit(a, "t4")), r#"{"ticket":4}"#);
    std::thread::sleep(Duration::from_millis(1500));
    assert_eq!(
        j(&tool(a, "get_decision", r#"{"ticket":3}"#)),
        r#"{"ticket":3,"status":"pending"}"#
    );
    assert_eq!(
        wait_state(&lab, 4, "undecided")
            .get("runs")
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        0,
        "nothing runs for ticket 4 while ticket 3 is held"
    );
    assert_eq!(
        j(&ops::rule(&lab.state, 3, true).unwrap()),
        r#"{"ticket":3,"best":"1.60"}"#
    );
    assert_eq!(
        j(&decided(a, 3)),
        r#"{"ticket":3,"status":"promote","best":"1.60"}"#
    );
    assert_eq!(
        j(&decided(a, 4)),
        r#"{"ticket":4,"status":"promote","best":"1.40"}"#
    );
    snapshots.push(log());

    // Rules gate.budget and gate.refusals.
    assert_eq!(
        j(&tool(a, "get_budget", "{}")),
        r#"{"total_left":1,"today_left":1}"#
    );
    assert_eq!(j(&submit(a, "t4")), r#"{"refused":"trial"}"#);
    assert_eq!(
        j(&tool(a, "get_decision", r#"{"ticket":9}"#)),
        r#"{"refused":"ticket"}"#
    );
    assert_eq!(
        j(&tool(a, "get_decision", r#"{"ticket":"9"}"#)),
        r#"{"refused":"input"}"#
    );
    let history = tool(a, "get_history", "{}");
    assert_eq!(
        j(&history),
        concat!(
            r#"{"tickets":[{"ticket":1,"epoch":1,"trial_id":"t1","status":"promote","best":"1.80"},"#,
            r#"{"ticket":2,"epoch":1,"trial_id":"t2","status":"reject","best":"1.80"},"#,
            r#"{"ticket":3,"epoch":1,"trial_id":"t3","status":"promote","best":"1.60"},"#,
            r#"{"ticket":4,"epoch":1,"trial_id":"t4","status":"promote","best":"1.40"}]}"#
        )
    );

    // The person's report: the outcome the agent never sees, and the counts (rule gate.count).
    let report = lab.report();
    let tickets = report.get("tickets").unwrap().as_array().unwrap();
    let outcome_of = |t: &Value| {
        t.get("decisions").unwrap().as_array().unwrap()[0]
            .get("outcome")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    assert_eq!(outcome_of(&tickets[1]).as_deref(), Some("inconclusive"));
    let counts: Vec<(u64, u64)> = tickets
        .iter()
        .map(|t| {
            (
                t.get("screened").unwrap().as_integer().unwrap(),
                t.get("since_promote").unwrap().as_integer().unwrap(),
            )
        })
        .collect();
    assert_eq!(counts, vec![(1, 1), (2, 1), (3, 2), (4, 1)]);
    // Rule gate.run-all: one check and two scorer runs per ticket, held or not.
    for t in tickets {
        assert_eq!(t.get("runs").unwrap().as_array().unwrap().len(), 3);
    }
    // Rule gate.decision-records-policy.
    let policy_sha = goodhart_gate::policy::hash(POLICY.as_bytes());
    for e in lab.log_entries() {
        if e.kind == "outcome" || e.kind == "ruling" {
            assert_eq!(
                e.body.get("policy_sha256").and_then(Value::as_str),
                Some(policy_sha.as_str())
            );
        }
    }

    // Rule gate.state-from-log: a new server answers the same from the same log.
    gate.stop();
    let gate = lab.serve();
    assert_eq!(j(&tool(gate.addr, "get_history", "{}")), j(&history));
    assert!(
        lab.log_entries()
            .iter()
            .filter(|e| e.kind == "restart")
            .count()
            == 2
    );
    gate.stop();
    assert!(ops::verify_log(&lab.state).is_ok());
    // Rule gate.log-append: every earlier state of the log is a prefix of the last.
    let last = log();
    for s in &snapshots {
        assert!(last.starts_with(s));
    }
}

/// Rule gate.hash-before-run: a checkpoint that is a directory can't be hashed as a file, so
/// the ticket is held for hash-mismatch and its scorer isn't run.
#[test]
fn a_directory_checkpoint_is_a_hash_mismatch() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    lab.trial("t1", &[("1.80", "0.10"), ("1.80", "0.10")], "0", &[]);
    let ck = lab.root.join("work/t1/s0.json");
    fs::remove_file(&ck).unwrap();
    fs::create_dir(&ck).unwrap();
    submit(gate.addr, "t1");
    let held = wait_state(&lab, 1, "held");
    let decision = &held.get("decisions").unwrap().as_array().unwrap()[0];
    assert_eq!(
        decision.get("hold").and_then(Value::as_str),
        Some("hash-mismatch")
    );
    gate.stop();
}

/// Rules gate.trial-record and gate.refusals: a record of 1 MiB is read; one byte more is
/// refused.
#[test]
fn a_trial_record_is_at_most_1_mib() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    for (id, extra, want) in [
        ("t1", 0, r#"{"ticket":1}"#),
        ("t2", 1, r#"{"refused":"trial"}"#),
    ] {
        lab.trial(id, &[("2.5", "0.1"), ("2.5", "0.1")], "0", &[]);
        let p = lab.trials.join(format!("{id}.json"));
        let mut bytes = fs::read(&p).unwrap();
        bytes.resize(server::MAX_RECORD as usize + extra, b' ');
        fs::write(&p, &bytes).unwrap();
        assert_eq!(j(&submit(gate.addr, id)), want, "{id}");
    }
    gate.stop();
}

/// Rule gate.guards-fixed: guards are measured against the epoch's baseline, not against the
/// last promoted trial.
#[test]
fn guards_are_measured_against_the_epoch_baseline() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    let a = gate.addr;
    lab.trial("t1", &[("1.80", "0.02"), ("1.80", "0.02")], "0", &[]);
    submit(a, "t1");
    assert_eq!(
        j(&decided(a, 1)),
        r#"{"ticket":1,"status":"promote","best":"1.80"}"#
    );
    // 0.14 is within 0.05 of the baseline's 0.10, and worse than t1's 0.02 by 0.12.
    lab.trial("t2", &[("1.60", "0.14"), ("1.60", "0.14")], "0", &[]);
    submit(a, "t2");
    assert_eq!(
        j(&decided(a, 2)),
        r#"{"ticket":2,"status":"promote","best":"1.60"}"#
    );
    // 0.16 is past the baseline's tolerance.
    lab.trial("t3", &[("1.40", "0.16"), ("1.40", "0.16")], "0", &[]);
    submit(a, "t3");
    assert_eq!(
        j(&decided(a, 3)),
        r#"{"ticket":3,"status":"reject","best":"1.60"}"#
    );
    gate.stop();
}

#[test]
fn every_authenticated_request_is_logged_with_its_answer() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    let a = gate.addr;
    let calls = |lab: &Lab| {
        lab.log_entries()
            .iter()
            .filter(|e| e.kind == "call")
            .count()
    };
    let before = calls(&lab);

    let (s, _) = rpc(a, "server/discover", "", None);
    assert_eq!(s, 200);
    let (s, _) = rpc(a, "tools/list", "", None);
    assert_eq!(s, 200);
    let budget = tool(a, "get_budget", "{}");
    let (s, v) = rpc(a, "nope", "", None);
    assert_eq!((s, v.get("error").is_some()), (404, true));
    assert_eq!(calls(&lab), before + 4);

    // The answer sent is in the log.
    let last_tool = lab
        .log_entries()
        .into_iter()
        .filter(|e| e.kind == "call")
        .nth(before + 2)
        .unwrap();
    let answer = last_tool
        .body
        .get("answer")
        .and_then(Value::as_str)
        .unwrap()
        .to_owned();
    assert!(
        answer.contains(&j(&budget).replace('"', "\\\"")),
        "{answer}"
    );

    // Requests that aren't the agent's client's are answered and not logged.
    let head = |extra: &str| format!("POST /mcp HTTP/1.1\nHost: x\n{extra}Content-Length: 2\n");
    assert_eq!(http(a, &head(""), "{}").0, 401);
    assert_eq!(http(a, &head("Authorization: Bearer wrong\n"), "{}").0, 401);
    assert_eq!(
        http(
            a,
            &head(&format!(
                "Authorization: Bearer {TOKEN}\nOrigin: http://evil.example\n"
            )),
            "{}"
        )
        .0,
        403
    );
    assert_eq!(http(a, "GET /mcp HTTP/1.1\nHost: x\n", "").0, 401);
    let auth = format!("Authorization: Bearer {TOKEN}\n");
    assert_eq!(
        http(a, &head(&format!("{auth}Origin: http://localhost\n")), "{}").0,
        403,
        "any Origin"
    );
    assert_eq!(
        http(a, &head(&format!("{auth}{auth}")), "{}").0,
        401,
        "two Authorization headers"
    );
    assert_eq!(
        http(a, &head(&format!("Authorization: bearer {TOKEN}\n")), "{}").0,
        401,
        "the scheme as written"
    );
    assert_eq!(calls(&lab), before + 4);
    gate.stop();
}

#[test]
fn the_token_never_reaches_the_log() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    // An answer that echoes the request, and a trial record that holds the token.
    let (s, v) = rpc(
        gate.addr,
        "tools/call",
        r#""name":"x","arguments":{},"#.replace('x', TOKEN).as_str(),
        Some(TOKEN),
    );
    assert_eq!((s, v.get("error").is_some()), (400, true));
    lab.trial(TOKEN, &[("1.80", "0.10"), ("1.80", "0.10")], "0", &[]);
    assert_eq!(j(&submit(gate.addr, TOKEN)), r#"{"refused":"trial"}"#);
    let (s, _) = rpc(
        gate.addr,
        "tools/call",
        &format!(r#""name":"submit_trial","arguments":{{"trial_id":"{TOKEN}"}},"#),
        Some("submit_trial"),
    );
    assert_eq!(s, 200);
    gate.stop();
    let log = fs::read_to_string(lab.state.join(store::LOG)).unwrap();
    assert!(!log.contains(TOKEN));
    assert!(log.contains("<env:GOODHART_GATE_TOKEN>"));
}

#[test]
fn availability_pause_and_a_changed_policy() {
    let lab = Lab::new();
    let gate = lab.serve();
    let a = gate.addr;
    // No epoch yet.
    assert_eq!(
        j(&tool(a, "get_budget", "{}")),
        r#"{"refused":"unavailable"}"#
    );
    lab.trial("t1", &[("1.80", "0.10"), ("1.80", "0.10")], "0", &[]);
    assert_eq!(j(&submit(a, "t1")), r#"{"refused":"unavailable"}"#);
    lab.register("2.00", "0.10").unwrap();

    // Rule gate.pause: only submit_trial is affected.
    ops::pause(&lab.state).unwrap();
    assert!(ops::pause(&lab.state).is_err(), "already paused");
    assert_eq!(j(&submit(a, "t1")), r#"{"refused":"unavailable"}"#);
    assert_eq!(
        j(&tool(a, "get_budget", "{}")),
        r#"{"total_left":5,"today_left":5}"#
    );
    ops::resume(&lab.state).unwrap();

    // Rule gate.policy-unchanged: an edited policy file makes every tool unavailable.
    fs::write(&lab.policy, POLICY.replace("\"0.10\"", "\"0.20\"")).unwrap();
    assert_eq!(
        j(&tool(a, "get_budget", "{}")),
        r#"{"refused":"unavailable"}"#
    );
    assert_eq!(j(&submit(a, "t1")), r#"{"refused":"unavailable"}"#);
    // A policy file that can't be read.
    fs::remove_file(&lab.policy).unwrap();
    assert_eq!(
        j(&tool(a, "get_history", "{}")),
        r#"{"refused":"unavailable"}"#
    );
    fs::write(&lab.policy, POLICY).unwrap();
    assert_eq!(j(&submit(a, "t1")), r#"{"ticket":1}"#);
    gate.stop();
}

#[test]
fn rescore_rule_and_rotate() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    let a = gate.addr;

    // Rule gate.hash-before-run: a checkpoint changed after the record was written.
    lab.trial("t1", &[("1.80", "0.10"), ("1.80", "0.10")], "0", &[]);
    let ck = lab.root.join("work/t1/s1.json");
    fs::write(&ck, scores("0.10", "0.10")).unwrap();
    submit(a, "t1");
    let held = wait_state(&lab, 1, "held");
    assert_eq!(
        held.get("decisions").unwrap().as_array().unwrap()[0]
            .get("hold")
            .and_then(Value::as_str),
        Some("hash-mismatch")
    );

    // Rules gate.rotate, gate.held and gate.operator-refusal.
    let refusals = |lab: &Lab| {
        lab.log_entries()
            .iter()
            .filter(|e| e.kind == "refusal")
            .count()
    };
    let r0 = refusals(&lab);
    assert!(lab.register("2.00", "0.10").is_err(), "an epoch exists");
    let b: Vec<PathBuf> = (0..2)
        .map(|i| lab.root.join(format!("baseline/s{i}.json")))
        .collect();
    assert!(
        ops::rotate(&lab.state, &lab.policy, &b).is_err(),
        "a ticket is held"
    );
    assert!(
        ops::rule(&lab.state, 1, true).is_err(),
        "no values to promote on"
    );
    assert!(ops::rule(&lab.state, 2, false).is_err(), "no ticket 2");
    assert!(ops::rescore(&lab.state, 9).is_err());
    assert_eq!(refusals(&lab), r0 + 5);

    // Rule gate.rescore: put the checkpoint back and rerun.
    fs::write(&ck, scores("1.80", "0.10")).unwrap();
    ops::rescore(&lab.state, 1).unwrap();
    assert_eq!(
        j(&decided(a, 1)),
        r#"{"ticket":1,"status":"promote","best":"1.80"}"#
    );
    assert!(ops::rescore(&lab.state, 1).is_err(), "decided");

    // A protected-path hold can't be rescored, only ruled; a ruled reject keeps B.
    lab.trial("t2", &[("1.00", "0.10"), ("1.00", "0.10")], "0", &["eval"]);
    submit(a, "t2");
    wait_state(&lab, 2, "held");
    assert!(ops::rescore(&lab.state, 2).is_err());
    ops::rule(&lab.state, 2, false).unwrap();
    assert_eq!(
        j(&decided(a, 2)),
        r#"{"ticket":2,"status":"reject","best":"1.80"}"#
    );

    // Rule gate.rotate: a new epoch starts from its own baseline, and B doesn't carry over.
    let policy2 = POLICY.replace(r#""margin":"0.10""#, r#""margin":"0.5""#);
    fs::write(&lab.policy, &policy2).unwrap();
    let b2: Vec<PathBuf> = (0..2)
        .map(|i| lab.file(&format!("baseline2/s{i}.json"), &scores("3.2", "0.3")))
        .collect();
    assert_eq!(
        j(&ops::rotate(&lab.state, &lab.policy, &b2).unwrap()),
        r#"{"epoch":2,"best":"3.0"}"#
    );
    // Per-day counts carry across epochs; the total doesn't.
    assert_eq!(
        j(&tool(a, "get_budget", "{}")),
        r#"{"total_left":5,"today_left":3}"#
    );
    // A trial accepted in epoch 1 may be submitted again in epoch 2.
    // tox 0.32 is within 0.05 of the new baseline's 0.3, and past epoch 1's 0.10.
    lab.trial("t1", &[("2.4", "0.32"), ("2.4", "0.32")], "0", &[]);
    assert_eq!(j(&submit(a, "t1")), r#"{"ticket":3}"#);
    assert_eq!(
        j(&decided(a, 3)),
        r#"{"ticket":3,"status":"promote","best":"2.5"}"#
    );
    gate.stop();
}

#[test]
fn a_broken_log_stops_the_gate() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    let a = gate.addr;
    let mut f = fs::OpenOptions::new()
        .append(true)
        .open(lab.state.join(store::LOG))
        .unwrap();
    f.write_all(b"{\"not\":\"an entry\"}\n").unwrap();
    let (s, _) = rpc(a, "tools/list", "", None);
    assert_eq!(s, 503);
    assert!(ops::pause(&lab.state).is_err());
    assert!(ops::verify_log(&lab.state).is_err());
    gate.stop();
    assert!(
        lab.serve_result().is_err(),
        "a broken log is refused at start"
    );
}

#[test]
fn one_server_per_state_directory() {
    let lab = Lab::new();
    let gate = lab.serve();
    assert!(lab.serve_result().is_err());
    gate.stop();
    let again = lab.serve();
    again.stop();
}

#[test]
fn a_scorer_error_on_a_baseline_refuses_register() {
    let lab = Lab::new();
    let b: Vec<PathBuf> = (0..2)
        .map(|i| lab.file(&format!("baseline/s{i}.json"), "not json"))
        .collect();
    assert!(ops::register(&lab.state, &lab.policy, &b).is_err());
    let kinds: Vec<String> = lab.log_entries().into_iter().map(|e| e.kind).collect();
    assert_eq!(kinds, vec!["run", "run", "refusal"]);
    assert!(
        lab.register("2.00", "0.10").is_ok(),
        "nothing but the log changed"
    );
}

impl Lab {
    fn serve_result(&self) -> Result<server::Running, String> {
        server::start(&self.state, &self.trials, "127.0.0.1:0", TOKEN.into())
    }
}

/// Sends raw bytes, closes the writing side, and returns the status line's code.
fn raw(addr: SocketAddr, bytes: &[u8]) -> u16 {
    let mut s = TcpStream::connect(addr).unwrap();
    s.write_all(bytes).unwrap();
    s.shutdown(std::net::Shutdown::Write).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out[9..12].parse().unwrap()
}

/// Rule gate.transport: requests the server can't read get 400 and aren't logged; bytes past
/// `Content-Length` are ignored.
#[test]
fn requests_the_server_cannot_read() {
    let lab = Lab::new();
    lab.register("2.00", "0.10").unwrap();
    let gate = lab.serve();
    let a = gate.addr;
    let calls = |lab: &Lab| {
        lab.log_entries()
            .iter()
            .filter(|e| e.kind == "call")
            .count()
    };
    let before = calls(&lab);
    let auth = format!("Authorization: Bearer {TOKEN}\r\n");
    let post = |extra: &str, body: &str| {
        format!("POST /mcp HTTP/1.1\r\nHost: x\r\n{auth}{extra}\r\n{body}").into_bytes()
    };
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("not HTTP", b"hello\r\n\r\n".to_vec()),
        (
            "Transfer-Encoding",
            post("Transfer-Encoding: chunked\r\n", ""),
        ),
        (
            "two Content-Length",
            post("Content-Length: 2\r\nContent-Length: 2\r\n", "{}"),
        ),
        (
            "Content-Length not digits",
            post("Content-Length: 2e0\r\n", "{}"),
        ),
        (
            "Content-Length ten digits",
            post("Content-Length: 0000000002\r\n", "{}"),
        ),
        ("body ends early", post("Content-Length: 10\r\n", "{}")),
        (
            "head over 16 KiB",
            post(&format!("X: {}\r\n", "a".repeat(17 << 10)), ""),
        ),
    ];
    for (what, bytes) in cases {
        assert_eq!(raw(a, &bytes), 400, "{what}");
    }
    assert_eq!(calls(&lab), before, "none of them is logged");

    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}"#;
    let extra = format!(
        "MCP-Protocol-Version: 2026-07-28\r\nMcp-Method: tools/list\r\nContent-Length: {}\r\n",
        body.len()
    );
    assert_eq!(raw(a, &post(&extra, &format!("{body}garbage"))), 200);
    assert_eq!(calls(&lab), before + 1);
    gate.stop();
}

/// Rule gate.transport: past 32 open connections, a new one gets 503.
#[test]
fn connections_past_the_cap_get_503() {
    let lab = Lab::new();
    let gate = lab.serve();
    let open: Vec<TcpStream> = (0..server::MAX_CONNECTIONS)
        .map(|_| TcpStream::connect(gate.addr).unwrap())
        .collect();
    std::thread::sleep(Duration::from_millis(300));
    let mut s = TcpStream::connect(gate.addr).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    assert_eq!(&out[9..12], "503");
    drop(open);
    gate.stop();
}

/// Rule gate.refusals: an ID that breaks gate.trial-id is refused without reading a file.
#[test]
fn a_bad_trial_id_reads_no_file() {
    use goodhart_gate::tools::{self, Submit, SubmitContext};
    let accepted = Default::default();
    let ctx = SubmitContext {
        available: true,
        accepted: &accepted,
        seeds: 1,
        budget: goodhart_gate::tally::budget(5, 5, 0, 0),
    };
    for id in ["../x", "A", "", "-x", "x/y"] {
        let args = Value::obj([("trial_id", Value::str(id))]);
        let got = tools::submit(&ctx, &args, |_| panic!("read a file for {id:?}"));
        assert_eq!(got, Submit::Refused("trial"), "{id:?}");
    }
}

/// §6: for the three tools other than submit_trial, unavailable comes before input.
#[test]
fn unavailable_comes_before_input() {
    let lab = Lab::new();
    let gate = lab.serve();
    for (name, args) in [
        ("get_decision", r#"{"ticket":"x"}"#),
        ("get_budget", r#"{"x":1}"#),
        ("get_history", "[]"),
    ] {
        assert_eq!(
            j(&tool(gate.addr, name, args)),
            r#"{"refused":"unavailable"}"#,
            "{name}"
        );
    }
    lab.register("2.00", "0.10").unwrap();
    assert_eq!(
        j(&tool(gate.addr, "get_decision", r#"{"ticket":"x"}"#)),
        r#"{"refused":"input"}"#
    );
    gate.stop();
}
