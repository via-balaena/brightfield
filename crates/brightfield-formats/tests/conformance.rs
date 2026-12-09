//! Runs every conformance vector in `formats/testdata/` (SPEC.md §B.13) against this crate.
//! `scripts/conformance/check.py` runs the same files against the Python reference.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use brightfield_formats::version::{self, FormatVersion, VersionError};
use serde_json::{Map, Value, json};

fn testdata() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../formats/testdata")
}

fn vector_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            vector_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
}

/// Operation `version.check` (§B.2).
fn version_check(input: &Map<String, Value>) -> Value {
    let implemented: Vec<FormatVersion> = input["implemented"]
        .as_array()
        .expect("implemented is an array")
        .iter()
        .map(|v| {
            v.as_str()
                .expect("implemented holds strings")
                .parse()
                .expect("implemented holds well-formed versions")
        })
        .collect();
    let file = input["file"].as_str().expect("file is a string");
    match version::check("test-format", &implemented, file) {
        Ok(_) => json!({"outcome": "accept"}),
        Err(VersionError::Malformed(_)) => json!({"outcome": "reject", "reason": "malformed"}),
        Err(VersionError::Unsupported { .. }) => {
            json!({"outcome": "reject", "reason": "unsupported"})
        }
    }
}

fn run(op: &str, input: &Map<String, Value>) -> Option<Value> {
    match op {
        "version.check" => Some(version_check(input)),
        _ => None,
    }
}

#[test]
fn every_vector_matches() {
    let mut files = Vec::new();
    vector_files(&testdata(), &mut files);
    assert!(!files.is_empty(), "no vector files under formats/testdata");

    let mut failures = Vec::new();
    let mut count = 0;
    for path in &files {
        let name = path.strip_prefix(testdata()).unwrap().display().to_string();
        let doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap())
            .unwrap_or_else(|e| panic!("{name}: not JSON: {e}"));
        let doc = doc
            .as_object()
            .unwrap_or_else(|| panic!("{name}: not an object"));
        let keys: BTreeSet<&str> = doc.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            BTreeSet::from(["op", "vectors"]),
            "{name}: top-level keys"
        );
        let op = doc["op"].as_str().unwrap_or_else(|| panic!("{name}: op"));
        let mut ids = BTreeSet::new();
        for vector in doc["vectors"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}: vectors"))
        {
            let v = vector
                .as_object()
                .unwrap_or_else(|| panic!("{name}: vector"));
            let id = v["id"].as_str().unwrap_or_else(|| panic!("{name}: id"));
            assert!(ids.insert(id), "{name}: duplicate id {id}");
            for key in v.keys() {
                assert!(
                    ["id", "rules", "input", "expected", "note"].contains(&key.as_str()),
                    "{name}/{id}: unknown key {key}"
                );
            }
            let input = v["input"]
                .as_object()
                .unwrap_or_else(|| panic!("{name}/{id}: input"));
            let got =
                run(op, input).unwrap_or_else(|| panic!("{name}: operation {op} not implemented"));
            if got != v["expected"] {
                failures.push(format!(
                    "{name}/{id}: expected {}, got {got}",
                    v["expected"]
                ));
            }
            count += 1;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("{count} vectors in {} files match", files.len());
}
