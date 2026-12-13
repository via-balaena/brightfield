//! Provenance (SPEC.md Appendix B §B.7).

use sha2::{Digest, Sha256};

use crate::json::{self, JsonError};

/// Rule `provenance.config-hash`: SHA-256 of the canonical JSON of a run's settings. An error
/// when the text isn't JSON, breaks rule `json.canonical`, or isn't an object.
pub fn config_hash(text: &str) -> Result<[u8; 32], JsonError> {
    let settings = json::parse(text)?;
    if settings.as_object().is_none() {
        return Err(JsonError("the settings aren't an object".to_owned()));
    }
    Ok(Sha256::digest(json::canonical(&settings)?.as_bytes()).into())
}
