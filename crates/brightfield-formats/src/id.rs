//! Identifiers: SPEC.md Appendix B §B.4. Names, numbers, model references, dictionary IDs,
//! sites, feature IDs and truth-set package references.
//!
//! Every string a reader accepts is the one way to write its value, so `Display` gives back
//! the string that was parsed.

use std::fmt;

use crate::json::MAX_INTEGER;
use crate::version::FormatVersion;

/// Why an identifier is refused (§B.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdError {
    /// It breaks a rule of §B.4.
    Malformed(String),
    /// It breaks none, but has an `arch`, hook or site this appendix doesn't define.
    Unsupported(String),
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(m) => write!(f, "malformed identifier: {m}"),
            Self::Unsupported(m) => write!(f, "unsupported identifier: {m}"),
        }
    }
}

impl std::error::Error for IdError {}

/// Rule `id.name`: `[a-z0-9][a-z0-9.-]*`.
pub fn is_name(s: &str) -> bool {
    let mut bytes = s.bytes();
    matches!(bytes.next(), Some(b'a'..=b'z' | b'0'..=b'9'))
        && bytes.all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'-'))
}

/// Rule `id.number`: ASCII digits, no sign, no leading zero except `0` itself, at most
/// 2^53 − 1.
pub fn number(s: &str) -> Option<u64> {
    let well_formed =
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0'));
    if !well_formed {
        return None;
    }
    let value: u64 = s.parse().ok()?;
    (value <= MAX_INTEGER.unsigned_abs()).then_some(value)
}

/// Rule `id.model-short-from-repo`: the default `model_short` for a Hub repository ID, or
/// `None` when the result isn't a name and `--model-name` is required.
pub fn model_short_from_repo(repo: &str) -> Option<String> {
    let name = repo.rsplit_once('/').map_or(repo, |(_, name)| name);
    let short: String = name
        .chars()
        .map(|c| match c {
            'A'..='Z' => c.to_ascii_lowercase(),
            'a'..='z' | '0'..='9' | '.' | '-' => c,
            _ => '-',
        })
        .collect();
    is_name(&short).then_some(short)
}

fn is_lower_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Rule `id.rev7-from-revision`: the `rev7` of a Hub repository revision, or `None` when the
/// revision isn't a full git commit ID (40 or 64 lowercase hex characters).
pub fn rev7_from_revision(revision: &str) -> Option<&str> {
    (is_lower_hex(revision, 40) || is_lower_hex(revision, 64)).then(|| &revision[..7])
}

/// `<model_short>@<rev7>` (rule `id.model-ref`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRef {
    pub model_short: String,
    pub rev7: String,
}

impl fmt::Display for ModelRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.model_short, self.rev7)
    }
}

/// How a dictionary's encoder computes its activations (rule `id.arch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    Relu,
    TopK,
    BatchTopK,
    JumpRelu,
}

impl Arch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Relu => "relu",
            Self::TopK => "topk",
            Self::BatchTopK => "batchtopk",
            Self::JumpRelu => "jumprelu",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        [Self::Relu, Self::TopK, Self::BatchTopK, Self::JumpRelu]
            .into_iter()
            .find(|a| a.as_str() == s)
    }
}

/// The hooks §B.4.4 defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hook {
    ResidPre,
    AttnOut,
    MlpIn,
    MlpOut,
    ResidPost,
    Synthetic,
}

impl Hook {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ResidPre => "resid_pre",
            Self::AttnOut => "attn_out",
            Self::MlpIn => "mlp_in",
            Self::MlpOut => "mlp_out",
            Self::ResidPost => "resid_post",
            Self::Synthetic => "synthetic",
        }
    }

    fn from_name(s: &str) -> Option<Self> {
        [
            Self::ResidPre,
            Self::AttnOut,
            Self::MlpIn,
            Self::MlpOut,
            Self::ResidPost,
            Self::Synthetic,
        ]
        .into_iter()
        .find(|h| h.as_str() == s)
    }
}

