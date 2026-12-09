//! `cargo xtask claude-md`: the list in CLAUDE.md's "From SPEC.md §12" section is the list in
//! SPEC.md §12, line for line. A list runs from the section's first `- ` line to the first
//! blank line or heading, so continuation lines and sub-bullets count; text after it doesn't.

use std::fs;
use std::path::Path;

use crate::spec::Spec;

/// The list under the heading that starts with `heading`.
fn list<'a>(lines: &'a [String], heading: &str) -> Option<Vec<&'a str>> {
    let start = lines.iter().position(|l| l.starts_with(heading))?;
    let first = lines[start + 1..]
        .iter()
        .take_while(|l| !l.starts_with('#'))
        .position(|l| l.starts_with("- "))
        .map(|p| start + 1 + p)?;
    Some(
        lines[first..]
            .iter()
            .take_while(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .map(String::as_str)
            .collect(),
    )
}

pub fn run(root: &Path, spec: &Spec) -> Vec<String> {
    let claude: Vec<String> = match fs::read_to_string(root.join("CLAUDE.md")) {
        Ok(t) => t.lines().map(str::to_owned).collect(),
        Err(e) => return vec![format!("reading CLAUDE.md: {e}")],
    };
    let Some(want) = list(&spec.lines, "## 12. ") else {
        return vec!["SPEC.md: no list under a heading starting \"## 12. \"".to_owned()];
    };
    let Some(have) = list(&claude, "## From SPEC.md §12") else {
        return vec![
            "CLAUDE.md: no list under a heading starting \"## From SPEC.md §12\"".to_owned(),
        ];
    };
    println!(
        "claude-md: SPEC.md §12's list has {} lines, CLAUDE.md's copy {}",
        want.len(),
        have.len()
    );
    if want == have {
        return Vec::new();
    }
    let at = want
        .iter()
        .zip(&have)
        .position(|(a, b)| a != b)
        .unwrap_or(want.len().min(have.len()));
    vec![format!(
        "CLAUDE.md's copy of SPEC.md §12 differs at line {} of the list:\n  SPEC.md:   {}\n  CLAUDE.md: {}",
        at + 1,
        want.get(at).unwrap_or(&"(none)"),
        have.get(at).unwrap_or(&"(none)")
    )]
}
