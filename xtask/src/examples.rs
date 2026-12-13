//! `cargo xtask examples`: every model reference, dictionary ID and dictionary reference
//! written in SPEC.md outside its changelogs is computed from a fixture in
//! `formats/spec-examples.json`, with `brightfield-formats`, and every fixture is used.
//!
//! A model fixture gives a Hub repository and revision; its model reference is computed with
//! rules `id.model-short-from-repo` and `id.rev7-from-revision`. A dictionary fixture gives a
//! dictionary reference and the dictionary it names: its tensors, each filled with one value,
//! and its `encoder`. The dictionary ID is computed from their weights hash (§B.4.2), and the
//! reference's models must be model fixtures. A feature ID is checked through its dictionary
//! reference. A dictionary ID with no hash-scheme part is reported, whatever its fixture.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use brightfield_formats::dict::{self, HashedTensor, Objective, TensorInfo};
use brightfield_formats::id::{self, Arch, ModelSource};
use regex::Regex;
use serde_json::Value;

use crate::spec::Spec;

pub const FIXTURES: &str = "formats/spec-examples.json";

const MODEL_REF: &str = r"[a-z0-9][a-z0-9.-]*@[0-9a-f]{7}";
const DICT_ID: &str = r"[a-z][a-z0-9]*-[0-9]+k?-s[0-9]+-h[0-9]+-[0-9a-f]{12}";

pub fn run(root: &Path, spec: &Spec) -> Vec<String> {
    match fs::read_to_string(root.join(FIXTURES)) {
        Ok(text) => check(spec, &text),
        Err(e) => vec![format!("{FIXTURES}: {e}")],
    }
}

/// The tensors a dictionary of this `arch` and `objective` holds (rule `dict.tensors`), each
/// element `fill`, as `(name, shape, data)`.
fn tensors(
    arch: Arch,
    objective: Objective,
    width: u64,
    d_in: u64,
    d_out: u64,
    fill: f32,
    bf16: bool,
) -> Vec<(String, Vec<u64>, Vec<u8>)> {
    let mut shapes: Vec<(&str, Vec<u64>)> = match objective {
        Objective::Crosscode => vec![
            ("W_enc", vec![2 * d_in, width]),
            ("b_enc", vec![width]),
            ("W_dec.A", vec![width, d_out]),
            ("W_dec.B", vec![width, d_out]),
            ("b_dec.A", vec![d_out]),
            ("b_dec.B", vec![d_out]),
        ],
        _ => vec![
            ("W_enc", vec![d_in, width]),
            ("b_enc", vec![width]),
            ("W_dec", vec![width, d_out]),
            ("b_dec", vec![d_out]),
        ],
    };
    match arch {
        Arch::JumpRelu => shapes.push(("threshold", vec![width])),
        Arch::BatchTopK => shapes.push(("threshold", vec![1])),
        Arch::Relu | Arch::TopK => {}
    }
    let element: Vec<u8> = if bf16 {
        ((fill.to_bits() >> 16) as u16).to_le_bytes().to_vec()
    } else {
        fill.to_le_bytes().to_vec()
    };
    shapes
        .into_iter()
        .map(|(name, shape)| {
            let n: u64 = shape.iter().product();
            let data = element.repeat(n as usize);
            (name.to_owned(), shape, data)
        })
        .collect()
}

/// The dictionary ID a dictionary fixture computes to, or why it can't be computed.
fn computed_dict_id(f: &Value, parsed: &id::FeatureId) -> Result<String, String> {
    let get = |k: &str| f.get(k).ok_or_else(|| format!("no {k}"));
    let objective = get("objective")?
        .as_str()
        .and_then(Objective::from_name)
        .ok_or("objective is not one of §B.6.3's")?;
    let size = |k: &str| {
        get(k)?
            .as_u64()
            .filter(|n| (1..=16).contains(n))
            .ok_or_else(|| format!("{k} must be an integer from 1 to 16"))
    };
    let (d_in, d_out) = (size("d_in")?, size("d_out")?);
    let dtype = get("dtype")?.as_str().unwrap_or_default();
    if dtype != "F32" && dtype != "BF16" {
        return Err("dtype must be F32 or BF16".into());
    }
    let fill = get("fill")?.as_i64().ok_or("fill must be an integer")? as f32;
    let encoder_text = serde_json::to_string(get("encoder")?).unwrap();
    let width = parsed.dict.width;
    let (encoder, canonical) =
        dict::parse_encoder(&encoder_text, width).map_err(|e| format!("encoder: {e:?}"))?;
    if encoder.arch != parsed.dict.arch {
        return Err("the encoder's arch differs from the reference's".into());
    }
    let owned = tensors(
        parsed.dict.arch,
        objective,
        width,
        d_in,
        d_out,
        fill,
        dtype == "BF16",
    );
    let infos: Vec<TensorInfo> = owned
        .iter()
        .map(|(name, shape, _)| TensorInfo {
            name: name.clone(),
            dtype: dtype.to_owned(),
            shape: shape.clone(),
        })
        .collect();
    if !dict::tensors_ok(parsed.dict.arch, objective, width, d_in, d_out, &infos) {
        return Err("the tensors break rule dict.tensors".into());
    }
    let hashed: Vec<HashedTensor<'_>> = owned
        .iter()
        .map(|(name, shape, data)| HashedTensor {
            name,
            dtype,
            shape,
            data,
        })
        .collect();
    let hash = dict::hex(&dict::weights_hash(&hashed, &canonical));
    Ok(id::dict_id(parsed.dict.arch, width, parsed.dict.seed, &hash).to_string())
}

