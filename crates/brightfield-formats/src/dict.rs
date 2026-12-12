//! Dictionaries: SPEC.md Appendix B §B.4.2's weights hash, and §B.6.3's tensors, `encoder`,
//! and what each `arch` computes.

use sha2::{Digest, Sha256};

use crate::id::Arch;
use crate::json::{self, Value};

/// What a dictionary was trained for (§B.6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Objective {
    Reconstruct,
    Diff,
    Crosscode,
    Transcode,
}

impl Objective {
    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "reconstruct" => Some(Self::Reconstruct),
            "diff" => Some(Self::Diff),
            "crosscode" => Some(Self::Crosscode),
            "transcode" => Some(Self::Transcode),
            _ => None,
        }
    }
}

/// A tensor's name, dtype name and shape, as a safetensors header gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TensorInfo {
    pub name: String,
    pub dtype: String,
    pub shape: Vec<u64>,
}

/// Rule `dict.tensors`: the file holds exactly the tensors `arch` and `objective` require, with
/// their shapes, all of one dtype, `F32` or `BF16`.
pub fn tensors_ok(
    arch: Arch,
    objective: Objective,
    width: u64,
    d_in: u64,
    d_out: u64,
    tensors: &[TensorInfo],
) -> bool {
    let Some(two_d_in) = d_in.checked_mul(2) else {
        return false;
    };
    let mut want: Vec<(&str, Vec<u64>)> = match objective {
        Objective::Crosscode => vec![
            ("W_enc", vec![two_d_in, width]),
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
        Arch::JumpRelu => want.push(("threshold", vec![width])),
        Arch::BatchTopK => want.push(("threshold", vec![1])),
        Arch::Relu | Arch::TopK => {}
    }
    let Some(first) = tensors.first() else {
        return false;
    };
    tensors.len() == want.len()
        && matches!(first.dtype.as_str(), "F32" | "BF16")
        && tensors.iter().all(|t| t.dtype == first.dtype)
        && want.iter().all(|(name, shape)| {
            tensors
                .iter()
                .filter(|t| t.name == *name)
                .exactly_one_with(|t| t.shape == *shape)
        })
}

trait ExactlyOne<T> {
    fn exactly_one_with(self, f: impl Fn(&T) -> bool) -> bool;
}

impl<'a, T: 'a, I: Iterator<Item = &'a T>> ExactlyOne<T> for I {
    fn exactly_one_with(mut self, f: impl Fn(&T) -> bool) -> bool {
        matches!((self.next(), self.next()), (Some(t), None) if f(t))
    }
}

/// A dictionary's `encoder` (rule `dict.encoder`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Encoder {
    pub arch: Arch,
    pub subtract_b_dec: bool,
    /// Present for `topk` only.
    pub k: Option<u64>,
}

/// Why an `encoder` was rejected (operation `dict.check-encoder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncoderError {
    Malformed(String),
    Unsupported(String),
}

