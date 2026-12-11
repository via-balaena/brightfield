//! Running scorers and checks (rules `gate.scorer-io`, `gate.check-io`, `gate.log-redact`,
//! `gate.hash-before-run`), with /bin/sh and standard Unix tools.

use std::time::{Duration, Instant};

use goodhart_gate::decide::CheckResult;
use goodhart_gate::runner;

fn sh(script: &str) -> Vec<String> {
    vec!["/bin/sh".into(), "-c".into(), script.into(), "sh".into()]
}

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn only_the_named_variables_reach_the_process() {
    assert!(
        std::env::var_os("HOME").is_some(),
        "this test needs HOME set"
    );
    let ran = runner::run(
        &sh("/usr/bin/env >&2; echo '{}'"),
        "/dev/null",
        &env(&[("GATE_NAMED", "1")]),
        Duration::from_secs(10),
    );
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(stderr.lines().any(|l| l == "GATE_NAMED=1"), "{stderr}");
    assert!(!stderr.lines().any(|l| l.starts_with("HOME=")), "{stderr}");
}

#[test]
fn the_file_is_the_last_argument_and_the_directory_is_root() {
    let ran = runner::run(
        &sh(r#"printf '%s|%s' "$1" "$(pwd)""#),
        "/tmp/ckpt.bin",
        &[],
        Duration::from_secs(10),
    );
    assert_eq!(ran.stdout, b"/tmp/ckpt.bin|/");
}

#[test]
fn standard_input_is_closed() {
    let start = Instant::now();
    let ran = runner::run(&sh("cat; echo done"), "x", &[], Duration::from_secs(10));
    assert_eq!(ran.stdout, b"done\n");
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_timeout_kills_the_process_and_everything_it_started() {
    let start = Instant::now();
    let ran = runner::run(
        &sh("sleep 30 & sleep 30; echo late"),
        "x",
        &[],
        Duration::from_secs(1),
    );
    assert!(ran.timed_out);
    assert_eq!(ran.exit, None);
    assert!(
        !ran.output_open,
        "the backgrounded sleep was killed with its group"
    );
    assert!(
        start.elapsed() < Duration::from_secs(8),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(ran.check(), CheckResult::Error);
    assert_eq!(ran.scorer(&["loss".into()]), None);
}

#[test]
fn a_process_left_running_after_the_scorer_exits_is_killed() {
    let start = Instant::now();
    let ran = runner::run(
        &sh(r#"sleep 30 & echo '{"loss":"1"}'"#),
        "x",
        &[],
        Duration::from_secs(20),
    );
    assert!(!ran.timed_out);
    assert!(!ran.output_open);
    assert!(
        start.elapsed() < Duration::from_secs(8),
        "{:?}",
        start.elapsed()
    );
    assert!(ran.scorer(&["loss".into()]).is_some());
}

#[test]
fn exit_statuses_of_checks() {
    let status = |code: &str| {
        runner::run(
            &sh(&format!("exit {code}")),
            "x",
            &[],
            Duration::from_secs(10),
        )
        .check()
    };
    assert_eq!(status("0"), CheckResult::Pass);
    assert_eq!(status("1"), CheckResult::Fail);
    assert_eq!(status("2"), CheckResult::Error);
    let killed = runner::run(&sh("kill -9 $$"), "x", &[], Duration::from_secs(10));
    assert_eq!(killed.exit, None);
    assert_eq!(killed.signal, Some(9));
    assert_eq!(killed.check(), CheckResult::Error);
}

#[test]
fn a_program_that_does_not_exist_is_an_error() {
    let ran = runner::run(
        &["/nonexistent/scorer".into()],
        "x",
        &[],
        Duration::from_secs(10),
    );
    assert!(ran.spawn_error.is_some());
    assert_eq!(ran.check(), CheckResult::Error);
    assert_eq!(ran.scorer(&["loss".into()]), None);
}

#[test]
fn standard_output_past_the_cap_is_a_scorer_error() {
    let n = runner::MAX_STDOUT + 1;
    let ran = runner::run(
        &sh(&format!("head -c {n} /dev/zero")),
        "x",
        &[],
        Duration::from_secs(20),
    );
    assert!(ran.stdout_overflow);
    assert_eq!(ran.stdout.len(), runner::MAX_STDOUT);
    assert_eq!(ran.scorer(&["loss".into()]), None);
}

#[test]
fn standard_output_of_exactly_the_cap_is_read() {
    let n = runner::MAX_STDOUT;
    let ran = runner::run(
        &sh(&format!("head -c {n} /dev/zero")),
        "x",
        &[],
        Duration::from_secs(20),
    );
    assert!(!ran.stdout_overflow);
    assert_eq!(ran.stdout.len(), n);
}

/// A name `env` lists that isn't set where the gate runs is left out, not passed empty.
#[test]
fn unset_names_are_left_out() {
    let name = "GOODHART_GATE_TEST_SURELY_UNSET";
    assert!(std::env::var_os(name).is_none());
    assert_eq!(runner::env_values(&[name.to_owned()]), vec![]);
    let ran = runner::run(
        &sh(&format!("[ -z \"${{{name}+set}}\" ] && echo unset")),
        "x",
        &runner::env_values(&[name.to_owned()]),
        Duration::from_secs(10),
    );
    assert_eq!(ran.stdout, b"unset\n");
}

#[test]
fn standard_error_past_its_cap_is_dropped_and_counted() {
    let n = runner::MAX_STDERR + 10;
    let ran = runner::run(
        &sh(&format!(
            "head -c {n} /dev/zero >&2; echo '{{\"loss\":\"1\"}}'"
        )),
        "x",
        &[],
        Duration::from_secs(20),
    );
    assert_eq!(ran.stderr.len(), runner::MAX_STDERR);
    assert_eq!(ran.stderr_dropped, 10);
    assert!(
        ran.scorer(&["loss".into()]).is_some(),
        "standard error doesn't matter"
    );
}

#[test]
fn logged_output_has_secret_values_replaced() {
    let e = env(&[("GATE_SECRET", "hunter2")]);
    let ran = runner::run(
        &sh(r#"echo "token $GATE_SECRET" >&2"#),
        "x",
        &e,
        Duration::from_secs(10),
    );
    assert_eq!(
        runner::logged(&ran.stderr, &e).as_str(),
        Some("token <env:GATE_SECRET>\n")
    );
}

#[test]
fn hashes_are_of_files_only() {
    let dir = std::env::temp_dir().join(format!("gate-hash-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("x");
    std::fs::write(&f, b"abc").unwrap();
    assert_eq!(
        runner::hash_file(f.to_str().unwrap()).as_deref(),
        Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
    assert_eq!(
        runner::hash_file(dir.to_str().unwrap()),
        None,
        "a directory"
    );
    assert_eq!(runner::hash_file("/nonexistent/x"), None);
    std::fs::remove_dir_all(&dir).unwrap();
}
