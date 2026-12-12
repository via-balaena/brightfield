//! Runs every conformance vector in `formats/testdata/` (SPEC.md §B.13) against this crate,
//! and checks that every file in `formats/invalid-vectors/` is rejected for the reason its name
//! gives. `scripts/conformance/check.py` does both with the Python reference. For a file with
//! one defect, both give the same reason code; a file with several may be rejected for any of
//! them.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use brightfield_formats::id::{self, IdError};
use brightfield_formats::json as bf_json;
use brightfield_formats::version::{self, FormatVersion, VersionError};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value, json};

/// §B.13; the top-level object is depth 1.
const MAX_DEPTH: usize = 32;

fn formats_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../formats")
        .join(name)
}

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
}

/// A vector file that §B.13 rejects: a reason code, and a message.
type Invalid = (&'static str, String);

/// A JSON value parsed as §B.13 requires: an object with a duplicate key, or a number other
/// than an integer as §B.3 defines one, is an error. serde_json itself refuses unpaired
/// surrogate escapes, `NaN` and `Infinity`; it reads `-0`, a fraction or an exponent as an f64,
/// and any other number as a u64 or i64.
struct Strict(Value);

impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StrictVisitor).map(Strict)
    }
}

const NUMBER: &str = "a number";
const DUPLICATE_KEY: &str = "duplicate key";

struct StrictVisitor;

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON with no duplicate keys and no numbers but integers")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }
    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(Value::String(s.to_owned()))
    }
    fn visit_string<E>(self, s: String) -> Result<Value, E> {
        Ok(Value::String(s))
    }
    fn visit_i64<E: de::Error>(self, n: i64) -> Result<Value, E> {
        if n.unsigned_abs() <= bf_json::MAX_INTEGER.unsigned_abs() {
            Ok(Value::from(n))
        } else {
            Err(E::custom(format!("{NUMBER} beyond 2^53 - 1: {n}")))
        }
    }
    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Value, E> {
        if n <= bf_json::MAX_INTEGER.unsigned_abs() {
            Ok(Value::from(n))
        } else {
            Err(E::custom(format!("{NUMBER} beyond 2^53 - 1: {n}")))
        }
    }
    fn visit_f64<E: de::Error>(self, x: f64) -> Result<Value, E> {
        Err(E::custom(format!("{NUMBER} that isn't an integer: {x:?}")))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(Strict(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut object = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if object.contains_key(&key) {
                return Err(de::Error::custom(format!("{DUPLICATE_KEY} {key:?}")));
            }
            let Strict(value) = map.next_value()?;
            object.insert(key, value);
        }
        Ok(Value::Object(object))
    }
}

/// Depth of the most deeply nested value, counting `value` itself as 1.
fn depth(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(depth).max().unwrap_or(0),
        Value::Object(object) => 1 + object.values().map(depth).max().unwrap_or(0),
        _ => 1,
    }
}

fn load(bytes: &[u8]) -> Result<Value, Invalid> {
    let text = std::str::from_utf8(bytes).map_err(|e| ("json", format!("not UTF-8: {e}")))?;
    let Strict(doc) = serde_json::from_str(text).map_err(|e| {
        let message = e.to_string();
        // serde_json's own messages: a number too large for an f64 is still a number, and its
        // recursion limit (128) is far past MAX_DEPTH.
        let code = if message.starts_with(NUMBER) || message.starts_with("number out of range") {
            "number"
        } else if message.starts_with(DUPLICATE_KEY) {
            "duplicate-key"
        } else if message.starts_with("recursion limit exceeded") {
            "depth"
        } else {
            "json"
        };
        (code, message)
    })?;
    if depth(&doc) > MAX_DEPTH {
        return Err(("depth", format!("nested more than {MAX_DEPTH} deep")));
    }
    Ok(doc)
}

/// Valid input for `version.check` (§B.2).
fn version_check_input(input: &Value) -> Result<(), Invalid> {
    let bad = |m: &str| Err(("input", m.to_owned()));
    let Some(input) = input.as_object() else {
        return bad("input must be an object");
    };
    let keys: BTreeSet<&str> = input.keys().map(String::as_str).collect();
    if keys != BTreeSet::from(["implemented", "file"]) {
        return bad("input must have exactly implemented and file");
    }
    if !input["file"].is_string() {
        return bad("file must be a string");
    }
    let well_formed = input["implemented"].as_array().is_some_and(|versions| {
        versions.iter().all(|v| {
            v.as_str()
                .is_some_and(|s| s.parse::<FormatVersion>().is_ok())
        })
    });
    if !well_formed {
        return bad("implemented must be an array of well-formed versions");
    }
    Ok(())
}

