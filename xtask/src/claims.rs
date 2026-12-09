//! `cargo xtask lint-claims`: every mention of a default in SPEC.md states the value its
//! defaults table gives, and no retired claim reappears. Changelogs are skipped: they record
//! old values on purpose.

use std::collections::BTreeMap;

use regex::Regex;

use crate::spec::Spec;

/// A default from the table in SPEC.md, and the patterns that find its other mentions.
/// Each pattern captures the stated value in group 1.
pub struct Default {
    pub name: &'static str,
    pub patterns: &'static [&'static str],
}

/// A claim a review found wrong and a layer removed. It must not come back in any phrasing
/// the pattern covers.
pub struct Retired {
    pub finding: &'static str,
    pub pattern: &'static str,
}

pub const DEFAULTS: &[Default] = &[
    Default {
        name: "alpha",
        patterns: &[r#"(?:α` \(default |α = |##alpha=|q>)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "min_count_firings",
        patterns: &[r#"(?:fires at least |min_count=)(\d+)(?: times|_firings)"#],
    },
    Default {
        name: "min_count_documents",
        patterns: &[r#"(?:in at least |_firings,)(\d+)(?: different documents|_documents)"#],
    },
    Default {
        name: "effect_floor_log2_ratio",
        patterns: &[r#"(?:\|log2 ratio\| ≥ |abs_log2_ratio>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_kl_contribution_floor",
        patterns: &[r#"(?:bound on `c_j` is ≥ |kl_contrib_lower95>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_seed_match_cosine",
        patterns: &[r#"(?:match with cosine ≥ |seed_match>=)(\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "diffsae_tested_latents",
        patterns: &[r#"(?:top `N` \(default |pooled across tested latents \()(\d+)"#],
    },
    Default {
        name: "diffsae_null_size",
        patterns: &[r#"(?:\d+ × \d+ = |directions:)(\d[\d,]*)"#],
    },
    Default {
        name: "samedict_bootstrap_replicates",
        patterns: &[r#"(?:statistics store \(|bootstrap:)(\d[\d,]*)"#],
    },
    Default {
        name: "samedict_qual_cap",
        patterns: &[
            r#"and at \*\*(\d+)\*\* for the bootstrap z-test"#,
            r#"z-test is capped at (\d+)"#,
        ],
    },
    Default {
        name: "match_null_replicates",
        patterns: &[r#"(?i)at least (\d+) (?:seed )?replicates"#],
    },
    Default {
        name: "split_merge_r2",
        patterns: &[r#"R² ≥ (\d+(?:\.\d+)?)"#],
    },
    Default {
        name: "kl_random_sets",
        patterns: &[r#"(?:those |: )(\d+) (?:random )?(?:feature )?sets"#],
    },
    Default {
        name: "fq_cap",
        patterns: &[r#"P\(real\)\)`, capped at (\d+)"#],
    },
    Default {
        name: "stats_store_documents",
        patterns: &[
            r#"(?:statistics stores\*\* \([^)]*default |--documents )(\d[\d,]*)"#,
            r#"default: (\d[\d,]*) documents"#,
        ],
    },
    Default {
        name: "eval_store_documents",
        patterns: &[r#"(?:evaluation corpus \(default |At )(\d[\d,]*) documents"#],
    },
    Default {
        name: "planted_pairs",
        patterns: &[r#"at least \**(\d+)(?: model)? pairs"#],
    },
    Default {
        name: "planted_variants",
        patterns: &[r#"(\d+) planted variants"#],
    },
    Default {
        name: "flag_a_comparison",
        patterns: &[r#"detection score (?:on held-out data )?(≥|above) threshold"#],
    },
    Default {
        name: "flag_p_comparison",
        patterns: &[r#"AUROC (≥|above) threshold"#],
    },
];

pub const RETIRED: &[Retired] = &[
    Retired {
        finding: "P0-14",
        pattern: r#"any `?0\.x`? change may be breaking"#,
    },
    Retired {
        finding: "P0-14",
        pattern: r#"MUST accept any MINOR version of a MAJOR they support"#,
    },
    Retired {
        finding: "P0-14",
        pattern: r#"fvf_version=0\.6\b"#,
    },
    Retired {
        finding: "P0-20",
        pattern: r#"different weights always get different IDs"#,
    },
    Retired {
        finding: "P0-20",
        pattern: r#"canonical hash of the dictionary weights, so"#,
    },
    Retired {
        finding: "P2a-1",
        pattern: r#"0–2a don't depend on the variant statistics"#,
    },
    Retired {
        finding: "P2a-1",
        pattern: r#"Stop after Phase 2a"#,
    },
    Retired {
        finding: "P2a-5",
        pattern: r#"(?i)coverage on the evaluation corpus"#,
    },
    Retired {
        finding: "P2a-5",
        pattern: r#"evaluation stores\*\* \(§6\.1\) for statistics and KL recovery"#,
    },
    Retired {
        finding: "P2a-18",
        pattern: r#"(detection score|AUROC) above threshold"#,
    },
    Retired {
        finding: "P2b-11",
        pattern: r#"at least (3|three) (seed )?replicates"#,
    },
    Retired {
        finding: "P2b-11",
        pattern: r#"3–5×"#,
    },
    Retired {
        finding: "P2b-12",
        pattern: r#"random directions for `diff-sae`"#,
    },
    Retired {
        finding: "P2b-12",
        pattern: r#"bootstrap:1000|matched_random_directions"#,
    },
    Retired {
        finding: "P3-13",
        pattern: r#"training, matching, diffing, or scoring must be re-run"#,
    },
    Retired {
        finding: "A-1",
        pattern: r#"the pretrained model the CellGemma model card names"#,
    },
    Retired {
        finding: "A-1",
        pattern: r#"Don't use the instruction-tuned"#,
    },
    Retired {
        finding: "A-2",
        pattern: r#"about 1,000 gene tokens the base model"#,
    },
    Retired {
        finding: "A-2",
        pattern: r#"\*\*before the first (gene|added) token\*\*"#,
    },
    Retired {
        finding: "A-3",
        pattern: r#"(?i)use unified keys and values"#,
    },
    Retired {
        finding: "A-14",
        pattern: r#"crosscoder null is deliberately left open"#,
    },
    Retired {
        finding: "A-15",
        pattern: r#"larger than ~1B"#,
    },
    Retired {
        finding: "E-1",
        pattern: r#"safety-research/circuit-tracer"#,
    },
    Retired {
        finding: "E-2",
        pattern: r#"model \"diff\" tool"#,
    },
    Retired {
        finding: "E-3",
        pattern: r#"and follow-up diff-SAE results"#,
    },
    Retired {
        finding: "E-4",
        pattern: r#"about 3 significant digits"#,
    },
    Retired {
        finding: "E-6",
        pattern: r#"with a full example\)"#,
    },
];

/// Values compare as written, except that a comma between digits is a thousands separator:
/// `12,800` and `12800` are the same value.
fn same_value(a: &str, b: &str) -> bool {
    let plain = |s: &str| -> String {
        let chars: Vec<char> = s.chars().collect();
        chars
            .iter()
            .enumerate()
            .filter(|&(i, &c)| {
                !(c == ','
                    && i > 0
                    && chars[i - 1].is_ascii_digit()
                    && chars.get(i + 1).is_some_and(char::is_ascii_digit))
            })
            .map(|(_, &c)| c)
            .collect()
    };
    plain(a) == plain(b)
}

const TABLE_MARKER: &str = "<!-- defaults-table -->";

/// Rows of the defaults table: name → (value, line).
type Rows = BTreeMap<String, (String, usize)>;

/// The defaults table's rows, and the 0-based line range from its marker to its last row.
fn table(spec: &Spec) -> Result<(Rows, std::ops::Range<usize>), String> {
    let start = spec
        .lines
        .iter()
        .position(|l| l.trim() == TABLE_MARKER)
        .ok_or_else(|| format!("SPEC.md has no line {TABLE_MARKER}"))?;
    let rows_start = start + 1;
    let rows_end = spec.lines[rows_start..]
        .iter()
        .position(|l| !l.trim_start().starts_with('|'))
        .map_or(spec.lines.len(), |p| rows_start + p);
    let code = Regex::new(r"^`([^`]+)`$").unwrap();
    let mut rows = BTreeMap::new();
    // Skip the header row and the separator row.
    for index in rows_start + 2..rows_end {
        let cells: Vec<&str> = spec.lines[index].split('|').map(str::trim).collect();
        let (Some(name), Some(value)) = (
            cells.get(1).and_then(|c| code.captures(c)),
            cells.get(2).and_then(|c| code.captures(c)),
        ) else {
            return Err(format!(
                "SPEC.md:{}: a defaults row needs `name` and `value` in its first two cells",
                index + 1
            ));
        };
        rows.insert(name[1].to_owned(), (value[1].to_owned(), index + 1));
    }
    if rows.is_empty() {
        return Err(format!(
            "SPEC.md:{}: the defaults table has no rows",
            start + 1
        ));
    }
    Ok((rows, start..rows_end))
}

pub fn run(spec: &Spec) -> Vec<String> {
    check(spec, DEFAULTS, RETIRED)
}

pub fn check(spec: &Spec, defaults: &[Default], retired_claims: &[Retired]) -> Vec<String> {
    let mut errors = Vec::new();
    // A broken table is reported, and the retired claims are still checked.
    let (rows, table_lines) = match table(spec) {
        Ok(t) => t,
        Err(e) => {
            errors.push(e);
            (Rows::new(), 0..0)
        }
    };
    let in_table = |line: usize| table_lines.contains(&(line - 1));

    let listed: BTreeMap<&str, &Default> = defaults.iter().map(|d| (d.name, d)).collect();
    for (name, (_, line)) in &rows {
        if !listed.contains_key(name.as_str()) {
            errors.push(format!(
                "SPEC.md:{line}: default {name} has no patterns in xtask/src/claims.rs"
            ));
        }
    }
    let mut mentions = 0;
    for default in defaults.iter().filter(|_| !rows.is_empty()) {
        let Some((value, _)) = rows.get(default.name) else {
            errors.push(format!(
                "xtask/src/claims.rs: default {} is not in the SPEC.md defaults table",
                default.name
            ));
            continue;
        };
        for pattern in default.patterns {
            let re = match Regex::new(pattern) {
                Ok(re) => re,
                Err(e) => {
                    errors.push(format!("{}: bad pattern {pattern}: {e}", default.name));
                    continue;
                }
            };
            let mut found = 0;
            for (line, text) in spec.current().filter(|(l, _)| !in_table(*l)) {
                for cap in re.captures_iter(text) {
                    found += 1;
                    if std::env::var_os("XTASK_VERBOSE").is_some() {
                        println!("  {} SPEC.md:{line}: {:?}", default.name, &cap[0]);
                    }
                    match cap.get(1) {
                        Some(stated) if same_value(stated.as_str(), value) => {}
                        Some(stated) => errors.push(format!(
                            "SPEC.md:{line}: {} is {value} in the defaults table, but this line says {}",
                            default.name,
                            stated.as_str()
                        )),
                        None => errors.push(format!(
                            "{}: pattern {pattern} has no group 1",
                            default.name
                        )),
                    }
                }
            }
            if found == 0 {
                errors.push(format!(
                    "{}: pattern {pattern} matches nothing in SPEC.md; remove or fix it",
                    default.name
                ));
            }
            mentions += found;
        }
    }

    let mut retired_present = 0;
    for retired in retired_claims {
        let re = match Regex::new(retired.pattern) {
            Ok(re) => re,
            Err(e) => {
                errors.push(format!("{}: bad pattern: {e}", retired.finding));
                continue;
            }
        };
        for (line, text) in spec.current() {
            if let Some(m) = re.find(text) {
                retired_present += 1;
                errors.push(format!(
                    "SPEC.md:{line}: retired claim ({}) is back: {:?}",
                    retired.finding,
                    m.as_str()
                ));
            }
        }
    }
    println!(
        "lint-claims: {} defaults, {mentions} mentions checked; {} retired claims, {retired_present} lines with one",
        rows.len(),
        retired_claims.len()
    );
    errors
}
