//! The comparability key (SPEC.md Appendix B §B.9).

use sha2::{Digest, Sha256};

use crate::json::{self, JsonError, Value};

/// The sections of `tokenizer.json` the tokenizer hash covers (rule
/// `comparability.tokenizer-sections`).
pub const TOKENIZER_SECTIONS: [&str; 5] = [
    "model",
    "normalizer",
    "pre_tokenizer",
    "added_tokens",
    "post_processor",
];

/// Rule `comparability.tokenizer-hash`: SHA-256 of the canonical JSON of an object holding the
/// five sections of `tokenizer.json`, each null where the file has none. An error when the text
/// isn't JSON, breaks rule `json.canonical`, or isn't an object.
pub fn tokenizer_hash(text: &str) -> Result<[u8; 32], JsonError> {
    let file = json::parse(text)?;
    if file.as_object().is_none() {
        return Err(JsonError("tokenizer.json isn't an object".to_owned()));
    }
    let hashed = Value::Object(
        TOKENIZER_SECTIONS
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    file.get(name).cloned().unwrap_or(Value::Null),
                )
            })
            .collect(),
    );
    Ok(Sha256::digest(json::canonical(&hashed)?.as_bytes()).into())
}
