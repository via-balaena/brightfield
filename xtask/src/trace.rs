//! `cargo xtask trace`: every rule SPEC.md defines has a conformance vector or an entry in
//! `formats/pending.json`, and every vector, and every rule reference in SPEC.md, names a rule
//! that exists (SPEC.md §B.13). A reference is either of these:
//! - "rule" or "rules" followed by code spans (`` rules `a`, `b` and `c` ``) that are rule IDs;
//! - any code span in a rule's namespace (the part of its ID before the first `.`), such as
//!   `` `version.nope` ``, which must be a rule or an operation a vector file runs.
//!
//! Mentions of rule IDs outside SPEC.md, as in code comments, are not checked.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::Value;

use crate::spec::Spec;

const RULE_ID: &str = r"^[a-z0-9]+(?:-[a-z0-9]+)*(?:\.[a-z0-9]+(?:-[a-z0-9]+)*)+$";

struct Rule {
    line: usize,
    section: String,
}

fn vector_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("reading {}: {e}", dir.display()))?
        .map(|e| e.map(|e| e.path()).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            vector_files(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
    Ok(())
}

pub fn run(root: &Path, spec: &Spec) -> Vec<String> {
    let mut errors = Vec::new();
    let id_grammar = Regex::new(RULE_ID).unwrap();
    let definition = Regex::new(r"`rule:([^`]+)`").unwrap();
    let reference = Regex::new(r"(?i)\brules? (`[^`]+`(?:(?:,? and |,? or |, )`[^`]+`)*)").unwrap();
    let span = Regex::new(r"`([^`]+)`").unwrap();
    let dotted = Regex::new(r"`([A-Za-z0-9-]+(?:\.[A-Za-z0-9_-]+)+)`").unwrap();

    let mut rules: BTreeMap<String, Rule> = BTreeMap::new();
    let mut references = Vec::new();
    let mut dotted_spans = Vec::new();
    for (line, text) in spec.current() {
        for cap in definition.captures_iter(text) {
            let id = cap[1].to_owned();
            if !id_grammar.is_match(&id) {
                errors.push(format!(
                    "SPEC.md:{line}: `rule:{id}` is not a valid rule ID"
                ));
            } else if let Some(first) = rules.get(&id) {
                errors.push(format!(
                    "SPEC.md:{line}: rule {id} is already defined at line {}",
                    first.line
                ));
            } else {
                let section = spec.section_of(line - 1).to_owned();
                rules.insert(id, Rule { line, section });
            }
        }
        for cap in reference.captures_iter(text) {
            for id in span.captures_iter(&cap[1]) {
                if id_grammar.is_match(&id[1]) {
                    references.push((line, id[1].to_owned()));
                }
            }
        }
        for cap in dotted.captures_iter(text) {
            dotted_spans.push((line, cap[1].to_owned()));
        }
    }
    for (line, id) in &references {
        if !rules.contains_key(id) {
            errors.push(format!(
                "SPEC.md:{line}: refers to rule {id}, which is not defined"
            ));
        }
    }

    let testdata = root.join("formats/testdata");
    let mut files = Vec::new();
    if let Err(e) = vector_files(&testdata, &mut files) {
        errors.push(e);
    }
    let mut vectors: BTreeMap<&str, usize> = BTreeMap::new();
    let mut operations = BTreeSet::new();
    let mut total = 0;
    for path in &files {
        let name = path
            .strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string();
        let doc: Value = match fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        {
            Ok(doc) => doc,
            Err(e) => {
                errors.push(format!("{name}: {e}"));
                continue;
            }
        };
        if let Some(op) = doc["op"].as_str() {
            operations.insert(op.to_owned());
        }
        for vector in doc["vectors"].as_array().into_iter().flatten() {
            total += 1;
            let id = vector["id"].as_str().unwrap_or("(no id)");
            let cited: Vec<&str> = vector["rules"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if cited.is_empty() {
                errors.push(format!("{name}/{id}: names no rule"));
            }
            for rule in cited {
                match rules.get_key_value(rule) {
                    Some((key, _)) => *vectors.entry(key.as_str()).or_default() += 1,
                    None => errors.push(format!("{name}/{id}: rule {rule} is not defined")),
                }
            }
        }
    }

    // A code span in a rule's namespace that names no rule and no operation, wherever it
    // appears ("rule ID `version.nope`", "a rule (`version.Nope`)"). A span already reported
    // as a reference above isn't reported twice.
    let namespaces: BTreeSet<&str> = rules.keys().filter_map(|id| id.split('.').next()).collect();
    for (line, name) in dotted_spans {
        let namespace = name
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if namespaces.contains(namespace.as_str())
            && !rules.contains_key(&name)
            && !operations.contains(&name)
            && !references.contains(&(line, name.clone()))
        {
            errors.push(format!(
                "SPEC.md:{line}: `{name}` is in rule namespace {namespace}, but no rule has that ID and no vector file runs it as an operation"
            ));
        }
    }

    // formats/pending.json: rules that have no vector yet, each with the reason (§B.13).
    let pending_doc: Value = match fs::read_to_string(root.join("formats/pending.json"))
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
    {
        Ok(doc) => doc,
        Err(e) => {
            errors.push(format!("formats/pending.json: {e}"));
            Value::Null
        }
    };
    let mut pending: BTreeMap<String, String> = BTreeMap::new();
    for entry in pending_doc["pending"].as_array().into_iter().flatten() {
        let (Some(id), Some(reason)) = (
            entry["rule"].as_str(),
            entry["reason"].as_str().filter(|r| !r.trim().is_empty()),
        ) else {
            errors.push(
                "formats/pending.json: each entry needs a rule and a non-empty reason".into(),
            );
            continue;
        };
        if !rules.contains_key(id) {
            errors.push(format!(
                "formats/pending.json: rule {id} is not defined in SPEC.md"
            ));
        } else if vectors.contains_key(id) {
            errors.push(format!(
                "formats/pending.json: rule {id} now has vectors; remove it from the list"
            ));
        }
        if pending.insert(id.to_owned(), reason.to_owned()).is_some() {
            errors.push(format!("formats/pending.json: rule {id} is listed twice"));
        }
    }
    for (id, rule) in &rules {
        if !vectors.contains_key(id.as_str()) && !pending.contains_key(id) {
            errors.push(format!(
                "SPEC.md:{}: rule {id} has no conformance vector",
                rule.line
            ));
        }
    }

    // Coverage by section, for the report.
    let mut by_section: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for (id, rule) in &rules {
        let entry = by_section.entry(rule.section.as_str()).or_default();
        entry.0 += 1;
        entry.1 += vectors.get(id.as_str()).copied().unwrap_or(0);
        if pending.contains_key(id) {
            entry.2 += 1;
        }
    }
    println!(
        "trace: {} rules, {total} vectors in {} files",
        rules.len(),
        files.len()
    );
    for (section, (n, v, p)) in &by_section {
        println!("  {section}: {n} rules, {v} vector citations, {p} pending");
    }
    if by_section.is_empty() {
        println!("  (no rules defined yet)");
    }
    errors
}
