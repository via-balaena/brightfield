//! Running scorers and checks (§4): rules `gate.hash-before-run`, `gate.scorer-io`,
//! `gate.check-io` and `gate.log-redact`.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::chain;
use crate::decide::CheckResult;
use crate::decimal;
use crate::json::{self, Value};
use crate::policy::hex;

/// The most standard output a scorer may print; more is a scorer error (rule
/// `gate.scorer-io`).
pub const MAX_STDOUT: usize = 1 << 20;
/// How much of a run's standard error the log keeps (rule `gate.scorer-io`).
pub const MAX_STDERR: usize = 64 << 10;

/// The SHA-256 of a file's bytes, or `None` when it can't be read as a file.
pub fn hash_file(path: &str) -> Option<String> {
    let mut f = File::open(path).ok()?;
    if !f.metadata().ok()?.is_file() {
        return None;
    }
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        match f.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => h.update(&buf[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
    Some(hex(&h.finalize()))
}

/// What a process did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ran {
    /// Its exit status, or `None` when it was killed by a signal, timed out or couldn't start.
    pub exit: Option<i32>,
    pub signal: Option<i32>,
    pub timed_out: bool,
    /// Why it couldn't start, if it couldn't.
    pub spawn_error: Option<String>,
    pub stdout: Vec<u8>,
    /// It printed more than `MAX_STDOUT` bytes; `stdout` holds the first `MAX_STDOUT`.
    pub stdout_overflow: bool,
    /// The first `MAX_STDERR` bytes of its standard error.
    pub stderr: Vec<u8>,
    pub stderr_dropped: usize,
    /// Its standard output or error was still open `OUTPUT_GRACE` after it exited, held by a
    /// process that left its process group.
    pub output_open: bool,
}

/// How long the gate waits, after a run ends, for its output to close.
pub const OUTPUT_GRACE: Duration = Duration::from_secs(5);

impl Ran {
    /// The scorer's values, or `None` for a scorer error.
    pub fn scorer(&self, metrics: &[String]) -> Option<BTreeMap<String, String>> {
        if self.output_open || self.stdout_overflow {
            return None;
        }
        scorer_values(metrics, self.exit, self.timed_out, &self.stdout)
    }

    /// The check's result.
    pub fn check(&self) -> CheckResult {
        if self.output_open {
            return CheckResult::Error;
        }
        check_result(self.exit, self.timed_out)
    }
}

/// Runs `argv` with `file` appended, standard input closed, `/` as its working directory, and
/// only the environment `env` gives. Past `timeout`, it and every process in its process group
/// are killed. When it exits, any process left in its group is killed too, so that none holds
/// its output open.
pub fn run(argv: &[String], file: &str, env: &[(String, String)], timeout: Duration) -> Ran {
    let mut cmd = Command::new(&argv[0]);
    cmd.args(&argv[1..])
        .arg(file)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Ran {
                spawn_error: Some(e.to_string()),
                ..Ran::default()
            };
        }
    };
    let pgid = child.id() as libc::pid_t;
    let stdout = child.stdout.take().expect("piped");
    let stderr = child.stderr.take().expect("piped");
    let (out_tx, out_rx) = mpsc::channel();
    let (err_tx, err_rx) = mpsc::channel();
    thread::spawn(move || out_tx.send(read_capped(stdout, MAX_STDOUT)));
    thread::spawn(move || err_tx.send(read_capped(stderr, MAX_STDERR)));
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() >= timeout => {
                timed_out = true;
                kill_group(pgid);
                break child.wait().ok();
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(_) => {
                kill_group(pgid);
                break child.wait().ok();
            }
        }
    };
    kill_group(pgid);
    let deadline = Instant::now() + OUTPUT_GRACE;
    let wait = |rx: &mpsc::Receiver<(Vec<u8>, usize)>| {
        rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .ok()
    };
    let out = wait(&out_rx);
    let err = wait(&err_rx);
    let output_open = out.is_none() || err.is_none();
    let (stdout, stdout_dropped) = out.unwrap_or_default();
    let (stderr, stderr_dropped) = err.unwrap_or_default();
    Ran {
        exit: if timed_out {
            None
        } else {
            status.and_then(|s| s.code())
        },
        signal: status.and_then(|s| s.signal()),
        timed_out,
        spawn_error: None,
        stdout,
        stdout_overflow: stdout_dropped > 0,
        stderr,
        stderr_dropped,
        output_open,
    }
}

fn kill_group(pgid: libc::pid_t) {
    // SAFETY: killpg only sends a signal; ESRCH, when the group is already gone, is harmless.
    unsafe {
        libc::killpg(pgid, libc::SIGKILL);
    }
}

/// Reads to the end, keeping the first `cap` bytes; returns them and how many were dropped.
fn read_capped(mut r: impl Read, cap: usize) -> (Vec<u8>, usize) {
    let mut kept = Vec::new();
    let mut dropped = 0;
    let mut buf = vec![0u8; 1 << 16];
    loop {
        match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let room = cap.saturating_sub(kept.len()).min(n);
                kept.extend_from_slice(&buf[..room]);
                dropped += n - room;
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    (kept, dropped)
}

/// A scorer's values, each as written, when its run gave exactly one JSON object whose keys are
/// exactly `metrics` and whose values are decimals, and exit status 0 (rule `gate.scorer-io`).
/// `None` is a scorer error.
pub fn scorer_values(
    metrics: &[String],
    exit: Option<i32>,
    timed_out: bool,
    stdout: &[u8],
) -> Option<BTreeMap<String, String>> {
    if exit != Some(0) || timed_out || stdout.len() > MAX_STDOUT {
        return None;
    }
    let v = json::parse(stdout).ok()?;
    let names: Vec<&str> = metrics.iter().map(String::as_str).collect();
    if !v.has_exactly(&names) {
        return None;
    }
    let mut out = BTreeMap::new();
    for (k, val) in v.as_object()? {
        let text = val.as_str()?;
        decimal::parse(text)?;
        out.insert(k.clone(), text.to_owned());
    }
    Some(out)
}

/// A check's result from its exit status (rule `gate.check-io`): 0 is pass, 1 is fail, and
/// anything else, a signal or running past the timeout is an error.
pub fn check_result(exit: Option<i32>, timed_out: bool) -> CheckResult {
    match (exit, timed_out) {
        (Some(0), false) => CheckResult::Pass,
        (Some(1), false) => CheckResult::Fail,
        _ => CheckResult::Error,
    }
}

/// The text the log keeps of a run's output: secret values replaced (rule `gate.log-redact`),
/// then bytes that aren't UTF-8 replaced by U+FFFD.
pub fn logged(bytes: &[u8], env: &[(String, String)]) -> Value {
    Value::str(String::from_utf8_lossy(&chain::redact(bytes, env)).into_owned())
}

/// The values of the variables `names` from this process's environment; a name that isn't set
/// is left out.
pub fn env_values(names: &[String]) -> Vec<(String, String)> {
    names
        .iter()
        .filter_map(|n| std::env::var(n).ok().map(|v| (n.clone(), v)))
        .collect()
}