pub fn check(spec: &Spec, fixtures: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let doc: Value = match serde_json::from_str(fixtures) {
        Ok(doc) => doc,
        Err(e) => return vec![format!("{FIXTURES}: {e}")],
    };
    let list = |k: &str| doc[k].as_array().cloned().unwrap_or_default();

    let mut models = BTreeSet::new();
    for (i, m) in list("models").iter().enumerate() {
        let (Some(model_ref), Some(repo), Some(revision)) = (
            m["model_ref"].as_str(),
            m["repo"].as_str(),
            m["revision"].as_str(),
        ) else {
            errors.push(format!(
                "{FIXTURES}: model {i} needs model_ref, repo and revision"
            ));
            continue;
        };
        let computed = id::model_identity(&ModelSource::Hub {
            repo,
            revision,
            alias: None,
        })
        .map(|m| m.model_ref.to_string());
        if computed.as_deref() != Some(model_ref) {
            errors.push(format!(
                "{FIXTURES}: model {model_ref} computes to {computed:?}"
            ));
        }
        models.insert(model_ref.to_owned());
    }

    let mut references = BTreeSet::new();
    let mut dict_ids = BTreeSet::new();
    for (i, f) in list("dictionaries").iter().enumerate() {
        let Some(reference) = f["reference"].as_str() else {
            errors.push(format!("{FIXTURES}: dictionary {i} has no reference"));
            continue;
        };
        let parsed = match id::parse_feature(reference) {
            Ok(p) if p.index.is_none() => p,
            _ => {
                errors.push(format!(
                    "{FIXTURES}: {reference} is not a dictionary reference"
                ));
                continue;
            }
        };
        for m in &parsed.models {
            if !models.contains(&m.to_string()) {
                errors.push(format!(
                    "{FIXTURES}: {reference} names {m}, which is not a model fixture"
                ));
            }
        }
        match computed_dict_id(f, &parsed) {
            Ok(computed) if computed == parsed.dict.to_string() => {}
            Ok(computed) => errors.push(format!(
                "{FIXTURES}: {reference} computes to dictionary ID {computed}"
            )),
            Err(e) => errors.push(format!("{FIXTURES}: {reference}: {e}")),
        }
        if !dict_ids.insert(parsed.dict.to_string()) {
            errors.push(format!(
                "{FIXTURES}: dictionary ID {} is in two fixtures",
                parsed.dict
            ));
        }
        references.insert(reference.to_owned());
    }

    let reference_re = Regex::new(&format!(
        r"{MODEL_REF}(?:~{MODEL_REF})?/[0-9]+\.[a-z][a-z0-9_]*/{DICT_ID}"
    ))
    .unwrap();
    let dict_id_re = Regex::new(DICT_ID).unwrap();
    let model_re = Regex::new(&format!(r"{MODEL_REF}\b")).unwrap();
    let unmarked_re = Regex::new(r"[a-z][a-z0-9]*-[0-9]+k?-s[0-9]+-[0-9a-f]{12}\b").unwrap();
    let mut used = BTreeSet::new();
    for (line, text) in spec.current() {
        for m in unmarked_re.find_iter(text) {
            errors.push(format!(
                "SPEC.md:{line}: dictionary ID {} has no hash-scheme part",
                m.as_str()
            ));
        }
        for m in reference_re.find_iter(text) {
            if references.contains(m.as_str()) {
                used.insert(m.as_str().to_owned());
            } else {
                errors.push(format!(
                    "SPEC.md:{line}: {} is not a dictionary fixture's reference in {FIXTURES}",
                    m.as_str()
                ));
            }
        }
        for m in dict_id_re.find_iter(text) {
            if dict_ids.contains(m.as_str()) {
                used.insert(m.as_str().to_owned());
            } else {
                errors.push(format!(
                    "SPEC.md:{line}: dictionary ID {} is not computed from a fixture in {FIXTURES}",
                    m.as_str()
                ));
            }
        }
        for m in model_re.find_iter(text) {
            if models.contains(m.as_str()) {
                used.insert(m.as_str().to_owned());
            } else {
                errors.push(format!(
                    "SPEC.md:{line}: model reference {} is not computed from a fixture in {FIXTURES}",
                    m.as_str()
                ));
            }
        }
    }
    for fixture in references.iter().chain(&models) {
        if !used.contains(fixture) {
            errors.push(format!("{FIXTURES}: {fixture} appears nowhere in SPEC.md"));
        }
    }
    println!(
        "examples: {} models and {} dictionaries in {FIXTURES}",
        models.len(),
        references.len()
    );
    errors
}
