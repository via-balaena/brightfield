//! Hashes over sets of files (SPEC.md §B.3, rule `hash.file-set`): a local model directory's
//! weights hash (§B.4.1, rules `id.local-files` and `id.local-weights-hash`) and an output
//! directory's content hash (§B.5, rule `output.content-hash`).
//!
//! The rules choose files from a directory's entries ([`local_files`], [`content_files`]); the
//! file-set hash then covers each chosen file's path, length and SHA-256 ([`file_set_hash`]).
//! [`local_weights_hash`] and [`content_hash`] apply them to a directory on disk.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use sha2::{Digest, Sha256};

/// What a directory entry is, after following it if it is a symbolic link (§B.3, "Directories in
/// operations").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Directory,
    /// A symbolic link that resolves to nothing: its target doesn't exist or can't be reached.
    Missing,
    /// Anything else, such as a named pipe.
    Other,
}

/// One entry under a directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The entry's path relative to the directory: its names joined by `/`, as bytes, since a
    /// name on disk need not be UTF-8.
    pub path: Vec<u8>,
    pub kind: Kind,
    /// Whether the entry is a symbolic link; `kind` is then what it resolves to.
    pub link: bool,
}

/// Why a rule refuses a directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Refused {}

fn refused<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}

fn shown(path: &[u8]) -> String {
    String::from_utf8_lossy(path).into_owned()
}

/// Rule `hash.file-set`: SHA-256 over each file's path, byte length and SHA-256, in order of
/// the paths' bytes. Each item is `(path, byte length, SHA-256 of the bytes)`.
pub fn file_set_hash(files: &[(&[u8], u64, [u8; 32])]) -> [u8; 32] {
    let mut sorted: Vec<&(&[u8], u64, [u8; 32])> = files.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let mut h = Sha256::new();
    for (path, len, digest) in sorted {
        h.update((path.len() as u64).to_le_bytes());
        h.update(path);
        h.update(len.to_le_bytes());
        h.update(digest);
    }
    h.finalize().into()
}

/// Rule `id.local-files`: the indexes of a model directory's identity files among `entries`.
/// Only entries directly in the directory are considered; names are compared as bytes.
pub fn local_files(entries: &[Entry]) -> Result<Vec<usize>, Refused> {
    let mut chosen = Vec::new();
    let (mut config, mut weights) = (false, false);
    for (i, e) in entries.iter().enumerate() {
        let name = e.path.as_slice();
        if name.contains(&b'/') {
            continue;
        }
        let is_weights = name.ends_with(b".safetensors") && !name.starts_with(b".");
        if !(is_weights || name == b"config.json" || name == b"model.safetensors.index.json") {
            continue;
        }
        if std::str::from_utf8(name).is_err() {
            return refused(format!("the name {:?} isn't UTF-8", shown(name)));
        }
        if e.kind != Kind::File {
            return refused(format!("{} isn't a file", shown(name)));
        }
        config |= name == b"config.json";
        weights |= is_weights;
        chosen.push(i);
    }
    if !config {
        return refused("the directory has no config.json");
    }
    if !weights {
        return refused("the directory has no .safetensors file");
    }
    Ok(chosen)
}

/// Whether rule `output.content-hash` leaves out the entry at `path`, with everything under it.
fn left_out(path: &[u8]) -> bool {
    let mut names = path.split(|b| *b == b'/');
    names.clone().next() == Some(b"manifest.json".as_slice())
        || names.any(|name| name.starts_with(b"."))
}

/// Rule `output.content-hash`: the indexes of a directory's content files among `entries`.
pub fn content_files(entries: &[Entry]) -> Result<Vec<usize>, Refused> {
    let mut chosen = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let path = e.path.as_slice();
        if left_out(path) {
            continue;
        }
        if std::str::from_utf8(path).is_err() {
            return refused(format!("the path {:?} isn't UTF-8", shown(path)));
        }
        match (e.kind, e.link) {
            (Kind::File, _) => chosen.push(i),
            (Kind::Directory, false) => {}
            (Kind::Directory, true) => {
                return refused(format!("{} is a link to a directory", shown(path)));
            }
            (Kind::Missing, _) => return refused(format!("{} resolves to nothing", shown(path))),
            (Kind::Other, _) => {
                return refused(format!("{} is neither a file nor a directory", shown(path)));
            }
        }
    }
    Ok(chosen)
}

