//! Runs every conformance vector in `formats/testdata/` (SPEC.md §B.13) against this crate,
//! and checks that every file in `formats/invalid-vectors/` is rejected for the reason its name
//! gives. `scripts/conformance/check.py` does both with the Python reference. For a file with
//! one defect, both give the same reason code; a file with several may be rejected for any of
//! them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use brightfield_formats::comparability;
use brightfield_formats::dict::{self, EncoderError, HashedTensor, Objective, TensorInfo};
use brightfield_formats::files::{self, Entry, Kind};
use brightfield_formats::id::{self, Arch, FeatureParts, IdError, ModelSource};
use brightfield_formats::json as bf_json;
use brightfield_formats::provenance;
use brightfield_formats::synth::{self, ConfigError};
use brightfield_formats::version::{self, FormatVersion, VersionError};
use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value, json};

/// §B.13; the top-level object is depth 1.
const MAX_DEPTH: usize = 32;

/// `formats/<name>` in the repository, or under `BF_FORMATS_DIR` when it is set, so candidate
/// vector files can be run before they are added.
fn formats_dir(name: &str) -> PathBuf {
    std::env::var_os("BF_FORMATS_DIR")
        .map_or_else(
            || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../formats"),
            PathBuf::from,
        )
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

/// §B.13: a rule ID is two or more segments joined by `.`, each of lowercase ASCII letters and
/// digits with single hyphens between words.
fn is_rule_id(s: &str) -> bool {
    let segment = |seg: &str| {
        !seg.is_empty()
            && seg.split('-').all(|word| {
                !word.is_empty()
                    && word
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            })
    };
    s.split('.').count() >= 2 && s.split('.').all(segment)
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
                "hash_scheme": f.dict.scheme,
                "hash12": f.dict.hash12,
                "index": f.index,
            })
        }
        Err(e) => id_reject(&e),
    }
}

fn id_reject(e: &IdError) -> Value {
    match e {
        IdError::Malformed(_) => json!({"outcome": "reject", "reason": "malformed"}),
        IdError::Unsupported(_) => json!({"outcome": "reject", "reason": "unsupported"}),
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

/// The largest integer in JSON, 2^53 − 1 (rule `json.integer`).
const MAX_INTEGER: u64 = (1 << 53) - 1;

fn is_hash(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

fn up_to_max(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| *n <= MAX_INTEGER)
}

/// Valid input for `id.model-ref` (§B.4.1): `kind` and exactly the keys of that kind.
fn model_ref_input(input: &Value) -> Result<(), Invalid> {
    let keys: &[&str] = match input["kind"].as_str() {
        Some("hub") => &["kind", "repo", "revision", "alias"],
        Some("local") => &["kind", "name", "local_weights_hash"],
        Some("planted") => &["kind", "package", "case_id", "model", "local_weights_hash"],
        Some("synthetic") => &["kind", "package", "case_id", "generator_hash"],
        _ => return bad_input("kind must be hub, local, planted or synthetic"),
    };
    let o = exact_keys(input, keys)?;
    for (k, v) in o {
        let ok = match k.as_str() {
            "local_weights_hash" | "generator_hash" => is_hash(v),
            "alias" => v.is_null() || v.is_string(),
            _ => v.is_string(),
        };
        if !ok {
            return bad_input(&format!("{k} has the wrong form"));
        }
    }
    Ok(())
}

/// Operation `id.model-ref` (§B.4.1).
fn id_model_ref(input: &Value) -> Value {
    let s = |k: &str| input[k].as_str().unwrap();
    let source = match s("kind") {
        "hub" => ModelSource::Hub {
            repo: s("repo"),
            revision: s("revision"),
            alias: input["alias"].as_str(),
        },
        "local" => ModelSource::Local {
            name: s("name"),
            local_weights_hash: s("local_weights_hash"),
        },
        "planted" => ModelSource::Planted {
            package: s("package"),
            case_id: s("case_id"),
            model: s("model"),
            local_weights_hash: s("local_weights_hash"),
        },
        _ => ModelSource::Synthetic {
            package: s("package"),
            case_id: s("case_id"),
            generator_hash: s("generator_hash"),
        },
    };
    match id::model_identity(&source) {
        Some(m) => json!({
            "outcome": "accept",
            "model_ref": m.model_ref.to_string(),
            "model_short": m.model_ref.model_short,
            "rev7": m.model_ref.rev7,
            "model_repo": m.model_repo,
            "model_revision": m.model_revision,
        }),
        None => reject(),
    }
}

/// Valid input for `id.dict-id` (§B.4.2).
fn dict_id_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["arch", "width", "seed", "weights_hash"])?;
    let ok = o["arch"].as_str().and_then(Arch::from_name).is_some()
        && count(&o["width"]).is_some()
        && up_to_max(&o["seed"]).is_some()
        && is_hash(&o["weights_hash"]);
    if ok {
        Ok(())
    } else {
        bad_input("arch, width, seed or weights_hash has the wrong form")
    }
}

