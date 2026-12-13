# Readings for Section B.5 (Common manifest)

This file covers `rule:output.content-hash` and Operation `output.content-hash`, the sole rule ID and operation defined in Section B.5.

---

## `rule:output.content-hash`

### Point 1: Whether "directly in the directory" modifies dot-entries or only `manifest.json`
- **Quote:** "Left out, with everything under them, are the entry `manifest.json` directly in the directory and every entry whose name starts with `.`."
- **Readings:**
  - **Reading A:** "directly in the directory" attaches only to "the entry `manifest.json`". Thus `"manifest.json"` is left out only at the root (while a nested `"dictionary.bfdict/manifest.json"`, as in a `.bfmap` directory in Section B.6.1, IS hashed as a content file), whereas an entry whose own name (final path component) starts with `"."` is left out at **any** depth (along with everything under it if it is a directory, e.g. `".hidden/a"`, `"sub/.DS_Store"`, or `"sub/.cache/x"`).
  - **Reading B:** "directly in the directory" attaches to both noun phrases, so only top-level dot-entries (like `".git"`) are left out, while nested dot-entries (like `"shards/.DS_Store"`) are NOT left out (hashed if files, and refused if broken symlinks or special files).
  - **Reading C:** Excluding `"manifest.json"` at any depth as well as dot-entries at any depth.
- **Distinguishing input:** (1) `{"entries": [{"path": "sub", "kind": "directory", "link": false}, {"path": "sub/.DS_Store", "kind": "file", "link": false, "data": "00"}]}`: Reading A leaves `"sub/.DS_Store"` out and hashes zero files (`e3b0c442...`); Reading B includes `"sub/.DS_Store"` in the hash. (2) Replacing `"sub/.DS_Store"` with `"sub/manifest.json"`: Reading A and Reading B include `"sub/manifest.json"`; Reading C leaves it out.
- **Choice and rationale:** Chose **Reading A** (dismissed Readings B and C). Section B.6.1 embeds `dictionary.bfdict/` (which has its own `manifest.json`) inside `.bfmap/`, explaining why only the root `manifest.json` is excluded (dismissing Reading C). Grammatically, "the entry `manifest.json` directly in the directory" and "every entry whose name starts with `.`" have separate determiners ("the entry" vs "every entry"), and the second phrase uses "name" (the entry's segment name, per Section B.3) without repeating "directly in the directory", matching standard filesystem dotfile exclusion at every level.

### Point 2: Non-file or directory entries at root `manifest.json` and refused-kind entries that are left out
- **Quote:** "Left out, with everything under them, are the entry `manifest.json` directly in the directory and every entry whose name starts with `.`. A symbolic link counts as the file it resolves to. The hash is refused when an entry that isn't left out is a link to a directory, resolves to nothing, is neither a file nor a directory, or has a name that isn't UTF-8. `rule:output.content-hash`"
- **Readings:**
  - **Reading A:** Exclusion happens solely by entry location/name before refusal or file collection: root `"manifest.json"` (regardless of whether its `kind` is `"file"`, `"directory"`, `"missing"`, or `"other"`, and regardless of `link`, together with any descendants `"manifest.json/..."` if it is a non-link directory) and any entry with a dot-prefixed segment in its `path` are left out. Because refusal explicitly checks only "an entry **that isn't left out**", a broken symlink, symlink to a directory, or `"other"` entry at `"manifest.json"`, `".lock"`, `"sub/.broken"`, or `".git/broken"` does NOT cause refusal, and `"manifest.json/child"` is NOT hashed.
  - **Reading B:** Root `"manifest.json"` is only left out when it resolves to a file (so `"manifest.json"` of `kind: "directory"`, `"missing"`, or `"other"` is refused or its children hashed), or broken symlinks / `"other"` entries starting with `"."` are still refused.
- **Distinguishing input:** `{"entries": [{"path": "manifest.json", "kind": "directory", "link": false}, {"path": "manifest.json/a", "kind": "file", "link": false, "data": "00"}, {"path": ".sock", "kind": "other", "link": false}, {"path": ".dlink", "kind": "directory", "link": true}]}`. Reading A leaves all four entries out and returns `{"outcome": "accept", "content_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}`; Reading B either hashes `"manifest.json/a"` or returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). "Left out, with everything under them, are..." takes the compound plural subject covering both root `manifest.json` and dot-entries, and the refusal sentence explicitly restricts itself to "an entry that isn't left out".

