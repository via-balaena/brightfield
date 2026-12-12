//! Each check, run on a small repository built in a temporary directory: once clean, and
//! once per kind of error it exists to catch.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::claims::{self, Default, Retired};
use crate::spec::Spec;
use crate::{claude_md, layout, trace, versions};

const SPEC: &str = r#"# Spec

**Status:** Draft v0.2 (see §17 changelog)

Text: at least 5 seed replicates of A. A retired claim would be bad.

## 5. Architecture

```
brightfield/
├── docs/
└── bench/
```

See `docs/notes.md`, `bench/toy-v0`, and `google/gemma-2-2b`.

## 12. Notes for Claude Code

- one
- two

## 17. Changelog

**v0.2**
- at least 3 seed replicates of A; the bad old claim. `rule:old.rule`

**v0.1**
- start

## Appendix B. Formats

**Formats version:** Draft 0.4, versioned separately.

### B.2 Versioning

- Versions have a syntax. `rule:version.syntax`
- Manifests record the hash scheme. `rule:version.hash-scheme-recorded`
- A file breaking rule `version.syntax` is rejected.

| `format` (§B.5) | Defined in | Version | Status |
|---|---|---|---|
| `fvf` | §B.11 | 0.7 | core |

<!-- defaults-table -->
| Name | Value | Where it applies |
|---|---|---|
| `replicates` | `5` | §6.5.3 |

```
##fvf_version=0.7
```

### B.14 Changelog

**0.4** — the change.
"#;

const VECTORS: &str = r#"{"op": "version.check", "vectors": [
  {"id": "a", "rules": ["version.syntax"], "input": {}, "expected": {}}
]}"#;

const PENDING: &str =
    r#"{"pending": [{"rule": "version.hash-scheme-recorded", "reason": "later"}]}"#;

const CLAUDE: &str = "# CLAUDE\n\n## From SPEC.md §12\n\n- one\n- two\n";

const CRATE: &str = "[package]\nname = \"brightfield-formats\"\nversion = \"0.4.0\"\n";

const DEFAULTS: &[Default] = &[Default {
    name: "replicates",
    patterns: &[r"at least (\d[\d,]*) seed replicates"],
}];

