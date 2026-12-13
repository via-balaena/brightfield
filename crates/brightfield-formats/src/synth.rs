//! Synthetic generators: SPEC.md Appendix B §B.12.4's `generator.json` and its tensors.

use crate::dict::{self, HashedTensor, TensorInfo};
use crate::json::{self, JsonError, Value};

/// The distribution of an active feature's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Magnitude {
    Uniform { low: f64, high: f64 },
    Exponential { mean: f64 },
}

/// A generator's `generator.json` (rule `synth.config`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub n_features: u64,
    pub d: u64,
    pub n_samples: u64,
    pub samples_per_document: u64,
    pub seed: u64,
    pub noise_std: f64,
    pub magnitude: Magnitude,
}

/// Why a `generator.json` was rejected (operation `synth.check`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    Malformed(String),
    Unsupported(String),
}

const KEYS: [&str; 7] = [
    "n_features",
    "d",
    "n_samples",
    "samples_per_document",
    "seed",
    "noise_std",
    "magnitude",
];

/// Reads `generator.json`'s text as operation `synth.check` defines: every malformed part is
/// found before an unsupported key or `kind`.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    use ConfigError::{Malformed, Unsupported};
    let bad = |m: &str| Malformed(m.to_owned());
    let value = json::parse(text).map_err(|e| Malformed(e.to_string()))?;
    json::canonical(&value).map_err(|e| Malformed(e.to_string()))?;
    let members = value.as_object().ok_or_else(|| bad("not an object"))?;
    let count = |name: &str, min: i64| match value.get(name) {
        Some(Value::Integer(i)) if *i >= min => Ok(i.unsigned_abs()),
        Some(_) => Err(Malformed(format!(
            "{name} isn't an integer of at least {min}"
        ))),
        None => Err(Malformed(format!("no {name}"))),
    };
    let n_features = count("n_features", 1)?;
    let d = count("d", 1)?;
    let n_samples = count("n_samples", 1)?;
    let samples_per_document = count("samples_per_document", 1)?;
    let seed = count("seed", 0)?;
    let noise_std = match value.get("noise_std").map(Value::as_f64) {
        Some(Some(x)) if x >= 0.0 => x,
        Some(_) => return Err(bad("noise_std isn't a number of at least 0")),
        None => return Err(bad("no noise_std")),
    };
    let magnitude = value.get("magnitude").ok_or_else(|| bad("no magnitude"))?;
    let m_members = magnitude
        .as_object()
        .ok_or_else(|| bad("magnitude isn't an object"))?;
    let number = |name: &str| {
        magnitude
            .get(name)
            .ok_or_else(|| Malformed(format!("no magnitude.{name}")))?
            .as_f64()
            .ok_or_else(|| Malformed(format!("magnitude.{name} isn't a number")))
    };
    let (parsed, magnitude_keys): (Option<Magnitude>, &[&str]) = match magnitude.get("kind") {
        Some(Value::String(kind)) if kind == "uniform" => {
            let (low, high) = (number("low")?, number("high")?);
            if low > high {
                return Err(bad("magnitude.low is above magnitude.high"));
            }
            (
                Some(Magnitude::Uniform { low, high }),
                &["kind", "low", "high"],
            )
        }
        Some(Value::String(kind)) if kind == "exponential" => {
            let mean = number("mean")?;
            if mean <= 0.0 {
                return Err(bad("magnitude.mean isn't above 0"));
            }
            (Some(Magnitude::Exponential { mean }), &["kind", "mean"])
        }
        Some(Value::String(_)) => (None, &[]),
        Some(_) => return Err(bad("magnitude.kind isn't a string")),
        None => return Err(bad("no magnitude.kind")),
    };
    if let Some((key, _)) = members.iter().find(|(k, _)| !KEYS.contains(&k.as_str())) {
        return Err(Unsupported(format!("key {key}")));
    }
    let Some(magnitude) = parsed else {
        return Err(Unsupported("magnitude.kind".into()));
    };
    if let Some((key, _)) = m_members
        .iter()
        .find(|(k, _)| !magnitude_keys.contains(&k.as_str()))
    {
        return Err(Unsupported(format!("key magnitude.{key}")));
    }
    Ok(Config {
        n_features,
        d,
        n_samples,
        samples_per_document,
        seed,
        noise_std,
        magnitude,
    })
}

/// Rule `synth.tensors`: exactly `E` `[n_features, d]` and `sparsity` `[n_features]`, both
/// `F32`.
pub fn tensors_ok(config: &Config, tensors: &[TensorInfo]) -> bool {
    let want = [
        ("E", vec![config.n_features, config.d]),
        ("sparsity", vec![config.n_features]),
    ];
    tensors.len() == want.len()
        && want.iter().all(|(name, shape)| {
            tensors
                .iter()
                .filter(|t| t.name == *name)
                .map(|t| t.dtype == "F32" && t.shape == *shape)
                .eq([true])
        })
}

/// Rule `id.generator-hash` (§B.4.1): the weights hash of `embedding.safetensors`' tensors with
/// `generator.json`'s canonical JSON in place of the `encoder`'s. An error when `text` isn't JSON
/// or breaks rule `json.canonical`; neither `synth.config` nor `synth.tensors` is checked.
pub fn generator_hash(text: &str, tensors: &[HashedTensor<'_>]) -> Result<[u8; 32], JsonError> {
    Ok(dict::weights_hash(tensors, &json::canonicalize(text)?))
}