/// Operation `id.dict-id` (§B.4.2).
fn id_dict_id(input: &Value) -> Value {
    let dict = id::dict_id(
        Arch::from_name(input["arch"].as_str().unwrap()).unwrap(),
        input["width"].as_u64().unwrap(),
        input["seed"].as_u64().unwrap(),
        input["weights_hash"].as_str().unwrap(),
    );
    json!({"outcome": "accept", "dict_id": dict.to_string()})
}

/// Valid input for `id.check-collisions` (§B.4.2).
fn check_collisions_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["dictionaries"])?;
    let ok = o["dictionaries"].as_array().is_some_and(|a| {
        a.iter().all(|d| {
            d.as_object().is_some_and(|m| {
                m.len() == 2
                    && m.get("dict_id").is_some_and(Value::is_string)
                    && m.get("weights_hash").is_some_and(is_hash)
            })
        })
    });
    if ok {
        Ok(())
    } else {
        bad_input("dictionaries must be an array of {dict_id, weights_hash}")
    }
}

/// Operation `id.check-collisions` (§B.4.2).
fn id_check_collisions(input: &Value) -> Value {
    let pairs: Vec<(&str, &str)> = input["dictionaries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["dict_id"].as_str().unwrap(),
                d["weights_hash"].as_str().unwrap(),
            )
        })
        .collect();
    if id::any_collide(&pairs) {
        reject()
    } else {
        json!({"outcome": "accept"})
    }
}

/// Valid input for `id.format-feature` (§B.4.3).
fn format_feature_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(
        input,
        &[
            "models",
            "layer",
            "hook",
            "arch",
            "width",
            "seed",
            "hash_scheme",
            "hash12",
            "index",
        ],
    )?;
    let models_ok = o["models"].as_array().is_some_and(|a| {
        a.iter().all(|m| {
            m.as_object().is_some_and(|m| {
                m.len() == 2
                    && m.get("model_short").is_some_and(Value::is_string)
                    && m.get("rev7").is_some_and(Value::is_string)
            })
        })
    });
    let ok = models_ok
        && ["hook", "arch", "hash12"].iter().all(|k| o[*k].is_string())
        && ["layer", "width", "seed", "hash_scheme"]
            .iter()
            .all(|k| up_to_max(&o[*k]).is_some())
        && (o["index"].is_null() || up_to_max(&o["index"]).is_some());
    if ok {
        Ok(())
    } else {
        bad_input("a part has the wrong form")
    }
}

/// Operation `id.format-feature` (§B.4.3).
fn id_format_feature(input: &Value) -> Value {
    let s = |k: &str| input[k].as_str().unwrap().to_owned();
    let n = |k: &str| input[k].as_u64().unwrap();
    let parts = FeatureParts {
        models: input["models"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                (
                    m["model_short"].as_str().unwrap().to_owned(),
                    m["rev7"].as_str().unwrap().to_owned(),
                )
            })
            .collect(),
        layer: n("layer"),
        hook: s("hook"),
        arch: s("arch"),
        width: n("width"),
        seed: n("seed"),
        scheme: n("hash_scheme"),
        hash12: s("hash12"),
        index: input["index"].as_u64(),
    };
    match id::format_feature(&parts) {
        Ok(text) => json!({"outcome": "accept", "text": text}),
        Err(e) => id_reject(&e),
    }
}

