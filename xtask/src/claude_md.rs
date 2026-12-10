//! `cargo xtask claude-md`: the list items in CLAUDE.md's "From SPEC.md §12" section are the list
//! items in SPEC.md §12, line for line. Every `- ` item up to the next heading counts, with its
//! continuation lines and sub-bullets, wherever blank lines fall between items. A paragraph that
//! isn't part of an item, such as §12's suggested first prompt, isn't compared.

use std::fs;
use std::path::Path;

use crate::spec::Spec;

/// The list items under the heading that starts with `heading`, up to the next heading. A line
/// belongs to an item if it starts one (`- `), is indented, or follows an item's line with no
/// blank line between; a blank line followed by an unindented line ends the item.
fn list<'a>(lines: &'a [String], heading: &str) -> Option<Vec<&'a str>> {
    let start = lines.iter().position(|l| l.starts_with(heading))?;
    let mut items = Vec::new();
    let (mut in_item, mut after_blank) = (false, false);
    for line in lines[start + 1..]
        .iter()
        .take_while(|l| !l.starts_with('#'))
    {
        if line.trim().is_empty() {
            after_blank = true;
            continue;
        }
        let indented = line.starts_with(' ') || line.starts_with('\t');
        in_item = line.starts_with("- ") || (in_item && (indented || !after_blank));
        if in_item {
            items.push(line.as_str());
        }
        after_blank = false;
    }
    (!items.is_empty()).then_some(items)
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
