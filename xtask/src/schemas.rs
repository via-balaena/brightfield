//! `cargo xtask schemas`: each hashed object's schema in `formats/schemas/` accepts every text
//! that `brightfield-formats`' validator accepts, as the vectors record it (§B.13: where the two
//! differ, the validator decides, and a schema never rejects what the validator accepts). And it
//! rejects every other text that is JSON, except the vectors listed in `WIDER`, so a schema that
//! accepts more than it did fails.

use std::fs;
use std::path::Path;

use serde_json::Value;

/// A schema file, and the vector file whose `text` inputs it describes.
const PAIRS: [(&str, &str); 2] = [
    ("encoder.schema.json", "dict/check-encoder.json"),
    ("generator.schema.json", "synth/check.json"),
];

/// The vectors whose text a schema accepts though the validator rejects it: what JSON Schema
/// can't express (an integer's written form, a duplicate key, one value bounded by another),
/// and `synth.check`'s rejections of tensors, which the schema doesn't see.
const WIDER: [(&str, &[&str]); 2] = [
    (
        "encoder.schema.json",
        &[
            "k-above-width",
            "k-with-fraction-zero",
            "k-with-exponent",
            "duplicate-key",
        ],
    ),
    (
        "generator.schema.json",
        &[
            "seed-with-fraction-zero",
            "seed-minus-zero",
            "low-above-high",
            "d-with-fraction-zero",
            "duplicate-key",
            "e-transposed",
            "no-sparsity-tensor",
            "extra-tensor",
            "e-bf16",
            "e-lowercase-f32",
            "sparsity-as-column",
        ],
    ),
];

fn read(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Errors, and for each schema a line saying what it rejects.
pub fn check(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut errors = Vec::new();
    let mut notes = Vec::new();
    for ((schema_file, vector_file), (_, wider_allowed)) in PAIRS.into_iter().zip(WIDER) {
        let schema_path = root.join("formats/schemas").join(schema_file);
        let (schema, vectors) = match (
            read(&schema_path),
            read(&root.join("formats/testdata").join(vector_file)),
        ) {
            (Ok(s), Ok(v)) => (s, v),
            (Err(e), _) | (_, Err(e)) => {
                errors.push(e);
                continue;
            }
        };
        let validator = match jsonschema::validator_for(&schema) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{schema_file}: not a schema: {e}"));
                continue;
            }
        };
        let (mut rejected, mut wider) = (0, 0);
        for v in vectors["vectors"].as_array().into_iter().flatten() {
            let id = v["id"].as_str().unwrap_or("?");
            let accepted = v["expected"]["outcome"] == "accept";
            // Text that isn't JSON never reaches a schema.
            let Some(instance) = v["input"]["text"]
                .as_str()
                .and_then(|t| serde_json::from_str::<Value>(t).ok())
            else {
                continue;
            };
            let schema_accepts = validator.is_valid(&instance);
            let listed = wider_allowed.contains(&id);
            match (accepted, schema_accepts, listed) {
                (true, false, _) => errors.push(format!(
                    "{schema_file} rejects {vector_file}/{id}, which the validator accepts"
                )),
                (false, true, false) => errors.push(format!(
                    "{schema_file} accepts {vector_file}/{id}, which the validator rejects and \
                     WIDER doesn't list"
                )),
                (false, false, true) => errors.push(format!(
                    "{schema_file} rejects {vector_file}/{id}; remove it from WIDER"
                )),
                (false, true, true) => wider += 1,
                (false, false, false) => rejected += 1,
                (true, true, _) => {}
            }
        }
        notes.push(format!(
            "{schema_file}: rejects {rejected} texts the validator rejects; accepts the {wider} \
             WIDER lists"
        ));
    }
    (errors, notes)
}

pub fn run(root: &Path) -> Vec<String> {
    let (errors, notes) = check(root);
    for n in notes {
        eprintln!("schemas: {n}");
    }
    errors
}