/// `<layer>.<hook>` (rule `id.site`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub layer: u64,
    pub hook: Hook,
}

/// `<arch>-<width>-s<seed>-<hash12>` (rule `id.dict-id`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictId {
    pub arch: Arch,
    pub width: u64,
    pub seed: u64,
    pub hash12: String,
}

impl fmt::Display for DictId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}-{}-s{}-{}",
            self.arch.as_str(),
            format_width(self.width),
            self.seed,
            self.hash12
        )
    }
}

/// A feature ID, or a dictionary reference when `index` is `None` (rule `id.feature`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureId {
    /// One model reference, or two for two-model dictionaries.
    pub models: Vec<ModelRef>,
    pub site: Site,
    pub dict: DictId,
    pub index: Option<u64>,
}

impl fmt::Display for FeatureId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let models: Vec<String> = self.models.iter().map(ToString::to_string).collect();
        write!(
            f,
            "{}/{}.{}/{}",
            models.join("~"),
            self.site.layer,
            self.site.hook.as_str(),
            self.dict
        )?;
        match self.index {
            Some(index) => write!(f, ":{index}"),
            None => Ok(()),
        }
    }
}

/// A width as an ID writes it (rule `id.width`).
pub fn format_width(width: u64) -> String {
    if width.is_multiple_of(1024) {
        format!("{}k", width / 1024)
    } else {
        width.to_string()
    }
}

/// Rule `id.width`: the number of features, written with `k` if and only if it is a multiple
/// of 1,024.
fn parse_width(s: &str) -> Option<u64> {
    let width = match s.strip_suffix('k') {
        Some(n) => number(n)?.checked_mul(1024)?,
        None => {
            let width = number(s)?;
            if width.is_multiple_of(1024) {
                return None;
            }
            width
        }
    };
    (width >= 1 && width <= MAX_INTEGER.unsigned_abs()).then_some(width)
}

/// Parts whose names may be undefined, kept until the whole identifier is known to be well
/// formed, so that malformed wins over unsupported.
struct Raw {
    models: Vec<ModelRef>,
    site: RawSite,
    arch: String,
    width: u64,
    seed: u64,
    hash12: String,
    index: Option<u64>,
}

enum RawSite {
    Single { layer: u64, hook: String },
    Reserved(String),
}

fn malformed<T>(what: impl Into<String>) -> Result<T, IdError> {
    Err(IdError::Malformed(what.into()))
}

fn model_ref(s: &str) -> Result<ModelRef, IdError> {
    match s.split_once('@') {
        Some((short, rev7)) if is_name(short) && is_lower_hex(rev7, 7) => Ok(ModelRef {
            model_short: short.to_owned(),
            rev7: rev7.to_owned(),
        }),
        _ => malformed(format!("{s:?} is not <model_short>@<rev7>")),
    }
}

fn site(s: &str) -> Result<RawSite, IdError> {
    let allowed = |b: u8| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-');
    if s.is_empty() || !s.bytes().all(allowed) {
        return malformed(format!("site {s:?} holds a character outside [a-z0-9._-]"));
    }
    let single = s.split_once('.').filter(|(layer, hook)| {
        let mut h = hook.bytes();
        !layer.is_empty()
            && layer.bytes().all(|b| b.is_ascii_digit())
            && matches!(h.next(), Some(b'a'..=b'z'))
            && h.all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
    });
    let Some((layer, hook)) = single else {
        return Ok(RawSite::Reserved(s.to_owned()));
    };
    let Some(layer) = number(layer) else {
        return malformed(format!("layer {layer:?} is not a number"));
    };
    if hook == Hook::Synthetic.as_str() && layer != 0 {
        return malformed("hook synthetic is only at layer 0");
    }
    Ok(RawSite::Single {
        layer,
        hook: hook.to_owned(),
    })
}