### Point 3: Empty non-link subdirectories and directories with zero content files
- **Quote:** "Content hash: the file-set hash (§B.3) of a directory's content files: each file under it, at any depth, with its path relative to the directory... The hash is refused when an entry that isn't left out is a link to a directory, resolves to nothing, is neither a file nor a directory, or has a name that isn't UTF-8. `rule:output.content-hash`"
- **Readings:**
  - **Reading A:** Non-link `kind: "directory"` entries (`link: false`) are allowed (not refused) and are not themselves added to the file-set hash (which hashes only files). Consequently, an empty non-link subdirectory has no effect on `content_hash`, and a directory with zero content files is accepted with the empty file-set hash (`e3b0c442...`).
  - **Reading B:** Refusing directories with zero content files, or refusing empty subdirectories.
- **Distinguishing input:** `{"entries": [{"path": "empty", "kind": "directory", "link": false}]}`. Reading A returns `{"outcome": "accept", "content_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). The refusal rule explicitly permits any non-link entry that is "a file [or] a directory", and the hash definition hashes "each file under it".

### Point 4: Relative path hashed for a symbolic link to a file
- **Quote:** "each file under it, at any depth, with its path relative to the directory... A symbolic link counts as the file it resolves to."
- **Readings:**
  - **Reading A:** An entry with `kind: "file", link: true` is included in the file-set hash under the entry's own `path` relative to the directory, using `data` as its file bytes.
  - **Reading B:** Hashing under the link target's path or deduplicating two symlinks that point to the same target.
- **Distinguishing input:** `{"entries": [{"path": "a", "kind": "file", "link": false, "data": "ff"}, {"path": "b", "kind": "file", "link": true, "data": "ff"}]}`. Reading A hashes two entries (`"a"` and `"b"`); Reading B cannot even know whether `"b"` targets `"a"` or an external blob because Section B.3 entries carry no target path.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Section B.3's directory representation carries only `path`, `kind`, `link`, and `data`, confirming that "counts as the file it resolves to" means a link resolving to a file is treated as a regular content file at `path` with the target's bytes.

---

## Operation `output.content-hash`

### Point 1: Symlinked directory with children (`invalid_input`) versus standalone symlinked directory (`reject`)
- **Quote:** Section B.5: "Operation `output.content-hash` (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "content_hash": …}`... or `{"outcome": "reject"}` when rule `output.content-hash` refuses the directory." alongside Section B.3: "the part of a path before its last `/`, when it has one, is the path of an entry of kind `directory` that isn't a link."
- **Readings:**
  - **Reading A:** An input containing only `[{"path": "d", "kind": "directory", "link": true}]` (with no entries under `"d/"`) is a valid Section B.3 directory input, so the operation runs and returns `{"outcome": "reject"}` (link to a directory). By contrast, an input containing both `{"path": "d", "kind": "directory", "link": true}` and `{"path": "d/f", "kind": "file", "link": false, "data": ""}` (or even `".d"` with `link: true` and `".d/f"`) violates Section B.3's parent-isn't-a-link invariant and returns `{"invalid_input": true}`.
  - **Reading B:** Returning `{"outcome": "reject"}` (or `{"outcome": "accept", ...}` for `".d"` + `".d/f"`) when a symlinked directory also has child entries listed under it in `entries`.
- **Distinguishing input:** `{"entries": [{"path": "d", "kind": "directory", "link": true}, {"path": "d/f", "kind": "file", "link": false, "data": ""}]}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Choice and rationale:** Chose **Reading A** (dismissed Reading B). Section B.3 explicitly forbids child entries beneath a directory link in the input representation itself ("is the path of an entry of kind `directory` that isn't a link"), so such an `entries` array is not a valid Section B.3 directory.
