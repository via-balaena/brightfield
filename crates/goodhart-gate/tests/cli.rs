//! The `goodhart-gate` program's exit statuses and output (§7, rule `gate.operator-refusal`).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use goodhart_gate::{chain, json, store};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("goodhart-gate-cli-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn gate(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_goodhart-gate"))
        .args(args)
        .env_remove("GOODHART_GATE_TOKEN")
        .output()
        .unwrap()
}

fn kinds(state: &std::path::Path) -> Vec<String> {
    chain::verify(&fs::read(state.join(store::LOG)).unwrap())
        .unwrap()
        .entries
        .into_iter()
        .map(|e| e.kind)
        .collect()
}

#[test]
fn usage_errors_exit_2_and_write_nothing() {
    let d = dir("usage");
    let s = d.to_str().unwrap();
    for args in [
        vec![],
        vec!["pause"],
        vec!["nope", "--state", s],
        vec!["rule", "--state", s, "--ticket", "1"],
        vec!["rule", "--state", s, "--ticket", "x", "--promote"],
        vec![
            "rule",
            "--state",
            s,
            "--ticket",
            "1",
            "--promote",
            "--reject",
        ],
    ] {
        let out = gate(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("usage:"));
    }
    assert!(!d.join(store::LOG).exists());
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_refused_command_exits_1_says_why_and_is_logged() {
    let d = dir("refused");
    let s = d.to_str().unwrap();
    let out = gate(&["resume", "--state", s]);
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("goodhart-gate resume: refused: "), "{err}");
    assert!(out.stdout.is_empty());
    assert_eq!(kinds(&d), vec!["refusal"]);

    let out = gate(&["pause", "--state", s]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(kinds(&d), vec!["refusal", "pause"]);
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn report_and_verify_log_only_read() {
    let d = dir("read");
    let s = d.to_str().unwrap();
    assert_eq!(gate(&["pause", "--state", s]).status.code(), Some(0));
    let before = fs::read(d.join(store::LOG)).unwrap();

    let out = gate(&["verify-log", "--state", s]);
    assert_eq!(out.status.code(), Some(0));
    let v = json::parse(out.stdout.trim_ascii_end()).unwrap();
    assert!(v.get("head").is_some(), "{}", v.to_json());
    let out = gate(&["report", "--state", s]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        json::parse(out.stdout.trim_ascii_end())
            .unwrap()
            .get("paused"),
        Some(&json::Value::Bool(true))
    );
    assert_eq!(fs::read(d.join(store::LOG)).unwrap(), before);

    // A broken log: verify-log reports where, exits 1, and nothing is written.
    let mut broken = before.clone();
    broken.extend_from_slice(b"{}\n");
    fs::write(d.join(store::LOG), &broken).unwrap();
    let out = gate(&["verify-log", "--state", s]);
    assert_eq!(out.status.code(), Some(1));
    let v = json::parse(out.stdout.trim_ascii_end()).unwrap();
    assert_eq!(v.get("line").and_then(|l| l.as_integer()), Some(2));
    assert_eq!(gate(&["resume", "--state", s]).status.code(), Some(1));
    assert_eq!(fs::read(d.join(store::LOG)).unwrap(), broken);
    fs::remove_dir_all(&d).unwrap();
}

/// Rule gate.transport: the server refuses to start when the token is empty or unset.
#[test]
fn serve_needs_the_token() {
    let d = dir("serve");
    let s = d.to_str().unwrap();
    let out = gate(&[
        "serve",
        "--state",
        s,
        "--trials",
        s,
        "--listen",
        "127.0.0.1:0",
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("goodhart-gate serve: refused: "));
    fs::remove_dir_all(&d).unwrap();
}
