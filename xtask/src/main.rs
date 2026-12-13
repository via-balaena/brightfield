//! Repository checks of SPEC.md. Run as `cargo xtask <command>`:
//!
//! - `trace`: rules, conformance vectors, rule references, and code spans in a rule's
//!   namespace agree (§B.13).
//! - `lint-claims`: the mentions of defaults its patterns find agree with the defaults table,
//!   and the old wording of retired sentences stays out.
//! - `claude-md`: CLAUDE.md's copy of §12 matches SPEC.md.
//! - `versions`: spec, formats, crate and FVF versions agree.
//! - `layout`: the first directory of each code span that starts with a path is in the §5 tree.
//! - `schemas`: each hashed object's schema accepts every text its validator accepts (§B.13).
//! - `examples`: SPEC.md's example model references, dictionary IDs and dictionary references
//!   are computed from the fixtures in `formats/spec-examples.json`.
//! - `check`: all of the above.
//! - `inputs <dir>`: writes each vector file's operation and inputs, without expected values,
//!   under `<dir>`. Not part of `check`.

mod claims;
mod claude_md;
mod examples;
mod inputs;
mod layout;
mod schemas;
mod spec;
mod trace;
mod versions;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits in the workspace root")
        .to_path_buf()
}

fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_default();
    if command == "inputs" {
        let Some(out) = std::env::args().nth(2) else {
            eprintln!("usage: cargo xtask inputs <dir>");
            return ExitCode::from(2);
        };
        let errors = inputs::run(&root(), Path::new(&out));
        for e in &errors {
            eprintln!("error: {e}");
        }
        return if errors.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let names: &[&str] = match command.as_str() {
        "trace" => &["trace"],
        "lint-claims" => &["lint-claims"],
        "claude-md" => &["claude-md"],
        "versions" => &["versions"],
        "layout" => &["layout"],
        "schemas" => &["schemas"],
        "examples" => &["examples"],
        "check" => &[
            "trace",
            "lint-claims",
            "claude-md",
            "versions",
            "layout",
            "schemas",
            "examples",
        ],
        _ => {
            eprintln!(
                "usage: cargo xtask <trace | lint-claims | claude-md | versions | layout | schemas | examples | check | inputs <dir>>"
            );
            return ExitCode::from(2);
        }
    };
    let root = root();
    let spec = match spec::Spec::load(&root) {
        Ok(spec) => spec,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let mut errors = Vec::new();
    for name in names {
        errors.extend(match *name {
            "trace" => trace::run(&root, &spec),
            "lint-claims" => claims::run(&spec),
            "claude-md" => claude_md::run(&root, &spec),
            "versions" => versions::run(&root, &spec),
            "layout" => layout::run(&spec),
            "schemas" => schemas::run(&root),
            "examples" => examples::run(&root, &spec),
            _ => unreachable!(),
        });
    }
    for e in &errors {
        eprintln!("error: {e}");
    }
    if errors.is_empty() {
        ExitCode::SUCCESS
    } else {
        eprintln!("{} error(s)", errors.len());
        ExitCode::FAILURE
    }
}