/// Valid input for `id.resolve-short` (§B.4.3): `binding` is null or a dictionary reference
/// that `id.parse-feature` accepts.
fn resolve_short_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["binding", "text"])?;
    let binding_ok = match &o["binding"] {
        Value::Null => true,
        Value::String(b) => id::parse_feature(b).is_ok_and(|f| f.index.is_none()),
        _ => false,
    };
    if binding_ok && o["text"].is_string() {
        Ok(())
    } else {
        bad_input("binding must be null or an accepted dictionary reference, text a string")
    }
}

/// Operation `id.resolve-short` (§B.4.3).
fn id_resolve_short(input: &Value) -> Value {
    let Some(binding) = input["binding"].as_str() else {
        return reject();
    };
    let binding = id::parse_feature(binding).unwrap();
    match id::resolve_short(&binding, input["text"].as_str().unwrap()) {
        Some(f) => json!({"outcome": "accept", "feature": f.to_string()}),
        None => reject(),
    }
}

fn bad_input<T>(m: &str) -> Result<T, Invalid> {
    Err(("input", m.to_owned()))
}

/// An object with exactly the keys `keys`.
fn exact_keys<'a>(input: &'a Value, keys: &[&str]) -> Result<&'a Map<String, Value>, Invalid> {
    match input.as_object() {
        Some(o) if o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)) => Ok(o),
        _ => bad_input(&format!(
            "input must be an object with exactly the keys {keys:?}"
        )),
    }
}

fn integer_in(v: &Value, lo: i64, hi: i64) -> Option<i64> {
    v.as_i64().filter(|i| (lo..=hi).contains(i))
}

fn count(v: &Value) -> Option<u64> {
    v.as_u64().filter(|n| (1..=MAX_INTEGER).contains(n))
}

/// A `tensors` object of `dict.check-tensors` and `synth.check`: names mapping to
/// `{"dtype": <string>, "shape": [<integer from 0 to 2^53 − 1>, …]}`.
fn tensor_infos(v: &Value) -> Result<Vec<TensorInfo>, Invalid> {
    let Some(object) = v.as_object() else {
        return bad_input("tensors must be an object");
    };
    object
        .iter()
        .map(|(name, t)| {
            let t = exact_keys(t, &["dtype", "shape"])?;
            let dtype = t["dtype"].as_str();
            let shape: Option<Vec<u64>> = t["shape"].as_array().and_then(|dims| {
                dims.iter()
                    .map(|d| d.as_u64().filter(|d| *d <= MAX_INTEGER))
                    .collect()
            });
            match (dtype, shape) {
                (Some(dtype), Some(shape)) => Ok(TensorInfo {
                    name: name.clone(),
                    dtype: dtype.to_owned(),
                    shape,
                }),
                _ => bad_input("a tensor needs a string dtype and a shape of integers"),
            }
        })
        .collect()
}

/// Valid input for `dict.check-tensors` (§B.6.3).
fn check_tensors_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(
        input,
        &["arch", "objective", "width", "d_in", "d_out", "tensors"],
    )?;
    if o["arch"].as_str().and_then(Arch::from_name).is_none() {
        return bad_input("arch must be one of the four arch values");
    }
    if o["objective"]
        .as_str()
        .and_then(Objective::from_name)
        .is_none()
    {
        return bad_input("objective must be one of the four objective values");
    }
    if !["width", "d_in", "d_out"]
        .iter()
        .all(|k| count(&o[*k]).is_some())
    {
        return bad_input("width, d_in and d_out must be integers from 1 to 2^53 − 1");
    }
    tensor_infos(&o["tensors"]).map(|_| ())
}

