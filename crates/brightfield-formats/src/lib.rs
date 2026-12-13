//! Readers, writers and validators for the formats SPEC.md Appendix B defines.
//!
//! Each layer of `docs/plan-spec-fixes.md` adds the rules it settles, together with the
//! conformance vectors in `formats/testdata/` that pin them (§B.13).

pub mod comparability;
pub mod dict;
pub mod files;
pub mod id;
pub mod json;
pub mod provenance;
pub mod synth;
pub mod version;
