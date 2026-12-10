//! Format versions: SPEC.md Appendix B §B.2.

use std::fmt;
use std::str::FromStr;

/// A format version `MAJOR.MINOR` (rule `version.syntax`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FormatVersion {
    pub major: u32,
    pub minor: u32,
}

impl FormatVersion {
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

impl fmt::Display for FormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

/// The string is not `MAJOR.MINOR` as rule `version.syntax` defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MalformedVersion(pub String);

impl fmt::Display for MalformedVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a format version: expected MAJOR.MINOR, two decimal integers \
             without signs or leading zeros, each at most 4294967295",
            self.0
        )
    }
}

impl std::error::Error for MalformedVersion {}

impl FromStr for FormatVersion {
    type Err = MalformedVersion;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let malformed = || MalformedVersion(s.to_owned());
        let (major, minor) = s.split_once('.').ok_or_else(malformed)?;
        Ok(Self {
            major: component(major).ok_or_else(malformed)?,
            minor: component(minor).ok_or_else(malformed)?,
        })
    }
}

/// One component: ASCII digits only, no leading zero unless it is `0` itself, and in `u32`.
/// `u32::from_str` alone would also accept a leading `+`.
fn component(s: &str) -> Option<u32> {
    let digits_only = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let leading_zero = s.len() > 1 && s.starts_with('0');
    if digits_only && !leading_zero {
        s.parse().ok()
    } else {
        None
    }
}

/// Why a reader refuses a file's version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionError {
    /// Rule `version.syntax`.
    Malformed {
        format: String,
        error: MalformedVersion,
    },
    /// Rule `version.reject-unsupported`.
    Unsupported {
        format: String,
        file: FormatVersion,
        implemented: Vec<FormatVersion>,
    },
}

impl fmt::Display for VersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed { format, error } => write!(f, "{format}: {error}"),
            Self::Unsupported {
                format,
                file,
                implemented,
            } => {
                let list: Vec<String> = implemented.iter().map(ToString::to_string).collect();
                write!(
                    f,
                    "{format} version {file} is not supported; this reader implements {}",
                    if list.is_empty() {
                        "no version".to_owned()
                    } else {
                        list.join(", ")
                    }
                )
            }
        }
    }
}

impl std::error::Error for VersionError {}

/// Decides whether a reader that implements `implemented` versions of `format` accepts a
/// file declaring version `file` (rules `version.syntax`, `version.zero-major-exact`,
/// `version.same-major-any-minor` and `version.reject-unsupported`).
pub fn check(
    format: &str,
    implemented: &[FormatVersion],
    file: &str,
) -> Result<FormatVersion, VersionError> {
    let file: FormatVersion = file.parse().map_err(|error| VersionError::Malformed {
        format: format.to_owned(),
        error,
    })?;
    let accepted = if file.major == 0 {
        implemented.contains(&file)
    } else {
        implemented.iter().any(|v| v.major == file.major)
    };
    if accepted {
        Ok(file)
    } else {
        Err(VersionError::Unsupported {
            format: format.to_owned(),
            file,
            implemented: implemented.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Rule `version.reject-unsupported` also asks that the error name the format, the file's
    // version and the implemented versions; the vectors check only the outcome.
    #[test]
    fn unsupported_error_names_format_file_version_and_implemented_versions() {
        let implemented = [FormatVersion::new(0, 3), FormatVersion::new(1, 2)];
        let err = check("bfdict", &implemented, "2.0")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "bfdict version 2.0 is not supported; this reader implements 0.3, 1.2"
        );
        let err = check("fvf", &[], "0.7").unwrap_err().to_string();
        assert_eq!(
            err,
            "fvf version 0.7 is not supported; this reader implements no version"
        );
    }

    #[test]
    fn malformed_error_names_the_format() {
        let err = check("bfdict", &[], "01.0").unwrap_err().to_string();
        assert_eq!(
            err,
            "bfdict: \"01.0\" is not a format version: expected MAJOR.MINOR, two decimal \
             integers without signs or leading zeros, each at most 4294967295"
        );
    }

    #[test]
    fn display_round_trips() {
        for s in ["0.0", "0.4", "1.12", "4294967295.4294967295"] {
            assert_eq!(s.parse::<FormatVersion>().unwrap().to_string(), s);
        }
    }
}
