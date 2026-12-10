//! `cargo xtask versions`: the version numbers SPEC.md states in several places agree.
//!
//! - The status line's spec version is the newest §17 changelog entry.
//! - The Appendix B formats version is the newest §B.14 entry and the version of the
//!   `brightfield-formats` crate (`MAJOR.MINOR.0`).
//! - Every `##fvf_version=` outside the changelogs, anywhere on its line and with or without
//!   spaces around `=`, carries the version §B.2's table gives `fvf`. Punctuation that follows
//!   it (`.`, `,`, `;`, `:`, `)`) isn't part of it. Manifest examples' `format_version` values
//!   are not checked.

use std::fs;
use std::path::Path;

use regex::Regex;

use crate::spec::Spec;

/// The first capture of `pattern` on any line, with its 1-based line number.
fn first(spec: &Spec, pattern: &str) -> Option<(String, usize)> {
    let re = Regex::new(pattern).unwrap();
    spec.lines
        .iter()
        .enumerate()
        .find_map(|(i, l)| re.captures(l).map(|c| (c[1].to_owned(), i + 1)))
}

/// The first capture of `pattern` after the line that starts with `heading`.
fn first_after(spec: &Spec, heading: &str, pattern: &str) -> Option<(String, usize)> {
    let start = spec.lines.iter().position(|l| l.starts_with(heading))?;
    let re = Regex::new(pattern).unwrap();
    spec.lines[start..]
        .iter()
        .enumerate()
        .find_map(|(i, l)| re.captures(l).map(|c| (c[1].to_owned(), start + i + 1)))
}

pub fn run(root: &Path, spec: &Spec) -> Vec<String> {
    let mut errors = Vec::new();
    let mut need = |what: &str, found: Option<(String, usize)>| {
        found.or_else(|| {
            errors.push(format!("SPEC.md: can't find {what}"));
            None
        })
    };
    let status = need(
        "the status line",
        first(spec, r"^\*\*Status:\*\* Draft v(\d+\.\d+)\b"),
    );
    let spec_log = need(
        "the newest §17 entry",
        first_after(spec, "## 17. Changelog", r"^\*\*v(\d+\.\d+)\*\*$"),
    );
    let formats = need(
        "the formats version",
        first(spec, r"^\*\*Formats version:\*\* Draft (\d+\.\d+)\b"),
    );
    let formats_log = need(
        "the newest §B.14 entry",
        first_after(spec, "### B.14 Changelog", r"^\*\*(\d+\.\d+)\*\* —"),
    );
    let fvf = need(
        "the fvf row of §B.2's table",
        first_after(
            spec,
            "### B.2 Versioning",
            r"^\| `fvf` \| [^|]+\| (\d+\.\d+) \|",
        ),
    );

    if let (Some((s, sl)), Some((l, ll))) = (&status, &spec_log)
        && s != l
    {
        errors.push(format!(
            "SPEC.md:{sl}: status says v{s}, but the newest §17 entry (line {ll}) is v{l}"
        ));
    }
    if let (Some((f, fl)), Some((l, ll))) = (&formats, &formats_log)
        && f != l
    {
        errors.push(format!(
            "SPEC.md:{fl}: formats version {f}, but the newest §B.14 entry (line {ll}) is {l}"
        ));
    }
    if let Some((f, fl)) = &formats {
        let manifest = root.join("crates/brightfield-formats/Cargo.toml");
        let crate_version = fs::read_to_string(&manifest).ok().and_then(|t| {
            let re = Regex::new(r#"(?m)^version = "([^"]+)""#).unwrap();
            re.captures(&t).map(|c| c[1].to_owned())
        });
        match crate_version {
            Some(v) if v == format!("{f}.0") => {}
            Some(v) => errors.push(format!(
                "crates/brightfield-formats/Cargo.toml: version {v}, but SPEC.md:{fl} gives formats {f} (expected {f}.0)"
            )),
            None => errors.push("crates/brightfield-formats/Cargo.toml: no version line".into()),
        }
    }
    if let Some((v, vl)) = &fvf {
        let re = Regex::new(r"##fvf_version\s*=\s*([^\s`]*)").unwrap();
        for (line, text) in spec.current() {
            for c in re.captures_iter(text) {
                let found = c[1].trim_end_matches(['.', ',', ';', ':', ')']);
                if found != v {
                    errors.push(format!(
                        "SPEC.md:{line}: ##fvf_version={found}, but §B.2's table (line {vl}) gives fvf {v}"
                    ));
                }
            }
        }
    }
    let show = |x: &Option<(String, usize)>| x.as_ref().map_or("?".to_owned(), |(v, _)| v.clone());
    println!(
        "versions: spec v{}, formats {}, fvf {}",
        show(&status),
        show(&formats),
        show(&fvf)
    );
    errors
}
