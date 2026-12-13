//! `cargo xtask layout`: every code span in SPEC.md that starts with a path (`bench/toy-v0`,
//! `invariance/`) names a top-level entry of the §5 tree, or a first segment `NOT_ROOT` lists.
//! Paths later in a span (`` `--out reports/x.html` ``) and paths in code blocks are not
//! checked.

use std::collections::BTreeSet;

use regex::Regex;

use crate::spec::Spec;

/// First path segments that aren't top-level directories of the repository.
const NOT_ROOT: &[(&str, &str)] = &[
    ("google", "a Hugging Face organization, in model IDs"),
    (
        "generator",
        "a directory inside a truth-set package (§B.12.4)",
    ),
    ("truth", "a directory inside a truth-set package (§B.12)"),
    ("models", "a directory inside a truth-set package (§B.12.1)"),
];

/// Top-level names in the first code block after the `## 5. ` heading.
fn tree(spec: &Spec) -> Option<(BTreeSet<String>, usize)> {
    let start = spec.lines.iter().position(|l| l.starts_with("## 5. "))?;
    let open = start
        + spec.lines[start..]
            .iter()
            .position(|l| l.starts_with("```"))?;
    let entry = Regex::new(r"^[├└]── ([^/ ]+)/?").unwrap();
    let names = spec.lines[open + 1..]
        .iter()
        .take_while(|l| !l.starts_with("```"))
        .filter_map(|l| entry.captures(l).map(|c| c[1].to_owned()))
        .collect();
    Some((names, open + 1))
}

pub fn run(spec: &Spec) -> Vec<String> {
    let Some((names, line)) = tree(spec) else {
        return vec!["SPEC.md: no code block after the \"## 5. \" heading".to_owned()];
    };
    let path = Regex::new(r"`([a-z][a-z0-9_.-]*)/[^`]*`").unwrap();
    let mut errors = Vec::new();
    let mut checked = 0;
    for (n, text) in spec.current() {
        for cap in path.captures_iter(text) {
            checked += 1;
            let first = &cap[1];
            if !names.contains(first) && !NOT_ROOT.iter().any(|(name, _)| *name == first) {
                errors.push(format!(
                    "SPEC.md:{n}: {} names directory {first}/, which the §5 tree (line {line}) doesn't list",
                    &cap[0]
                ));
            }
        }
    }
    println!(
        "layout: §5 tree has {} top-level entries; {checked} backticked paths checked",
        names.len()
    );
    errors
}