fn is_arch_form(s: &str) -> bool {
    let mut bytes = s.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Reads an `encoder`'s JSON text for a dictionary of `width` features, as operation
/// `dict.check-encoder` defines, and returns it with its canonical JSON.
pub fn parse_encoder(text: &str, width: u64) -> Result<(Encoder, String), EncoderError> {
    use EncoderError::{Malformed, Unsupported};
    let value = json::parse(text).map_err(|e| Malformed(e.to_string()))?;
    let canonical = json::canonical(&value).map_err(|e| Malformed(e.to_string()))?;
    let members = value
        .as_object()
        .ok_or_else(|| Malformed("not an object".into()))?;
    let arch = match value.get("arch") {
        Some(Value::String(s)) if is_arch_form(s) => s.as_str(),
        Some(_) => return Err(Malformed("arch has the wrong form".into())),
        None => return Err(Malformed("no arch".into())),
    };
    let subtract_b_dec = match value.get("subtract_b_dec") {
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(Malformed("subtract_b_dec isn't a boolean".into())),
        None => return Err(Malformed("no subtract_b_dec".into())),
    };
    let k = match value.get("k") {
        Some(Value::Integer(k)) if *k >= 1 && k.unsigned_abs() <= width => Some(k.unsigned_abs()),
        Some(_) => return Err(Malformed("k isn't an integer from 1 to width".into())),
        None if arch == "topk" => return Err(Malformed("no k for topk".into())),
        None => None,
    };
    let arch = Arch::from_name(arch).ok_or_else(|| Unsupported(format!("arch {arch}")))?;
    let defined: &[&str] = if arch == Arch::TopK {
        &["arch", "subtract_b_dec", "k"]
    } else {
        &["arch", "subtract_b_dec"]
    };
    if let Some((key, _)) = members
        .iter()
        .find(|(key, _)| !defined.contains(&key.as_str()))
    {
        return Err(Unsupported(format!("key {key} for arch {}", arch.as_str())));
    }
    Ok((
        Encoder {
            arch,
            subtract_b_dec,
            k,
        },
        canonical,
    ))
}

/// The pre-activations `z` and activations `a` of rules `dict.pre-activation` and
/// `dict.encode-*`, in exact integer arithmetic. `w_enc` has one row of `width` values for each
/// of the `d_in` inputs. `threshold` has `width` values for `jumprelu` and one for `batchtopk`.
pub fn encode(
    encoder: &Encoder,
    w_enc: &[Vec<i64>],
    b_enc: &[i64],
    b_dec: &[i64],
    threshold: &[i64],
    x: &[i64],
) -> Vec<i64> {
    let width = b_enc.len();
    let input: Vec<i64> = if encoder.subtract_b_dec {
        x.iter().zip(b_dec).map(|(x, b)| x - b).collect()
    } else {
        x.to_vec()
    };
    let z: Vec<i64> = (0..width)
        .map(|j| {
            input
                .iter()
                .zip(w_enc)
                .map(|(x, row)| x * row[j])
                .sum::<i64>()
                + b_enc[j]
        })
        .collect();
    match encoder.arch {
        Arch::Relu => z.iter().map(|&z| z.max(0)).collect(),
        Arch::TopK => {
            let k = usize::try_from(encoder.k.expect("topk has k")).unwrap_or(usize::MAX);
            let mut order: Vec<usize> = (0..width).collect();
            // Largest first; of equal values, the lower index first.
            order.sort_by(|&a, &b| z[b].cmp(&z[a]).then(a.cmp(&b)));
            let mut a = vec![0; width];
            for &j in order.iter().take(k) {
                a[j] = z[j].max(0);
            }
            a
        }
        Arch::JumpRelu => (0..width)
            .map(|j| if z[j] > threshold[j] { z[j] } else { 0 })
            .collect(),
        Arch::BatchTopK => z
            .iter()
            .map(|&z| if z > threshold[0] { z } else { 0 })
            .collect(),
    }
}

/// A tensor as the weights hash reads it: name, dtype name, shape, and raw little-endian bytes.
pub struct HashedTensor<'a> {
    pub name: &'a str,
    pub dtype: &'a str,
    pub shape: &'a [u64],
    pub data: &'a [u8],
}

/// Rule `dict.weights-hash`: SHA-256 over the tensors, sorted by the UTF-8 bytes of their
/// names, then the `encoder`'s canonical JSON, each part preceded by its length.
pub fn weights_hash(tensors: &[HashedTensor<'_>], encoder_canonical: &str) -> [u8; 32] {
    fn bytes(h: &mut Sha256, b: &[u8]) {
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    }
    let mut sorted: Vec<&HashedTensor<'_>> = tensors.iter().collect();
    sorted.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    let mut h = Sha256::new();
    for t in sorted {
        bytes(&mut h, t.name.as_bytes());
        bytes(&mut h, t.dtype.as_bytes());
        h.update((t.shape.len() as u64).to_le_bytes());
        for d in t.shape {
            h.update(d.to_le_bytes());
        }
        bytes(&mut h, t.data);
    }
    bytes(&mut h, encoder_canonical.as_bytes());
    h.finalize().into()
}

/// Lowercase hex, two digits for each byte.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