/// Operation `dict.check-tensors` (§B.6.3).
fn dict_check_tensors(input: &Value) -> Value {
    let ok = dict::tensors_ok(
        Arch::from_name(input["arch"].as_str().unwrap()).unwrap(),
        Objective::from_name(input["objective"].as_str().unwrap()).unwrap(),
        input["width"].as_u64().unwrap(),
        input["d_in"].as_u64().unwrap(),
        input["d_out"].as_u64().unwrap(),
        &tensor_infos(&input["tensors"]).unwrap(),
    );
    if ok {
        json!({"outcome": "accept"})
    } else {
        reject()
    }
}

/// Valid input for `dict.check-encoder` (§B.6.3).
fn check_encoder_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["text", "width"])?;
    if !o["text"].is_string() || count(&o["width"]).is_none() {
        return bad_input("text must be a string and width an integer from 1 to 2^53 − 1");
    }
    Ok(())
}

/// Operation `dict.check-encoder` (§B.6.3).
fn dict_check_encoder(input: &Value) -> Value {
    match dict::parse_encoder(
        input["text"].as_str().unwrap(),
        input["width"].as_u64().unwrap(),
    ) {
        Ok((_, canonical)) => json!({"outcome": "accept", "canonical": canonical}),
        Err(EncoderError::Malformed(_)) => json!({"outcome": "reject", "reason": "malformed"}),
        Err(EncoderError::Unsupported(_)) => {
            json!({"outcome": "reject", "reason": "unsupported"})
        }
    }
}

fn bytes_from_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// Valid input for `dict.weights-hash` (§B.4.2).
fn weights_hash_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["encoder", "tensors"])?;
    if !o["encoder"].is_object() {
        return bad_input("encoder must be an object");
    }
    hashed_tensors_input(&o["tensors"])
}

/// A `tensors` array of `dict.weights-hash` and `id.generator-hash`: objects with exactly the
/// keys `name`, `dtype` (`F32` or `BF16`), `shape` and `data`, no two with the same name.
fn hashed_tensors_input(tensors: &Value) -> Result<(), Invalid> {
    let Some(tensors) = tensors.as_array() else {
        return bad_input("tensors must be an array");
    };
    let mut names = BTreeSet::new();
    for t in tensors {
        let t = exact_keys(t, &["name", "dtype", "shape", "data"])?;
        let size = match t["dtype"].as_str() {
            Some("F32") => 4,
            Some("BF16") => 2,
            _ => return bad_input("dtype must be F32 or BF16"),
        };
        let Some(name) = t["name"].as_str() else {
            return bad_input("name must be a string");
        };
        if !names.insert(name) {
            return bad_input("two tensors have the same name");
        }
        // Every dimension is read before multiplying, so a 0 anywhere gives 0 elements even when
        // the dimensions before it overflow a u64.
        let dims: Option<Vec<u64>> = t["shape"].as_array().and_then(|dims| {
            dims.iter()
                .map(|d| d.as_u64().filter(|d| *d <= MAX_INTEGER))
                .collect()
        });
        let elements = dims.and_then(|dims| {
            if dims.contains(&0) {
                Some(0)
            } else {
                dims.iter().try_fold(1u64, |n, d| n.checked_mul(*d))
            }
        });
        let data = t["data"].as_str().and_then(bytes_from_hex);
        match (elements, data) {
            (Some(n), Some(data)) if n.checked_mul(size) == Some(data.len() as u64) => {}
            _ => return bad_input("data must be lowercase hex of the shape's size"),
        }
    }
    Ok(())
}

/// The tensors of an input `hashed_tensors_input` accepted: name, dtype, shape and bytes.
fn owned_tensors(tensors: &Value) -> Vec<(String, String, Vec<u64>, Vec<u8>)> {
    tensors
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_owned(),
                t["dtype"].as_str().unwrap().to_owned(),
                t["shape"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| d.as_u64().unwrap())
                    .collect(),
                bytes_from_hex(t["data"].as_str().unwrap()).unwrap(),
            )
        })
        .collect()
}