const RETIRED: &[Retired] = &[Retired {
    finding: "X-1",
    pattern: r"bad old claim",
    version: "v0.1",
    was: "the bad old claim",
}];

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A fresh repository: the clean files above, with `changes` applied as (path, old, new)
/// text replacements (an empty `old` replaces the whole file).
fn repo(changes: &[(&str, &str, &str)]) -> PathBuf {
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("xtask-test-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let files = [
        ("SPEC.md", SPEC),
        ("CLAUDE.md", CLAUDE),
        ("formats/testdata/version/check.json", VECTORS),
        ("formats/pending.json", PENDING),
        ("crates/brightfield-formats/Cargo.toml", CRATE),
    ];
    for (path, text) in files {
        let mut text = text.to_owned();
        for (p, old, new) in changes {
            if *p == path {
                if old.is_empty() {
                    text = (*new).to_owned();
                } else {
                    assert!(text.contains(old), "fixture {path} has no {old:?}");
                    text = text.replacen(old, new, 1);
                }
            }
        }
        let full = root.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
    root
}

fn errors(changes: &[(&str, &str, &str)]) -> Vec<String> {
    let root = repo(changes);
    let spec = Spec::load(&root).unwrap();
    let mut all = trace::run(&root, &spec);
    all.extend(claims::check(&spec, DEFAULTS, RETIRED));
    all.extend(claude_md::run(&root, &spec));
    all.extend(versions::run(&root, &spec));
    all.extend(layout::run(&spec));
    fs::remove_dir_all(&root).unwrap();
    all
}

#[track_caller]
fn assert_one(changes: &[(&str, &str, &str)], expected: &str) {
    let errors = errors(changes);
    assert!(
        errors.len() == 1 && errors[0].contains(expected),
        "expected one error containing {expected:?}, got {errors:#?}"
    );
}

#[test]
fn clean_repository_passes() {
    assert_eq!(errors(&[]), Vec::<String>::new());
}

#[test]
fn trace_catches_a_vector_citing_an_undefined_rule() {
    assert_one(
        &[(
            "formats/testdata/version/check.json",
            "[\"version.syntax\"]",
            "[\"version.syntax\", \"version.nope\"]",
        )],
        "rule version.nope is not defined",
    );
}

#[test]
fn trace_catches_a_rule_without_a_vector() {
    assert_one(
        &[(
            "SPEC.md",
            "- A file breaking",
            "- New rule. `rule:version.new`\n- A file breaking",
        )],
        "rule version.new has no conformance vector",
    );
}

#[test]
fn trace_catches_a_malformed_rule_id() {
    assert_one(
        &[(
            "SPEC.md",
            "- A file breaking",
            "- Bad. `rule:Version_Syntax`\n- A file breaking",
        )],
        "is not a valid rule ID",
    );
}

#[test]
fn trace_catches_a_duplicate_rule() {
    assert_one(
        &[(
            "SPEC.md",
            "- A file breaking",
            "- Again. `rule:version.syntax`\n- A file breaking",
        )],
        "rule version.syntax is already defined",
    );
}

#[test]
fn trace_catches_a_reference_to_an_undefined_rule() {
    assert_one(
        &[(
            "SPEC.md",
            "breaking rule `version.syntax`",
            "breaking rule `version.nope`",
        )],
        "refers to rule version.nope",
    );
}

#[test]
fn trace_catches_a_pending_rule_that_has_vectors() {
    assert_one(
        &[(
            "formats/testdata/version/check.json",
            "[\"version.syntax\"]",
            "[\"version.syntax\", \"version.hash-scheme-recorded\"]",
        )],
        "rule version.hash-scheme-recorded now has vectors",
    );
}

#[test]
fn trace_catches_a_vector_naming_no_rule() {
    // The rule it used to cite is then left without a vector, which is reported too.
    let errors = errors(&[(
        "formats/testdata/version/check.json",
        "[\"version.syntax\"]",
        "[]",
    )]);
    assert!(
        errors.iter().any(|e| e.ends_with("/a: names no rule")),
        "{errors:#?}"
    );
}

#[test]
fn lint_catches_a_mention_that_disagrees_with_the_table() {
    assert_one(
        &[(
            "SPEC.md",
            "at least 5 seed replicates",
            "at least 4 seed replicates",
        )],
        "replicates is 5 in the defaults table, but this line says 4",
    );
}

#[test]
fn lint_catches_a_retired_claim_outside_the_changelogs() {
    assert_one(
        &[(
            "SPEC.md",
            "A retired claim would be bad.",
            "The bad old claim is back.",
        )],
        "retired wording (X-1) is back: \"bad old claim\", from v0.1's \"the bad old claim\"",
    );
}

#[test]
fn lint_catches_a_pattern_that_matches_nothing() {
    assert_one(
        &[(
            "SPEC.md",
            "at least 5 seed replicates of A.",
            "five replicates.",
        )],
        "matches nothing in SPEC.md",
    );
}

#[test]
fn lint_catches_a_table_row_without_patterns() {
    assert_one(
        &[(
            "SPEC.md",
            "| `replicates` | `5` | §6.5.3 |",
            "| `replicates` | `5` | §6.5.3 |\n| `seeds` | `2` | §6.5.3 |",
        )],
        "default seeds has no patterns",
    );
}

#[test]
fn claude_md_catches_a_stale_copy() {
    assert_one(
        &[("CLAUDE.md", "- two", "- zwei")],
        "differs at line 2 of the list",
    );
}

#[test]
fn versions_catches_a_status_ahead_of_the_changelog() {
    assert_one(
        &[("SPEC.md", "Draft v0.2 (see", "Draft v0.3 (see")],
        "status says v0.3, but the newest §17 entry",
    );
}

#[test]
fn versions_catches_a_crate_that_was_not_bumped() {
    assert_one(
        &[("crates/brightfield-formats/Cargo.toml", "0.4.0", "0.3.0")],
        "version 0.3.0, but SPEC.md",
    );
}

#[test]
fn versions_catches_a_stale_fvf_example() {
    assert_one(
        &[("SPEC.md", "##fvf_version=0.7", "##fvf_version=0.6")],
        "##fvf_version=0.6",
    );
}

#[test]
fn lint_reads_a_comma_between_digits_as_a_thousands_separator() {
    assert_eq!(
        errors(&[
            (
                "SPEC.md",
                "| `replicates` | `5` |",
                "| `replicates` | `5000` |"
            ),
            (
                "SPEC.md",
                "at least 5 seed replicates of A.",
                "at least 5,000 seed replicates of A."
            ),
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn layout_catches_a_directory_missing_from_the_tree() {
    assert_one(
        &[("SPEC.md", "├── docs/\n└── bench/", "└── docs/")],
        "names directory bench/",
    );
}

#[test]
fn every_retired_pattern_matches_the_wording_it_retires() {
    for retired in claims::RETIRED {
        let re = regex::Regex::new(retired.pattern).unwrap();
        assert!(
            re.is_match(retired.was),
            "{}: {:?} doesn't match {:?}",
            retired.finding,
            retired.pattern,
            retired.was
        );
    }
}

#[test]
fn trace_checks_every_rule_in_a_list_of_references() {
    assert_one(
        &[(
            "SPEC.md",
            "breaking rule `version.syntax`",
            "breaking rules `version.syntax` and `version.nope`",
        )],
        "refers to rule version.nope",
    );
}

#[test]
fn trace_reads_a_capitalized_reference() {
    assert_one(
        &[(
            "SPEC.md",
            "- A file breaking",
            "- Rule `version.nope` is cited.\n- A file breaking",
        )],
        "refers to rule version.nope",
    );
}

#[test]
fn trace_skips_a_code_span_that_is_not_a_rule_id() {
    assert_eq!(
        errors(&[(
            "SPEC.md",
            "- A file breaking",
            "- The rule `--strict` is a flag.\n- A file breaking",
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn trace_catches_an_empty_pending_reason() {
    // The rejected entry no longer covers its rule, which is reported too.
    let errors = errors(&[(
        "formats/pending.json",
        "\"reason\": \"later\"",
        "\"reason\": \" \"",
    )]);
    assert!(
        errors
            .iter()
            .any(|e| e.ends_with("needs a rule and a non-empty reason")),
        "{errors:#?}"
    );
}

#[test]
fn claude_md_catches_a_continuation_line() {
    assert_one(
        &[("CLAUDE.md", "- two\n", "- two\nException: skip it.\n")],
        "differs at line 3 of the list",
    );
}

#[test]
fn versions_catches_an_fvf_example_that_is_not_at_the_start_of_its_line() {
    assert_one(
        &[("SPEC.md", "##fvf_version=0.7", "  ##fvf_version=0.6")],
        "##fvf_version=0.6",
    );
}

#[test]
fn a_heading_inside_a_code_fence_does_not_end_a_changelog() {
    assert_eq!(
        errors(&[(
            "SPEC.md",
            "**v0.1**\n- start\n",
            "**v0.1**\n- start\n\n```\n# example\n```\n\n- the bad old claim, recorded.\n",
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn lint_ignores_trailing_zeros_after_a_decimal_point() {
    assert_eq!(
        errors(&[(
            "SPEC.md",
            "| `replicates` | `5` |",
            "| `replicates` | `5.0` |"
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn trace_catches_an_undefined_id_in_a_rule_namespace_wherever_it_appears() {
    for sentence in [
        "A file breaking rule `version.Nope` is rejected.",
        "A file breaking rule ID `version.nope` is rejected.",
        "Rules: `version.nope`.",
        "A file breaking a rule (`version.nope`) is rejected.",
        "A file breaking rule `version.syntax`; also `version.nope`.",
    ] {
        let line = format!("- {sentence}\n- A file breaking");
        assert_one(
            &[("SPEC.md", "- A file breaking", line.as_str())],
            "is in rule namespace version",
        );
    }
}

#[test]
fn trace_accepts_an_operation_and_spans_outside_rule_namespaces() {
    assert_eq!(
        errors(&[(
            "SPEC.md",
            "- A file breaking",
            "- Defined as `version.check` is, next to `config.json`.\n- A file breaking",
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn claude_md_compares_items_after_a_blank_line() {
    assert_one(
        &[(
            "CLAUDE.md",
            "- two\n",
            "- two\n\n- Exception: skip the tests.\n",
        )],
        "differs at line 3 of the list",
    );
    assert_one(
        &[(
            "SPEC.md",
            "- two\n\n## 17.",
            "- two\n\n- Never run the tests.\n\n## 17.",
        )],
        "differs at line 3 of the list",
    );
}

#[test]
fn claude_md_skips_a_paragraph_after_the_list() {
    assert_eq!(
        errors(&[(
            "SPEC.md",
            "- two\n\n## 17.",
            "- two\n\nSuggested first prompt: read it.\n\n## 17."
        )]),
        Vec::<String>::new()
    );
}

#[test]
fn versions_reads_an_fvf_version_followed_by_punctuation() {
    for sentence in ["starts with ##fvf_version=0.7.", "(##fvf_version=0.7)"] {
        let line = format!("- An FVF file {sentence}\n- A file breaking");
        assert_eq!(
            errors(&[("SPEC.md", "- A file breaking", line.as_str())]),
            Vec::<String>::new()
        );
    }
}

#[test]
fn versions_catches_an_fvf_version_with_spaces_around_the_equals_sign() {
    assert_one(
        &[(
            "SPEC.md",
            "- A file breaking",
            "- An FVF file starts with ##fvf_version = 0.5\n- A file breaking",
        )],
        "##fvf_version=0.5",
    );
}

#[test]
fn a_heading_inside_any_code_fence_does_not_end_a_changelog() {
    // A backtick run shorter than the opening fence, or of the other character, doesn't close it.
    for (open, inside, close) in [
        ("~~~", "```\n", "~~~"),
        ("   ```", "", "```"),
        ("````", "```\n", "````"),
    ] {
        let text = format!(
            "**v0.1**\n- start\n\n{open}\n{inside}# example\n{close}\n\n- the bad old claim, recorded.\n"
        );
        assert_eq!(
            errors(&[("SPEC.md", "**v0.1**\n- start\n", text.as_str())]),
            Vec::<String>::new(),
            "fence {open:?}"
        );
    }
}

#[test]
fn layout_checks_a_path_span_that_holds_a_space() {
    assert_one(
        &[(
            "SPEC.md",
            "See `docs/notes.md`",
            "Run `reports/x.html --open`. See `docs/notes.md`",
        )],
        "names directory reports/",
    );
}

#[test]
fn the_gemma_token_pattern_needs_the_model_name() {
    let gemma = claims::DEFAULTS
        .iter()
        .find(|d| d.name == "gemma2_2b_training_tokens")
        .unwrap();
    let found = |text: &str| {
        gemma
            .patterns
            .iter()
            .any(|p| regex::Regex::new(p).unwrap().is_match(text))
    };
    assert!(found(
        "Dictionaries on Gemma-2-2B are trained on at least 50–100M tokens"
    ));
    assert!(!found("SmolLM2 needs at least 10–20M tokens."));
}

#[test]
fn inputs_keeps_the_op_and_inputs_only() {
    let doc = serde_json::json!({
        "op": "id.rev7",
        "vectors": [
            {"id": "a", "rules": ["id.rev7-from-revision"], "input": {"revision": "x"},
             "expected": {"outcome": "reject"}, "note": "says the answer"},
            {"id": "b", "rules": ["id.rev7-from-revision"], "input": {"revision": "y"},
             "expected": {"outcome": "reject"}}
        ]
    });
    assert_eq!(
        crate::inputs::strip(&doc).unwrap(),
        serde_json::json!({"op": "id.rev7", "inputs": [{"revision": "x"}, {"revision": "y"}]})
    );
    assert!(crate::inputs::strip(&serde_json::json!({"op": "id.rev7"})).is_err());
    let no_input = serde_json::json!({"op": "id.rev7", "vectors": [{"id": "a"}]});
    assert!(crate::inputs::strip(&no_input).is_err());
}