/// Operation `version.check` (§B.2), on input `version_check_input` accepted.
fn version_check(input: &Value) -> Value {
    let implemented: Vec<FormatVersion> = input["implemented"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().parse().unwrap())
        .collect();
    match version::check("test-format", &implemented, input["file"].as_str().unwrap()) {
        Ok(_) => json!({"outcome": "accept"}),
        Err(VersionError::Malformed { .. }) => json!({"outcome": "reject", "reason": "malformed"}),
        Err(VersionError::Unsupported { .. }) => {
            json!({"outcome": "reject", "reason": "unsupported"})
        }
    }
}

/// Input with exactly one key, `name`, whose value `valid` accepts.
fn one_key(input: &Value, name: &str, valid: impl Fn(&Value) -> bool) -> Result<(), Invalid> {
    match input.as_object() {
        Some(object) if object.len() == 1 && object.get(name).is_some_and(valid) => Ok(()),
        _ => Err((
            "input",
            format!("input must be an object with exactly one valid key, {name}"),
        )),
    }
}

/// Input for `json.canonicalize` and `json.read-integer` (§B.3): `{"text": <string>}`.
fn text_input(input: &Value) -> Result<(), Invalid> {
    one_key(input, "text", Value::is_string)
}

/// Input for `json.format-number` (§B.3): `{"bits": <8 or 16 lowercase hex digits>}`.
fn bits_input(input: &Value) -> Result<(), Invalid> {
    one_key(input, "bits", |v| {
        v.as_str().is_some_and(|s| {
            matches!(s.len(), 8 | 16) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        })
    })
}

fn reject() -> Value {
    json!({"outcome": "reject"})
}

/// Operation `json.canonicalize` (§B.3).
fn json_canonicalize(input: &Value) -> Value {
    match bf_json::canonicalize(input["text"].as_str().unwrap()) {
        Ok(canonical) => json!({"outcome": "accept", "canonical": canonical}),
        Err(_) => reject(),
    }
}

/// Operation `json.format-number` (§B.3).
fn json_format_number(input: &Value) -> Value {
    let bits = input["bits"].as_str().unwrap();
    let canonical = if bits.len() == 8 {
        bf_json::number_f32(f32::from_bits(u32::from_str_radix(bits, 16).unwrap()))
    } else {
        bf_json::number(f64::from_bits(u64::from_str_radix(bits, 16).unwrap()))
    };
    match canonical {
        Some(canonical) => json!({"outcome": "accept", "canonical": canonical}),
        None => reject(),
    }
}

/// Operation `json.read-integer` (§B.3).
fn json_read_integer(input: &Value) -> Value {
    match bf_json::integer(input["text"].as_str().unwrap()) {
        Some(value) => json!({"outcome": "accept", "value": value}),
        None => reject(),
    }
}

/// Input for `id.model-short` (§B.4.1): `{"repo": <string>}`.
fn repo_input(input: &Value) -> Result<(), Invalid> {
    one_key(input, "repo", Value::is_string)
}

/// Operation `id.parse-feature` (§B.4.3).
fn id_parse_feature(input: &Value) -> Value {
    match id::parse_feature(input["text"].as_str().unwrap()) {
        Ok(f) => {
            let models: Vec<Value> = f
                .models
                .iter()
                .map(|m| json!({"model_short": m.model_short, "rev7": m.rev7}))
                .collect();
            json!({
                "outcome": "accept",
                "models": models,
                "layer": f.site.layer,
                "hook": f.site.hook.as_str(),
                "arch": f.dict.arch.as_str(),
                "width": f.dict.width,
                "seed": f.dict.seed,
                "hash12": f.dict.hash12,
                "index": f.index,
            })
        }
        Err(IdError::Malformed(_)) => json!({"outcome": "reject", "reason": "malformed"}),
        Err(IdError::Unsupported(_)) => json!({"outcome": "reject", "reason": "unsupported"}),
    }
}

