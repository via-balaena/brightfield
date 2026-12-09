//! `cargo xtask claude-md`: the bullets of CLAUDE.md's "From SPEC.md §12" section are the
//! bullets of SPEC.md §12, in the same order and with the same text.

use std::fs;
use std::path::Path;

use crate::spec::Spec;

/// Bullet lines from the heading that starts with `heading` to the next `## ` heading.
fn bullets<'a>(lines: &'a [String], heading: &str) -> Option<Vec<&'a str>> {
    let start = lines.iter().position(|l| l.starts_with(heading))?;
    Some(
        lines[start + 1..]
            .iter()
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| l.starts_with("- "))
            .map(String::as_str)
            .collect(),
    )
}

pub fn run(root: &Path, spec: &Spec) -> Vec<String> {
    let claude: Vec<String> = match fs::read_to_string(root.join("CLAUDE.md")) {
        Ok(t) => t.lines().map(str::to_owned).collect(),
        Err(e) => return vec![format!("reading CLAUDE.md: {e}")],
    };
    let Some(want) = bullets(&spec.lines, "## 12. ") else {
        return vec!["SPEC.md has no heading starting \"## 12. \"".to_owned()];
    };
    let Some(have) = bullets(&claude, "## From SPEC.md §12") else {
        return vec!["CLAUDE.md has no heading starting \"## From SPEC.md §12\"".to_owned()];
    };
    println!(
        "claude-md: SPEC.md §12 has {} bullets, CLAUDE.md {}",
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
        "CLAUDE.md's copy of SPEC.md §12 differs from bullet {}:\n  SPEC.md:   {}\n  CLAUDE.md: {}",
        at + 1,
        want.get(at).unwrap_or(&"(none)"),
        have.get(at).unwrap_or(&"(none)")
    )]
}