/// A name's bytes: on Unix, the bytes the filesystem holds. Elsewhere they are `OsStr`'s own
/// encoding, a superset of UTF-8. On Windows std writes an unpaired surrogate as bytes that
/// aren't UTF-8 (WTF-8), so the rules refuse such a name; std documents the superset, not that.
/// Nothing here runs outside Unix.
fn name_bytes(name: &std::ffi::OsStr) -> Vec<u8> {
    name.as_encoded_bytes().to_vec()
}

/// The entries under `dir` that `left_out` doesn't leave out, with their paths on disk; an entry
/// left out, and everything under it, isn't looked at. When `recursive`, it descends into each
/// subdirectory that isn't a link.
fn scan(
    dir: &Path,
    recursive: bool,
    left_out: fn(&[u8]) -> bool,
) -> io::Result<Vec<(Entry, PathBuf)>> {
    let mut out = Vec::new();
    let mut pending = vec![(dir.to_path_buf(), Vec::new())];
    while let Some((at, prefix)) = pending.pop() {
        for item in fs::read_dir(&at)? {
            let item = item?;
            let mut path = prefix.clone();
            if !path.is_empty() {
                path.push(b'/');
            }
            path.extend(name_bytes(&item.file_name()));
            if left_out(&path) {
                continue;
            }
            let on_disk = item.path();
            // From the listing, so that a link in a directory that can be listed but not searched
            // is known as a link (test `a_directory_that_can_be_listed_but_not_searched`).
            let link = item.file_type()?.is_symlink();
            let kind = match fs::metadata(&on_disk) {
                Ok(m) if m.is_file() => Kind::File,
                Ok(m) if m.is_dir() => Kind::Directory,
                Ok(_) => Kind::Other,
                // A link whose target can't be reached, whatever the reason, resolves to nothing.
                Err(_) if link => Kind::Missing,
                Err(e) => return Err(e),
            };
            if recursive && kind == Kind::Directory && !link {
                pending.push((on_disk.clone(), path.clone()));
            }
            out.push((Entry { path, kind, link }, on_disk));
        }
    }
    Ok(out)
}

/// SHA-256 and byte length of a file's contents.
fn file_digest(path: &Path) -> io::Result<(u64, [u8; 32])> {
    let mut file = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut len = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        len += n as u64;
    }
    Ok((len, h.finalize().into()))
}

/// A file's byte length and SHA-256, once a worker has read it.
type FileDigest = Mutex<Option<io::Result<(u64, [u8; 32])>>>;

/// The file-set hash of the chosen files `(path, file on disk)`, hashing the files in parallel.
fn hash_files(chosen: &[(&[u8], &Path)]) -> io::Result<[u8; 32]> {
    let digests: Vec<FileDigest> = chosen.iter().map(|_| Mutex::new(None)).collect();
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(chosen.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((_, path)) = chosen.get(i) else {
                        break;
                    };
                    *digests[i].lock().unwrap() = Some(file_digest(path));
                }
            });
        }
    });
    let mut files = Vec::with_capacity(chosen.len());
    for ((path, _), digest) in chosen.iter().zip(digests) {
        let (len, sha) = digest
            .into_inner()
            .unwrap()
            .expect("every file is hashed")?;
        files.push((*path, len, sha));
    }
    Ok(file_set_hash(&files))
}

/// Rule `id.local-weights-hash`: the local weights hash of the model directory `dir`. The outer
/// error is a failure to read; the inner one, rule `id.local-files` refusing the directory.
pub fn local_weights_hash(dir: &Path) -> io::Result<Result<[u8; 32], Refused>> {
    let entries = scan(dir, false, |_| false)?;
    let plain: Vec<Entry> = entries.iter().map(|(e, _)| e.clone()).collect();
    let chosen = match local_files(&plain) {
        Ok(chosen) => chosen,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let files: Vec<(&[u8], &Path)> = chosen
        .iter()
        .map(|&i| (entries[i].0.path.as_slice(), entries[i].1.as_path()))
        .collect();
    hash_files(&files).map(Ok)
}

/// Rule `output.content-hash`: the content hash of the output directory `dir`. The outer error is
/// a failure to read; the inner one, the rule refusing the directory.
pub fn content_hash(dir: &Path) -> io::Result<Result<[u8; 32], Refused>> {
    let entries = scan(dir, true, left_out)?;
    let plain: Vec<Entry> = entries.iter().map(|(e, _)| e.clone()).collect();
    let chosen = match content_files(&plain) {
        Ok(chosen) => chosen,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let files: Vec<(&[u8], &Path)> = chosen
        .iter()
        .map(|&i| (entries[i].0.path.as_slice(), entries[i].1.as_path()))
        .collect();
    hash_files(&files).map(Ok)
}
