//! `cargo xtask inputs <dir>`: writes, for each vector file under `formats/testdata/`, a file of
//! the same relative path under `<dir>` that holds only the operation and the vectors' inputs,
//! as `{"op": OP, "inputs": [...]}`, without `expected`, `id`, `rules` or `note`. Another
//! implementation can then compute the inputs' results without seeing the expected values
//! (`docs/pilots/n1-pilot.md`).

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

/// The inputs-only form of one vector file.
pub fn strip(doc: &Value) -> Result<Value, String> {
    let op = doc
        .get("op")
        .and_then(Value::as_str)
        .ok_or("no string op")?;
    let vectors = doc
        .get("vectors")
        .and_then(Value::as_array)
        .ok_or("no vectors array")?;
    let inputs = vectors
        .iter()
        .map(|v| v.get("input").cloned().ok_or("a vector has no input"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({"op": op, "inputs": inputs}))
}

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(fs::DirEntry::path);
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "json") {
            out.push(path);
        }
    }
    Ok(())
}

pub fn run(root: &Path, out_dir: &Path) -> Vec<String> {
    let testdata = root.join("formats/testdata");
    let mut files = Vec::new();
    if let Err(e) = walk(&testdata, &mut files) {
        return vec![format!("{}: {e}", testdata.display())];
    }
    let mut errors = Vec::new();
    for path in files {
        let rel = path.strip_prefix(&testdata).expect("under testdata");
        let written = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
            .and_then(|doc| strip(&doc))
            .and_then(|stripped| {
                let target = out_dir.join(rel);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                fs::write(&target, format!("{stripped:#}\n")).map_err(|e| e.to_string())
            });
        if let Err(e) = written {
            errors.push(format!("{}: {e}", rel.display()));
        }
    }
    errors
}