/// Operation `id.model-short` (§B.4.1).
fn id_model_short(input: &Value) -> Value {
    match id::model_short_from_repo(input["repo"].as_str().unwrap()) {
        Some(short) => json!({"outcome": "accept", "model_short": short}),
        None => reject(),
    }
}

/// Input for `id.rev7` (§B.4.1): `{"revision": <string>}`.
fn revision_input(input: &Value) -> Result<(), Invalid> {
    one_key(input, "revision", Value::is_string)
}

/// Operation `id.rev7` (§B.4.1).
fn id_rev7(input: &Value) -> Value {
    match id::rev7_from_revision(input["revision"].as_str().unwrap()) {
        Some(rev7) => json!({"outcome": "accept", "rev7": rev7}),
        None => reject(),
    }
}

/// Operation `id.parse-package-ref` (§B.4.5).
fn id_parse_package_ref(input: &Value) -> Value {
    match id::parse_package_ref(input["text"].as_str().unwrap()) {
        Some(r) => {
            json!({"outcome": "accept", "package": r.package, "version": r.version.to_string()})
        }
        None => reject(),
    }
}

type Operation = (fn(&Value) -> Result<(), Invalid>, fn(&Value) -> Value);

fn operation(op: &str) -> Option<Operation> {
    match op {
        "version.check" => Some((version_check_input, version_check)),
        "json.canonicalize" => Some((text_input, json_canonicalize)),
        "json.format-number" => Some((bits_input, json_format_number)),
        "json.read-integer" => Some((text_input, json_read_integer)),
        "id.parse-feature" => Some((text_input, id_parse_feature)),
        "id.model-short" => Some((repo_input, id_model_short)),
        "id.rev7" => Some((revision_input, id_rev7)),
        "id.parse-package-ref" => Some((text_input, id_parse_package_ref)),
        _ => None,
    }
}

/// Checks a parsed vector file's structure (§B.13), in the order the Python reference does.
fn validate(doc: &Value) -> Result<(Operation, &Vec<Value>), Invalid> {
    let shape = |m: String| ("shape", m);
    let Some(doc) = doc.as_object() else {
        return Err(shape("the top level must be an object".into()));
    };
    let keys: BTreeSet<&str> = doc.keys().map(String::as_str).collect();
    if keys != BTreeSet::from(["op", "vectors"]) {
        return Err(shape(
            "the top level must have exactly op and vectors".into(),
        ));
    }
    let op = doc["op"]
        .as_str()
        .ok_or_else(|| shape("op must be a string".into()))?;
    let vectors = doc["vectors"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| shape("vectors must be a non-empty array".into()))?;
    let operation =
        operation(op).ok_or_else(|| ("op", format!("operation {op} is not implemented")))?;
    let mut ids = BTreeSet::new();
    for vector in vectors {
        let vector = vector
            .as_object()
            .ok_or_else(|| shape("a vector must be an object".into()))?;
        let required = ["id", "rules", "input", "expected"];
        if !required.iter().all(|k| vector.contains_key(*k))
            || !vector
                .keys()
                .all(|k| required.contains(&k.as_str()) || k == "note")
        {
            return Err(shape(format!("a vector has keys {:?}", vector.keys())));
        }
        let id = vector["id"]
            .as_str()
            .ok_or_else(|| shape("id must be a string".into()))?;
        if !ids.insert(id) {
            return Err(("duplicate-id", format!("duplicate id {id}")));
        }
        let rules_ok = vector["rules"]
            .as_array()
            .is_some_and(|r| !r.is_empty() && r.iter().all(Value::is_string));
        if !rules_ok {
            return Err(shape(format!(
                "{id}: rules must be a non-empty array of strings"
            )));
        }
        if vector.get("note").is_some_and(|n| !n.is_string()) {
            return Err(shape(format!("{id}: note must be a string")));
        }
        (operation.0)(&vector["input"]).map_err(|(code, m)| (code, format!("{id}: {m}")))?;
    }
    Ok((operation, vectors))
}