fn borrowed(owned: &[(String, String, Vec<u64>, Vec<u8>)]) -> Vec<HashedTensor<'_>> {
    owned
        .iter()
        .map(|(name, dtype, shape, data)| HashedTensor {
            name,
            dtype,
            shape,
            data,
        })
        .collect()
}

/// Operation `dict.weights-hash` (§B.4.2).
fn dict_weights_hash(input: &Value) -> Value {
    let encoder = bf_json::canonicalize(&input["encoder"].to_string()).unwrap();
    let owned = owned_tensors(&input["tensors"]);
    let hash = dict::hex(&dict::weights_hash(&borrowed(&owned), &encoder));
    json!({"outcome": "accept", "weights_hash": hash, "hash12": &hash[..12]})
}

/// Valid input for `id.generator-hash` (§B.4.1).
fn generator_hash_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["text", "tensors"])?;
    if !o["text"].is_string() {
        return bad_input("text must be a string");
    }
    hashed_tensors_input(&o["tensors"])
}

/// Operation `id.generator-hash` (§B.4.1).
fn id_generator_hash(input: &Value) -> Value {
    let owned = owned_tensors(&input["tensors"]);
    match synth::generator_hash(input["text"].as_str().unwrap(), &borrowed(&owned)) {
        Ok(hash) => {
            let hash = dict::hex(&hash);
            json!({"outcome": "accept", "generator_hash": hash, "rev7": &hash[..7]})
        }
        Err(_) => reject(),
    }
}

/// A directory in an operation's input (§B.3): entries with their bytes, for files.
fn directory(input: &Value) -> Result<Vec<(Entry, Vec<u8>)>, Invalid> {
    let o = exact_keys(input, &["entries"])?;
    let Some(items) = o["entries"].as_array() else {
        return bad_input("entries must be an array");
    };
    let mut out = Vec::new();
    let mut kinds: BTreeMap<String, (Kind, bool)> = BTreeMap::new();
    for item in items {
        let Some(map) = item.as_object() else {
            return bad_input("an entry must be an object");
        };
        let kind = match map.get("kind").and_then(Value::as_str) {
            Some("file") => Kind::File,
            Some("directory") => Kind::Directory,
            Some("missing") => Kind::Missing,
            Some("other") => Kind::Other,
            _ => return bad_input("kind must be file, directory, missing or other"),
        };
        let keys: &[&str] = if kind == Kind::File {
            &["path", "kind", "link", "data"]
        } else {
            &["path", "kind", "link"]
        };
        exact_keys(item, keys)?;
        let Some(path) = map["path"].as_str() else {
            return bad_input("path must be a string");
        };
        if path
            .split('/')
            .any(|name| name.is_empty() || name == "." || name == "..")
        {
            return bad_input("each name in a path is non-empty and neither . nor ..");
        }
        let Some(link) = map["link"].as_bool() else {
            return bad_input("link must be a boolean");
        };
        if kind == Kind::Missing && !link {
            return bad_input("a missing entry is a link");
        }
        let data = if kind == Kind::File {
            match map["data"].as_str().and_then(bytes_from_hex) {
                Some(data) => data,
                None => return bad_input("data must be lowercase hex"),
            }
        } else {
            Vec::new()
        };
        if kinds.insert(path.to_owned(), (kind, link)).is_some() {
            return bad_input("two entries have the same path");
        }
        let entry = Entry {
            path: path.as_bytes().to_vec(),
            kind,
            link,
        };
        out.push((entry, data));
    }
    for path in kinds.keys() {
        if let Some((parent, _)) = path.rsplit_once('/')
            && kinds.get(parent) != Some(&(Kind::Directory, false))
        {
            return bad_input("an entry's parent is an entry of kind directory that isn't a link");
        }
    }
    Ok(out)
}

fn directory_input(input: &Value) -> Result<(), Invalid> {
    directory(input).map(|_| ())
}