fn raw(text: &str) -> Result<Raw, IdError> {
    let (body, index) = match text.split_once(':') {
        Some((body, index)) => (body, Some(index)),
        None => (text, None),
    };
    let segments: Vec<&str> = body.split('/').collect();
    let [models, site_text, dict] = segments[..] else {
        return malformed("expected <models>/<site>/<dict_id>");
    };
    let models: Vec<&str> = models.split('~').collect();
    if models.len() > 2 {
        return malformed("more than two model references");
    }
    let models = models
        .into_iter()
        .map(model_ref)
        .collect::<Result<Vec<_>, _>>()?;
    let site = site(site_text)?;

    let parts: Vec<&str> = dict.split('-').collect();
    let [arch, width, seed, hash12] = parts[..] else {
        return malformed(format!("dictionary ID {dict:?} doesn't have four parts"));
    };
    let mut a = arch.bytes();
    let arch_shape =
        matches!(a.next(), Some(b'a'..=b'z')) && a.all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9'));
    if !arch_shape {
        return malformed(format!("arch {arch:?}"));
    }
    let Some(width) = parse_width(width) else {
        return malformed(format!("width {width:?}"));
    };
    let Some(seed) = seed.strip_prefix('s').and_then(number) else {
        return malformed(format!("seed {seed:?}"));
    };
    if !is_lower_hex(hash12, 12) {
        return malformed(format!("hash12 {hash12:?}"));
    }
    let index = match index {
        None => None,
        Some(i) => match number(i) {
            Some(i) if i < width => Some(i),
            _ => return malformed(format!("index {i:?} for width {width}")),
        },
    };
    Ok(Raw {
        models,
        site,
        arch: arch.to_owned(),
        width,
        seed,
        hash12: hash12.to_owned(),
        index,
    })
}

/// Parses a feature ID or a dictionary reference (§B.4.3).
pub fn parse_feature(text: &str) -> Result<FeatureId, IdError> {
    let raw = raw(text)?;
    let unsupported = |what: String| Err(IdError::Unsupported(what));
    let Some(arch) = Arch::from_name(&raw.arch) else {
        return unsupported(format!("arch {:?}", raw.arch));
    };
    let site = match raw.site {
        RawSite::Reserved(s) => return unsupported(format!("site {s:?} is reserved")),
        RawSite::Single { layer, hook } => match Hook::from_name(&hook) {
            Some(hook) => Site { layer, hook },
            None => return unsupported(format!("hook {hook:?}")),
        },
    };
    Ok(FeatureId {
        models: raw.models,
        site,
        dict: DictId {
            arch,
            width: raw.width,
            seed: raw.seed,
            hash12: raw.hash12,
        },
        index: raw.index,
    })
}

/// `<package>@<version>` (rule `id.package-ref`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageRef {
    pub package: String,
    pub version: FormatVersion,
}

impl fmt::Display for PackageRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.package, self.version)
    }
}

/// Parses a truth-set package reference (§B.4.5).
pub fn parse_package_ref(text: &str) -> Option<PackageRef> {
    let (package, version) = text.split_once('@')?;
    if !is_name(package) {
        return None;
    }
    Some(PackageRef {
        package: package.to_owned(),
        version: version.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_are_written_with_k_exactly_when_they_are_multiples_of_1024() {
        for (width, text) in [(16384, "16k"), (16000, "16000"), (1024, "1k"), (1, "1")] {
            assert_eq!(format_width(width), text);
            assert_eq!(parse_width(text), Some(width));
        }
    }

    #[test]
    fn errors_say_which_part_is_wrong() {
        let err = parse_feature("m@a1b2c3d/12.resid_post/topk-16384-s42-3f9a1c08b2d4")
            .unwrap_err()
            .to_string();
        assert_eq!(err, "malformed identifier: width \"16384\"");
        let err = parse_feature("m@a1b2c3d/12.mlp_in-12.mlp_out/topk-16k-s42-3f9a1c08b2d4")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "unsupported identifier: site \"12.mlp_in-12.mlp_out\" is reserved"
        );
    }
}