#[test]
fn every_vector_matches() {
    let root = formats_dir("testdata");
    let mut files = Vec::new();
    json_files(&root, &mut files);
    assert!(!files.is_empty(), "no vector files under formats/testdata");

    let mut failures = Vec::new();
    let mut count = 0;
    for path in &files {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let doc = match load(&fs::read(path).unwrap()) {
            Ok(doc) => doc,
            Err((code, m)) => {
                failures.push(format!("{name}: invalid: {m} [{code}]"));
                continue;
            }
        };
        let ((_, run), vectors) = match validate(&doc) {
            Ok(v) => v,
            Err((code, m)) => {
                failures.push(format!("{name}: invalid: {m} [{code}]"));
                continue;
            }
        };
        for vector in vectors {
            let got = run(&vector["input"]);
            if got != vector["expected"] {
                failures.push(format!(
                    "{name}/{}: expected {}, got {got}",
                    vector["id"], vector["expected"]
                ));
            }
            count += 1;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("{count} vectors in {} files match", files.len());
}

/// Every identifier a vector accepts is the one way to write its value (§B.4), so writing it
/// back gives the same string. This checks the writers, which the vectors can't.
#[test]
fn every_accepted_identifier_is_written_back_unchanged() {
    let mut checked = 0;
    for (file, parse) in [
        (
            "id/parse-feature.json",
            (|t| id::parse_feature(t).ok().map(|f| f.to_string())) as fn(&str) -> Option<String>,
        ),
        ("id/package-ref.json", |t| {
            id::parse_package_ref(t).map(|r| r.to_string())
        }),
    ] {
        let doc = load(&fs::read(formats_dir("testdata").join(file)).unwrap()).unwrap();
        for vector in doc["vectors"].as_array().unwrap() {
            if vector["expected"]["outcome"] == "accept" {
                let text = vector["input"]["text"].as_str().unwrap();
                assert_eq!(
                    parse(text).as_deref(),
                    Some(text),
                    "{file}/{}",
                    vector["id"]
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
    println!("{checked} identifiers written back unchanged");
}

#[test]
fn every_invalid_file_is_rejected_for_the_reason_its_name_gives() {
    let root = formats_dir("invalid-vectors");
    let mut files = Vec::new();
    json_files(&root, &mut files);
    assert!(!files.is_empty(), "no files under formats/invalid-vectors");

    let mut failures = Vec::new();
    for path in &files {
        let name = path.strip_prefix(&root).unwrap().display().to_string();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let want = stem.split("--").next().unwrap();
        let bytes = fs::read(path).unwrap();
        match load(&bytes).and_then(|doc| validate(&doc).map(|_| ())) {
            Ok(()) => failures.push(format!(
                "{name}: accepted, but it should be rejected as {want}"
            )),
            Err((code, _)) if code == want => {}
            Err((code, m)) => failures.push(format!("{name}: rejected as {code}, not {want}: {m}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!("{} invalid files rejected", files.len());
}

/// Not a conformance check: computes operations on inputs a person chooses, so the results can
/// be compared with another implementation's (`docs/pilots/`). `BF_COMPUTE_IN` names a file
/// `{"op": OP, "inputs": [...]}`, read as vector files are; `BF_COMPUTE_OUT` names the file to
/// write, a JSON array holding one result per input: the operation's result, or
/// `{"invalid_input": true}` for an input that isn't valid input for `OP`. Run with
/// `cargo test -p brightfield-formats --test conformance -- --ignored compute`.
#[test]
#[ignore = "run on demand, with BF_COMPUTE_IN and BF_COMPUTE_OUT set"]
fn compute() {
    let input = std::env::var("BF_COMPUTE_IN").expect("BF_COMPUTE_IN");
    let output = std::env::var("BF_COMPUTE_OUT").expect("BF_COMPUTE_OUT");
    let doc = load(&fs::read(&input).unwrap()).unwrap_or_else(|(code, m)| panic!("{m} [{code}]"));
    let op = doc["op"].as_str().expect("op must be a string");
    let (valid, run) = operation(op).unwrap_or_else(|| panic!("operation {op} is not implemented"));
    let results: Vec<Value> = doc["inputs"]
        .as_array()
        .expect("inputs must be an array")
        .iter()
        .map(|i| match valid(i) {
            Ok(()) => run(i),
            Err(_) => json!({"invalid_input": true}),
        })
        .collect();
    fs::write(&output, serde_json::to_string(&results).unwrap()).unwrap();
    println!("{} results written to {output}", results.len());
}
