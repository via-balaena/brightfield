//! The directory vectors of `id.local-weights-hash` and `output.content-hash` (SPEC.md §B.4.1,
//! §B.5), built on disk: [`files::local_weights_hash`] and [`files::content_hash`] read the real
//! directory and must give each vector's `expected`. The vectors test the rules on a description
//! of a directory; this tests the code that reads one, with real symbolic links (whose targets
//! have other names, as in a Hugging Face cache), named pipes, `.DS_Store` files, nested
//! directories and names that aren't ASCII.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use brightfield_formats::dict;
use brightfield_formats::files;
use serde_json::{Value, json};

fn testdata(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../formats/testdata")
        .join(rel)
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

/// A fresh, empty directory for one vector, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("bf-files-on-disk-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("tree")).unwrap();
        fs::create_dir_all(dir.join("targets")).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mkfifo(path: &Path) {
    let status = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("mkfifo runs");
    assert!(status.success(), "mkfifo {}", path.display());
}

/// Builds the directory a vector's `entries` describe under `scratch/tree`; link targets go in
/// `scratch/targets`, under names unlike the links'. `None` when two entries are the same path on
/// this filesystem (one that ignores case or normalization).
fn build(scratch: &Scratch, entries: &[Value]) -> Option<PathBuf> {
    let tree = scratch.0.join("tree");
    let targets = scratch.0.join("targets");
    let mut sorted: Vec<&Value> = entries.iter().collect();
    sorted.sort_by_key(|e| e["path"].as_str().unwrap().matches('/').count());
    for (n, e) in sorted.into_iter().enumerate() {
        let at = tree.join(e["path"].as_str().unwrap());
        if fs::symlink_metadata(&at).is_ok() {
            return None;
        }
        let link = e["link"].as_bool().unwrap();
        let made = if link {
            targets.join(format!("blob-{n}"))
        } else {
            at.clone()
        };
        match e["kind"].as_str().unwrap() {
            "file" => fs::write(&made, hex_bytes(e["data"].as_str().unwrap())).unwrap(),
            "directory" => fs::create_dir(&made).unwrap(),
            "other" => mkfifo(&made),
            "missing" => {}
            kind => panic!("kind {kind}"),
        }
        if link {
            symlink(&made, &at).unwrap();
        }
    }
    Some(tree)
}

/// A function that hashes a directory on disk.
type DirHash = fn(&Path) -> std::io::Result<Result<[u8; 32], files::Refused>>;

fn run(rel: &str, key: &str, hash: DirHash) {
    let doc: Value = serde_json::from_str(&fs::read_to_string(testdata(rel)).unwrap()).unwrap();
    let (mut built, mut skipped) = (0, Vec::new());
    for (i, v) in doc["vectors"].as_array().unwrap().iter().enumerate() {
        let id = v["id"].as_str().unwrap();
        let scratch = Scratch::new(&format!("{key}-{i}"));
        let Some(tree) = build(&scratch, v["input"]["entries"].as_array().unwrap()) else {
            skipped.push(id.to_owned());
            continue;
        };
        let got = match hash(&tree).unwrap() {
            Ok(h) => {
                let h = dict::hex(&h);
                if key == "local_weights_hash" {
                    json!({"outcome": "accept", key: h, "rev7": &h[..7]})
                } else {
                    json!({"outcome": "accept", key: h})
                }
            }
            Err(_) => json!({"outcome": "reject"}),
        };
        assert_eq!(got, v["expected"], "{rel}: vector {id}, built on disk");
        built += 1;
    }
    println!("{rel}: {built} vectors built on disk; not buildable on this filesystem: {skipped:?}");
    assert!(
        skipped.is_empty(),
        "{rel}: these vectors couldn't be built here: {skipped:?}"
    );
}

#[test]
fn local_weights_hash_vectors_on_disk() {
    run(
        "id/local-weights-hash.json",
        "local_weights_hash",
        files::local_weights_hash,
    );
}

#[test]
fn content_hash_vectors_on_disk() {
    run(
        "output/content-hash.json",
        "content_hash",
        files::content_hash,
    );
}

/// A model directory with `config.json` and one weights file, in a fresh scratch directory.
fn model_dir(tag: &str) -> (Scratch, PathBuf) {
    let scratch = Scratch::new(tag);
    let tree = scratch.0.join("tree");
    fs::write(tree.join("config.json"), b"{}").unwrap();
    fs::write(tree.join("model.safetensors"), b"w").unwrap();
    (scratch, tree)
}

#[test]
fn a_loop_of_links_resolves_to_nothing() {
    let (_scratch, tree) = model_dir("loop");
    let before = files::local_weights_hash(&tree).unwrap().unwrap();
    symlink("b", tree.join("a")).unwrap();
    symlink("a", tree.join("b")).unwrap();
    // `a` and `b` aren't identity files' names, so the local weights hash doesn't check them.
    assert_eq!(files::local_weights_hash(&tree).unwrap().unwrap(), before);
    let refusal = files::content_hash(&tree).unwrap().unwrap_err();
    assert!(refusal.0.contains("resolves to nothing"), "{refusal}");
    symlink("c.safetensors", tree.join("c.safetensors")).unwrap();
    let refusal = files::local_weights_hash(&tree).unwrap().unwrap_err();
    assert!(refusal.0.contains("isn't a file"), "{refusal}");
}

/// Restores the permissions of the directories a test locked, so they can be removed.
struct Locked(Vec<PathBuf>);

impl Drop for Locked {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        for dir in &self.0 {
            let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755));
        }
    }
}

#[test]
fn what_cannot_be_reached_or_read_gives_no_hash() {
    use std::os::unix::fs::PermissionsExt;
    let (scratch, tree) = model_dir("unreadable");
    let hidden = scratch.0.join("targets/hidden");
    fs::create_dir(&hidden).unwrap();
    fs::write(hidden.join("w"), b"w").unwrap();
    let sub = tree.join("sub");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("f"), b"f").unwrap();
    let _locked = Locked(vec![hidden.clone(), sub.clone()]);
    for dir in [&hidden, &sub] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o000)).unwrap();
    }
    if fs::read_dir(&sub).is_ok() {
        println!("not run: this user can read a directory whose mode is 000");
        return;
    }
    // A link into a directory that can't be opened resolves to nothing, so an identity file's
    // name on it is refused.
    symlink(hidden.join("w"), tree.join("extra.safetensors")).unwrap();
    let refusal = files::local_weights_hash(&tree).unwrap().unwrap_err();
    assert!(refusal.0.contains("isn't a file"), "{refusal}");
    fs::remove_file(tree.join("extra.safetensors")).unwrap();
    // The local weights hash doesn't read subdirectories; the content hash must list `sub`.
    assert!(files::local_weights_hash(&tree).unwrap().is_ok());
    assert!(files::content_hash(&tree).is_err());
}