/// The file-set hash of the entries `chosen` picked, or `None` when it refused them.
fn hash_chosen(
    dir: &[(Entry, Vec<u8>)],
    chosen: Result<Vec<usize>, files::Refused>,
) -> Option<String> {
    let chosen = chosen.ok()?;
    let digests: Vec<[u8; 32]> = chosen
        .iter()
        .map(|&i| <sha2::Sha256 as sha2::Digest>::digest(&dir[i].1).into())
        .collect();
    let items: Vec<(&[u8], u64, [u8; 32])> = chosen
        .iter()
        .zip(&digests)
        .map(|(&i, d)| (dir[i].0.path.as_slice(), dir[i].1.len() as u64, *d))
        .collect();
    Some(dict::hex(&files::file_set_hash(&items)))
}

/// Operation `id.local-weights-hash` (§B.4.1).
fn id_local_weights_hash(input: &Value) -> Value {
    let dir = directory(input).unwrap();
    let entries: Vec<Entry> = dir.iter().map(|(e, _)| e.clone()).collect();
    match hash_chosen(&dir, files::local_files(&entries)) {
        Some(hash) => json!({"outcome": "accept", "local_weights_hash": hash, "rev7": &hash[..7]}),
        None => reject(),
    }
}

/// Operation `output.content-hash` (§B.5).
fn output_content_hash(input: &Value) -> Value {
    let dir = directory(input).unwrap();
    let entries: Vec<Entry> = dir.iter().map(|(e, _)| e.clone()).collect();
    match hash_chosen(&dir, files::content_files(&entries)) {
        Some(hash) => json!({"outcome": "accept", "content_hash": hash}),
        None => reject(),
    }
}

/// Operation `comparability.tokenizer-hash` (§B.9).
fn comparability_tokenizer_hash(input: &Value) -> Value {
    match comparability::tokenizer_hash(input["text"].as_str().unwrap()) {
        Ok(hash) => json!({"outcome": "accept", "tokenizer_hash": dict::hex(&hash)}),
        Err(_) => reject(),
    }
}

/// Operation `provenance.config-hash` (§B.7).
fn provenance_config_hash(input: &Value) -> Value {
    match provenance::config_hash(input["text"].as_str().unwrap()) {
        Ok(hash) => json!({"outcome": "accept", "config_hash": dict::hex(&hash)}),
        Err(_) => reject(),
    }
}

fn small_ints(v: &Value, len: usize) -> Option<Vec<i64>> {
    let items = v.as_array().filter(|a| a.len() == len)?;
    items.iter().map(|i| integer_in(i, -64, 64)).collect()
}

/// The parts of a `dict.encode` input, or why it isn't valid input (§B.6.3).
#[allow(clippy::type_complexity)]
fn encode_parts(
    input: &Value,
) -> Result<
    (
        dict::Encoder,
        Vec<Vec<i64>>,
        Vec<i64>,
        Vec<i64>,
        Vec<i64>,
        Vec<i64>,
    ),
    Invalid,
> {
    let Some(o) = input.as_object() else {
        return bad_input("input must be an object");
    };
    let w_enc = o.get("W_enc").and_then(Value::as_array);
    let d_in = w_enc.map_or(0, Vec::len);
    let width = o.get("b_enc").and_then(Value::as_array).map_or(0, Vec::len);
    if !(1..=16).contains(&d_in) || !(1..=16).contains(&width) {
        return bad_input("d_in and width must be from 1 to 16");
    }
    let Some(encoder) = o.get("encoder").filter(|e| e.is_object()) else {
        return bad_input("encoder must be an object");
    };
    let Ok((encoder, _)) = dict::parse_encoder(&encoder.to_string(), width as u64) else {
        return bad_input("dict.check-encoder must accept encoder");
    };
    let threshold_len = match encoder.arch {
        Arch::JumpRelu => Some(width),
        Arch::BatchTopK => Some(1),
        Arch::Relu | Arch::TopK => None,
    };
    let mut keys = vec!["encoder", "W_enc", "b_enc", "b_dec", "x"];
    if threshold_len.is_some() {
        keys.push("threshold");
    }
    exact_keys(input, &keys)?;
    let rows: Option<Vec<Vec<i64>>> = w_enc
        .unwrap()
        .iter()
        .map(|r| small_ints(r, width))
        .collect();
    let threshold = match threshold_len {
        Some(n) => small_ints(&o["threshold"], n),
        None => Some(Vec::new()),
    };
    match (
        rows,
        small_ints(&o["b_enc"], width),
        small_ints(&o["b_dec"], d_in),
        threshold,
        small_ints(&o["x"], d_in),
    ) {
        (Some(w), Some(b_enc), Some(b_dec), Some(t), Some(x)) => {
            Ok((encoder, w, b_enc, b_dec, t, x))
        }
        _ => bad_input("every array must have its length and integers from -64 to 64"),
    }
}

/// Valid input for `dict.encode` (§B.6.3).
fn encode_input(input: &Value) -> Result<(), Invalid> {
    encode_parts(input).map(|_| ())
}

/// Operation `dict.encode` (§B.6.3).
fn dict_encode(input: &Value) -> Value {
    let (encoder, w, b_enc, b_dec, threshold, x) = encode_parts(input).unwrap();
    let a = dict::encode(&encoder, &w, &b_enc, &b_dec, &threshold, &x);
    json!({"outcome": "accept", "activations": a})
}

/// Valid input for `synth.check` (§B.12.4).
fn synth_check_input(input: &Value) -> Result<(), Invalid> {
    let o = exact_keys(input, &["text", "tensors"])?;
    if !o["text"].is_string() {
        return bad_input("text must be a string");
    }
    tensor_infos(&o["tensors"]).map(|_| ())
}

/// Operation `synth.check` (§B.12.4).
fn synth_check(input: &Value) -> Value {
    match synth::parse_config(input["text"].as_str().unwrap()) {
        Err(ConfigError::Malformed(_)) => json!({"outcome": "reject", "reason": "malformed"}),
        Err(ConfigError::Unsupported(_)) => {
            json!({"outcome": "reject", "reason": "unsupported"})
        }
        Ok(config) => {
            if synth::tensors_ok(&config, &tensor_infos(&input["tensors"]).unwrap()) {
                json!({"outcome": "accept"})
            } else {
                json!({"outcome": "reject", "reason": "malformed"})
            }
        }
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
        "id.model-ref" => Some((model_ref_input, id_model_ref)),
        "id.dict-id" => Some((dict_id_input, id_dict_id)),
        "id.check-collisions" => Some((check_collisions_input, id_check_collisions)),
        "id.format-feature" => Some((format_feature_input, id_format_feature)),
        "id.resolve-short" => Some((resolve_short_input, id_resolve_short)),
        "dict.check-tensors" => Some((check_tensors_input, dict_check_tensors)),
        "dict.check-encoder" => Some((check_encoder_input, dict_check_encoder)),
        "dict.weights-hash" => Some((weights_hash_input, dict_weights_hash)),
        "dict.encode" => Some((encode_input, dict_encode)),
        "synth.check" => Some((synth_check_input, synth_check)),
        "id.local-weights-hash" => Some((directory_input, id_local_weights_hash)),
        "id.generator-hash" => Some((generator_hash_input, id_generator_hash)),
        "output.content-hash" => Some((directory_input, output_content_hash)),
        "comparability.tokenizer-hash" => Some((text_input, comparability_tokenizer_hash)),
        "provenance.config-hash" => Some((text_input, provenance_config_hash)),
        _ => None,
    }
}

/// Checks a parsed vector file's structure (§B.13). Each invalid file has one defect, so the order
/// of the checks doesn't change its reason; the Python reference checks in its own order.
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
            .is_some_and(|r| !r.is_empty() && r.iter().all(|r| r.as_str().is_some_and(is_rule_id)));
        if !rules_ok {
            return Err(shape(format!(
                "{id}: rules must be a non-empty array of rule IDs"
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
