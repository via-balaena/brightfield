## Appendix B. Formats specification (normative)

**Formats version:** Draft 0.8, versioned separately from the rest of this spec (§B.2).
**Scope:** file formats, identifiers, quality fields, and benchmark packages for mapping and diffing neural-network features.
**Relationship to the tool:** this appendix is normative and independent of any implementation. The Brightfield tool described in the rest of this spec is one implementation; any program that reads and writes these formats and passes the conformance tests (§B.13) is conformant. When the formats reach 1.0, this appendix is published as a standalone document so other tools can adopt it without the rest of the spec.

The key words MUST, MUST NOT, SHOULD, and MAY are used as in RFC 2119.

### B.1 Design principles

- **Tool-independent:** every file can be read without running Brightfield. Formats use widely supported containers: JSON, Apache Parquet, safetensors, and tab-separated text.
- **Self-describing:** every file or directory carries its format name and version.
- **Traceable:** every output records how it was made (§B.7) and what it may be compared with (§B.9).
- **Shareable by design:** every output records its licensing status (§B.8), so outputs can be aggregated and republished safely.
- **Forward-compatible:** readers ignore unknown fields; writers never repurpose existing ones.

### B.2 Versioning

- **Version strings:** a version is `MAJOR.MINOR`: two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them. A reader rejects a file whose version string has any other form. `rule:version.syntax`
- **Before 1.0:** while MAJOR is `0`, any change may break compatibility, so a reader accepts a `0.x` file only if it implements exactly that version. `rule:version.zero-major-exact`
- **From 1.0:** MINOR changes are additive (new optional fields, new enum values readers may treat as unknown), so a reader that implements any version of a MAJOR accepts every MINOR version of that MAJOR, older or newer. `rule:version.same-major-any-minor`
- A reader rejects every other well-formed version, with an error that names the format, the file's version, and the versions it implements. `rule:version.reject-unsupported`
- **MAJOR** changes may break compatibility. From 1.0, fields MUST NOT change meaning within a MAJOR version; a field whose meaning changes gets a new name.
- **Operation `version.check`** (§B.13): the input is an object with exactly two keys: `implemented`, an array of the well-formed version strings a reader implements, and `file`, the string a file declares as its version. A vector whose input has any other form is invalid. The result is `{"outcome": "accept"}`; or `{"outcome": "reject", "reason": "malformed"}` when `file` breaks rule `version.syntax`; or `{"outcome": "reject", "reason": "unsupported"}`.
- **Appendix and format versions:** this appendix has its own version, listed at the top, separate from tool versions. Each format also has its own version, recorded in its manifest's `format_version` (§B.5) or in its header, and listed below. A change to this appendix that changes a format bumps that format's version too.

| `format` (§B.5) | Defined in | Version | Status |
|---|---|---|---|
| `activation-store` | §B.6.2 | 0.8 | core |
| `bfdict` | §B.6.3 | 0.8 | core; crosscoder dictionaries provisional until Phase 4 |
| `bfmap` | §B.6.1 | 0.8 | core |
| `knockout-log` | §B.6.4 | 0.8 | core |
| `fvf` | §B.11 | 0.11 | core; variant types first used in Phase 4 provisional until then |
| `bench-package` | §B.12 | 0.8 | core |
| `bench-results` | §B.12.3 | 0.8 | core |
| `screen` | §B.6.5 | 0.8 | provisional until Phase 4 |
| `pan-graph` | §B.6.6 | 0.8 | provisional until Phase 4 |
| `invariance-report` | §B.6.7 | 0.8 | provisional until Phase 4 |

- **Hash scheme:** the hashes and identifiers this appendix defines (§B.3's file-set hash, §B.4, §B.5's content hash, §B.7's `config_hash`, §B.9), and §B.3's rules for the JSON they hash (`json.integer`, `json.canonical`, `json.f32-exact`, `json.hashed-object`), form one hash scheme, with an integer version, currently `5`. The version changes whenever one of those rules changes what it computes. Every manifest records, as `hash_scheme` (§B.5), the version its hashes and IDs were computed with. Before 1.0, a formats bump may change the scheme, and with it the IDs of existing dictionaries and features. From 1.0, a scheme change is a MAJOR change of every format. `rule:version.hash-scheme-recorded`

### B.3 Common conventions

- **Text:** UTF-8, Unix line endings. A file read as text, such as `generator.json` or `tokenizer.json`, is its bytes as UTF-8, with nothing removed, not even a byte-order mark, and is refused when they aren't UTF-8. `rule:text.utf8`
- **Hashes** that this appendix defines: SHA-256, written as lowercase hex. Short forms use a prefix of the full hash; the length is stated wherever a short form is used.
- **Timestamps:** RFC 3339 in UTC (e.g. `2026-12-09T19:30:00Z`).
- **Floating point:** IEEE 754. Tensor dtypes use safetensors names (`F32`, `BF16`, ...).
- **Integers in JSON:** a number with no fraction, no exponent and no minus sign on zero, from −9007199254740991 to 9007199254740991 (2^53 − 1), so that every implementation reads it exactly. `rule:json.integer`
- **Canonical JSON:** where this appendix hashes JSON, it hashes the UTF-8 bytes of the value's canonical form, as RFC 8785 (the JSON Canonicalization Scheme) defines it: no whitespace; object members sorted by the UTF-16 code units of their names; strings and numbers written as ECMAScript writes them, so `-0` is written `0`, 10^−7 is written `1e-7`, and `é` is written as itself, not escaped. Hashed JSON has no duplicate member names, no unpaired surrogates, no number that rounds to an infinite f64, and no value nested more than 32 deep, counting the top-level value as depth 1. `rule:json.canonical`
- **f32 values in JSON:** a value stored as an f32 is written as the exact f64 value of that f32, so 0.1 stored as an f32 is written `0.10000000149011612`. `rule:json.f32-exact`
- **Hashed objects:** the `encoder` of a dictionary (§B.6.3) and a synthetic generator's `generator.json` (§B.12.4) have no default values: each holds every key this appendix defines for it, and no other. A reader rejects one that lacks a key, or in which a key's value has the wrong form, as malformed. Otherwise it rejects one that holds a key this appendix doesn't define for it as unsupported, where §B.1 has readers ignore unknown fields elsewhere. Adding a key to a hashed object changes the hash scheme (§B.2). `rule:json.hashed-object`
- **File-set hash:** SHA-256 over a list of files, each with a path: for each file, in order of the UTF-8 bytes of the paths, the path's byte length (u64 little-endian) and bytes, the file's byte length (u64 little-endian), and the SHA-256 of the file's bytes, as its 32 bytes. A path is used as its UTF-8 bytes, with no Unicode normalization. Each file is hashed on its own, so the files can be hashed in parallel. There is no hash when a file can't be read. `rule:hash.file-set`
- **Directories in operations** (§B.13): an operation's input gives a directory as an array of entries, each an object with exactly the keys `path`, `kind` and `link`, and `data` for a file. `path` is the entry's path relative to the directory: its names joined by `/`, each name non-empty and neither `.` nor `..`. `kind` is `file`, `directory`, `missing` (a symbolic link that resolves to nothing: its target doesn't exist or can't be reached, as in a loop of links) or `other` (anything else, such as a named pipe). `link` is true when the entry is a symbolic link, and its `kind` is then what the link resolves to. `data` is a file's bytes as lowercase hex, two digits for each byte. No two entries have the same path, a `missing` entry is a link, and the part of a path before its last `/`, when it has one, is the path of an entry of kind `directory` that isn't a link.
- **Operations on JSON** (§B.13). Each result is `{"outcome": "reject"}`, or an object whose `outcome` is `"accept"`:
  - `json.canonicalize`: the input is an object with exactly one key, `text`, a string holding JSON text (RFC 8259). The text is carried as a string so that the vector file's own parser can't change it first. Each number in it is rounded to the nearest f64, ties to even, so `9007199254740993` becomes `9007199254740992`. The text is rejected when it isn't JSON or breaks rule `json.canonical`; otherwise the result's `canonical` is its canonical form, as a string.
  - `json.format-number`: the input is an object with exactly one key, `bits`: 8 lowercase hex digits, the bits of an f32 with the most significant first, or 16 for an f64. NaN and the infinities are rejected; otherwise the result's `canonical` is the number as canonical JSON writes it.
  - `json.read-integer`: the input is an object with exactly one key, `text`, a string. It is accepted when the string is exactly an integer as rule `json.integer` defines one, and the result's `value` is that integer.
- **Missing values:** `null` in JSON and Parquet; `.` in tab-separated files.
- **Licenses:** SPDX identifiers where one exists; otherwise a short name plus a URL.

### B.4 Identifiers

- **Names:** a `model_short`, an alias, a case ID (§B.12.1) and a truth-set package name are each a name: lowercase ASCII letters, digits, `.` and `-`, starting with a letter or a digit (`[a-z0-9][a-z0-9.-]*`). `rule:id.name`
- **Numbers** in identifiers (a layer, a seed, a hash scheme's version, an index, and a width or the `n` of a width written `<n>k`) are ASCII digits with no sign and no leading zero, except `0` itself, and are at most 9007199254740991 (2^53 − 1, as in §B.3). `rule:id.number`
- **Malformed or unsupported:** a reader rejects an identifier that breaks any rule of this section as malformed. It rejects one that breaks none, but has an `arch`, a hook or a site this appendix doesn't define, as unsupported.

#### B.4.1 Model reference
`<model_short>@<rev7>`, where `rev7` is 7 lowercase hex characters. `rule:id.model-ref`
- **Hub models:** `model_short` defaults to the repository name, which is the part of the repository ID after its last `/`, or the whole ID if it has none, with ASCII letters lowercased and every other character outside `[a-z0-9.-]` replaced by `-`, one for each Unicode code point, with no normalization first (e.g. `google/gemma-2-2b` → `gemma-2-2b`, `HuggingFaceTB/SmolLM2-135M` → `smollm2-135m`). If the result isn't a name, `--model-name` is required. `rule:id.model-short-from-repo` A user-supplied alias (`--model-name`) MAY replace it and is recorded in the manifest; an alias is a name. `rev7` is the first 7 characters of the repository revision, which is the full git commit ID: 40 lowercase hex characters, or 64 in a repository that uses SHA-256 object IDs. It is not one of this appendix's SHA-256 hashes. `rule:id.rev7-from-revision` The comparability key records the full repository ID as `model_repo` and the full revision as `model_revision` (§B.9).
- **Local models:** `--model-name` is required and becomes `model_short`. `rev7` is the first 7 hex characters of the model directory's **local weights hash**: the file-set hash (§B.3) of its identity files, each with its name as its path. The comparability key records `model_repo: "local:<model-name>"` and the full hash as `model_revision`. `rule:id.local-weights-hash`
- **Identity files:** `config.json`, `model.safetensors.index.json` if there is one, and each file whose name ends in `.safetensors` and doesn't start with `.`, all directly in the model directory. Nothing in a subdirectory, and no other file, is an identity file; weights in another format are converted to safetensors first (§5.4). The identity files are found by listing the directory, and names are compared as UTF-8 bytes, with no Unicode normalization and no case folding, even where the filesystem ignores case. A symbolic link counts as what it resolves to, as in a Hugging Face cache, where a snapshot's files are links to blobs. The hash is refused when there is no `config.json` or no identity file ending in `.safetensors`, when an entry with an identity file's name resolves to anything but a file, or when an identity file's name isn't UTF-8. `rule:id.local-files`
- **Synthetic models** (truth-set generators): `model_short` is the case ID, and `rev7` is the first 7 hex characters of the **generator hash**: the weights hash of §B.4.2 computed over the tensors of `embedding.safetensors`, with the canonical JSON of `generator.json` in place of the `encoder`'s. No other file in `generator/` is read, and neither the whitespace and member order of `generator.json` nor the layout of `embedding.safetensors`, such as the order of its tensors, changes it. `rule:id.generator-hash` Its `model_repo` is `bench:<package>@<version>/<case_id>`, where `<package>@<version>` is the package's reference (§B.4.5), and its `model_revision` is the full generator hash. `rule:id.synthetic-model`
- **Planted models** (the models of a planted-difference case, §10.3): a case has three, the local model directories `a`, `b` and `sham` in its `models/` (§B.12.1), which are §10.3's A, B and B′. A planted model's `model_revision` is its directory's local weights hash, whose first 7 hex characters are its `rev7`, so a package's models are identified by the weights it ships, whether or not training them again would give the same weights (§7.4). Its `model_short` is `<case_id>-<model>` and its `model_repo` is `bench:<package>@<version>/<case_id>/<model>`, where `<package>@<version>` is the package's reference (§B.4.5) and `<model>` is the name of the model's directory: `a`, `b` or `sham`. `rule:id.planted-model`
- **Operation `id.model-short`** (§B.13): the input is an object with exactly one key, `repo`, a string holding a repository ID. The result is `{"outcome": "accept", "model_short": …}` with the default `model_short`, or `{"outcome": "reject"}` when that isn't a name.
- **Operation `id.rev7`** (§B.13): the input is an object with exactly one key, `revision`, a string. The result is `{"outcome": "accept", "rev7": …}` when the string is a full git commit ID as rule `id.rev7-from-revision` describes, or `{"outcome": "reject"}`.
- **Operation `id.local-weights-hash`** (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "local_weights_hash": …, "rev7": …}`, the directory's local weights hash as 64 lowercase hex characters and its first 7, or `{"outcome": "reject"}` when rule `id.local-files` refuses the directory. A name that isn't UTF-8 can't be given in this input.
- **Operation `id.generator-hash`** (§B.13): the input is an object with exactly two keys: `text`, a string holding the text of `generator.json`; and `tensors`, as in operation `dict.weights-hash` (§B.4.2). The result is `{"outcome": "reject"}` when the text isn't JSON or breaks rule `json.canonical`, with numbers read as operation `json.canonicalize` reads them; otherwise `{"outcome": "accept", "generator_hash": …, "rev7": …}`, the generator hash as 64 lowercase hex characters and its first 7. The operation checks neither rule `synth.config` nor rule `synth.tensors`.
- **Operation `id.model-ref`** (§B.13): the input is an object with a key `kind`, one of `hub`, `local`, `planted` and `synthetic`, and exactly these other keys for it:
  - `hub`: `repo` and `revision`, strings, and `alias`, a string or null;
  - `local`: `name`, a string, and `local_weights_hash`;
  - `planted`: `package`, `case_id` and `model`, strings, and `local_weights_hash`;
  - `synthetic`: `package` and `case_id`, strings, and `generator_hash`.

  Each hash is 64 lowercase hex characters. The result is `{"outcome": "accept", "model_ref": …, "model_short": …, "rev7": …, "model_repo": …, "model_revision": …}` for the model this section describes, where a Hub model's `model_short` is `alias` when that isn't null. The result is `{"outcome": "reject"}` when this section refuses the model: when `alias`, `name` or `case_id` isn't a name, when `alias` is null and the default `model_short` isn't a name, when `revision` isn't a full git commit ID, when `package` isn't a package reference (§B.4.5), or when `model` isn't `a`, `b` or `sham`.

#### B.4.2 Dictionary ID
`<arch>-<width>-s<seed>-h<scheme>-<hash12>`: five parts joined by `-`, where `hash12` is 12 lowercase hex characters. `rule:id.dict-id-with-scheme`
- `arch`: how the encoder computes its activations: `relu`, `topk`, `batchtopk`, or `jumprelu`. Any other `arch` made of lowercase ASCII letters and digits, starting with a letter, is unsupported, not malformed. `rule:id.arch` Training choices that don't change what the encoder computes, such as an L1 penalty or Matryoshka training, aren't part of `arch`; Matryoshka's prefix sizes are recorded in the manifest (§B.6.3). What the dictionary was trained *for* (`objective`) and where it came from (`origin`) are recorded in its manifest too, not in the ID.
- `width`: the number of features, from 1 to 9007199254740991. It is written `<n>k`, meaning n × 1,024, if and only if it is an exact multiple of 1,024: 16,384 is written `16k`, never `16384`, and 16,000 is written `16000`. `rule:id.width`
- `seed`: training seed, or `0` for imported dictionaries without one.
- `scheme`: the version of the hash scheme (§B.2) its hashes were computed with. It covers `hash12`, and the `rev7` of each local, planted or synthetic model in a feature ID or dictionary reference that holds the dictionary ID; a Hub model's `rev7` isn't one of this appendix's hashes. A writer writes the scheme it computed them with. A model reference on its own carries no scheme: the manifest of the file that holds it records `hash_scheme` (§B.2). `rule:id.scheme-mark`
- `hash12`: the first 12 hex characters (48 bits) of the **weights hash**. The full hash is in the dictionary manifest. `rule:id.hash12`
- **Collisions:** two dictionaries collide when their dictionary IDs are the same and their weights hashes differ. A program that has read the weights hashes of two dictionaries that collide, among the inputs of one command or in one file or directory, stops with an error that names both, and changes neither ID. `rule:id.collision`

**Weights hash:** SHA-256 over the dictionary's tensors and its `encoder` in a canonical form, so re-saving the same dictionary in the same dtype doesn't change it, and dictionaries that compute different things get different hashes. A dictionary re-saved in another dtype gets a different hash. Sort tensor names by their UTF-8 bytes. For each tensor, append, in order: the name's byte length (u64 little-endian) and bytes; the dtype name's byte length (u64 little-endian) and bytes; the rank (u64 little-endian); each dimension (u64 little-endian); the data's byte length (u64 little-endian) and its raw little-endian bytes, with the elements in row-major order (the last index varies fastest). Then append the byte length (u64 little-endian) and bytes of the canonical JSON (§B.3) of the manifest's `encoder` object (§B.6.3), since it changes what the dictionary computes. Nothing else is hashed. `rule:dict.weights-hash`
- **Operation `dict.weights-hash`** (§B.13): the input is an object with exactly two keys: `encoder`, an object; and `tensors`, an array of objects, each with exactly the keys `name`, a string; `dtype`, `F32` or `BF16`; `shape`, an array of integers from 0 to 2^53 − 1; and `data`, a string of lowercase hex digits holding the tensor's raw little-endian bytes in row-major order, two digits for each byte, as many bytes as the shape and dtype require. No two tensors have the same name. The result is `{"outcome": "accept", "weights_hash": …, "hash12": …}`: the weights hash of those tensors and that `encoder`, as 64 lowercase hex characters, and its first 12. The operation checks neither the tensors (rule `dict.tensors`) nor the `encoder` (rule `dict.encoder`).
- **Operation `id.dict-id`** (§B.13): the input is an object with exactly four keys: `arch`, one of the four `arch` values; `width`, an integer from 1 to 2^53 − 1; `seed`, an integer from 0 to 2^53 − 1; and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "accept", "dict_id": …}`: the dictionary ID of a dictionary with that `arch`, width, seed and weights hash, whose hashes were computed with this appendix's hash scheme (§B.2).
- **Operation `id.check-collisions`** (§B.13): the input is an object with exactly one key, `dictionaries`, an array of objects, each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "reject"}` when two of them collide (rule `id.collision`), with the dictionary IDs compared as strings, and `{"outcome": "accept"}` otherwise. The operation doesn't check the dictionary IDs against this section's rules.

#### B.4.3 Feature ID
- **Single-model dictionaries:** `<model_ref>/<site>/<dict_id>:<index>`, e.g. `gemma-2-2b@a1b2c3d/12.resid_post/topk-16k-s42-h5-b3ac235eb1e0:4821`.
- **Two-model dictionaries** (diff-SAEs, crosscoders): `<model_ref_A>~<model_ref_B>/<site>/<dict_id>:<index>`, e.g. `smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s42-h5-956d8a7ef168:17`. A feature ID holds one model reference or two. `rule:id.feature`
- **Site** `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`. The digits are the zero-based layer index, a number; the rest is the hook, one of the names §B.4.4 defines, and `synthetic` only with layer `0`. A hook of this form that §B.4.4 doesn't define is unsupported, not malformed. `rule:id.site`
- **Reserved sites:** a non-empty site of any other form, made only of `[a-z0-9._-]`, is reserved for dictionaries that read one site and write another, such as transcoders (Phase 5). It is unsupported, not malformed. `rule:id.site-reserved`
- `index`: the zero-based feature index, a number less than the dictionary's width. `rule:id.index`
- **Dictionary reference:** a feature ID without `:<index>` identifies a whole dictionary; FVF headers use it (§B.11.1). A header or manifest that names a dictionary another file holds names it by its dictionary reference, not by its dictionary ID alone, which doesn't say which models and site the dictionary reads. `rule:id.dict-ref-across-files`
- **Short form:** `:<index>`, where `index` is a number, stands for the feature ID `<reference>:<index>`, where `<reference>` is the dictionary reference that the file's format binds to the field holding the short form. A format binds at most one dictionary reference to a field, from the file's header or manifest, and allows short forms only in fields it binds one to. A short form is malformed in a field with no binding, and when its index isn't less than the bound dictionary's width. `rule:id.short-form`
- **Operation `id.parse-feature`** (§B.13): the input is an object with exactly one key, `text`, a string. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't a feature ID or a dictionary reference as §B.4 defines them; otherwise `{"outcome": "reject", "reason": "unsupported"}` when its `arch`, hook or site is one this appendix doesn't define; otherwise `{"outcome": "accept"}` with the parts: `models`, an array holding `{"model_short": …, "rev7": …}` for each model reference; `layer`, `hook`, `arch`, `width`, `seed`, `hash_scheme` and `hash12`; and `index`, which is null for a dictionary reference. Numbers are integers, and `width` is the number of features.
- **Operation `id.format-feature`** (§B.13): the input is an object with exactly the keys of operation `id.parse-feature`'s accepted result other than `outcome`: `models`, an array of objects, each with exactly the keys `model_short` and `rev7`, strings; `hook`, `arch` and `hash12`, strings; `layer`, `width`, `seed` and `hash_scheme`, integers from 0 to 2^53 − 1; and `index`, null or an integer from 0 to 2^53 − 1. The text they give is each model's `<model_short>@<rev7>`, joined by `~`; then `/`, the layer, `.`, the hook and `/`; then `<arch>-<width>-s<seed>-h<hash_scheme>-<hash12>`; then `:` and the index, unless `index` is null. Each integer is written in decimal, and the width as rule `id.width` says. The result is `{"outcome": "accept", "text": …}` when operation `id.parse-feature` accepts that text and gives back these parts; the result that operation gives when it rejects the text; and `{"outcome": "reject", "reason": "malformed"}` otherwise.
- **Operation `id.resolve-short`** (§B.13): the input is an object with exactly two keys: `binding`, null or a dictionary reference that operation `id.parse-feature` accepts; and `text`, a string. The result is `{"outcome": "accept", "feature": …}`, the feature ID that the short form `text` stands for in a field bound to `binding`, or `{"outcome": "reject"}` when `binding` is null, when `text` isn't a short form, or when its index isn't less than the width of `binding`'s dictionary.

#### B.4.4 Hooks
A hook names a tensor of `d_model` values per token position, at one layer `n` of a transformer whose layers each apply attention and then an MLP, or a mixture-of-experts block in the MLP's place (below), each adding a tensor to the residual stream. A model whose layers are built otherwise isn't supported until its hooks are defined here.

| Hook | Tensor at layer `n` |
|---|---|
| `resid_pre` | The residual stream entering the layer. `rule:hook.resid-pre` |
| `attn_out` | The tensor the attention sublayer adds to the residual stream. `rule:hook.attn-out` |
| `mlp_in` | What the MLP's first linear layer receives: the residual stream after the attention addition, after the norm the layer applies before the MLP. `rule:hook.mlp-in` |
| `mlp_out` | The tensor the MLP sublayer adds to the residual stream. `rule:hook.mlp-out` |
| `resid_post` | The residual stream leaving the layer, after both additions. `rule:hook.resid-post` |
| `synthetic` | Not a model tensor: the activations a synthetic generator produces (§B.12.4), always at layer `0`. Only stores of synthetic activations, and the dictionaries and maps built from them, use it. `rule:hook.synthetic` |

**Mixture-of-experts layers:** in a layer with a mixture-of-experts block in the MLP's place, `mlp_in` is the tensor the block's router and its experts receive, and `mlp_out` is the tensor the block adds to the residual stream, after its experts' outputs are combined, including any shared expert's. One expert's output and the router's choices have no hooks. A block whose router and experts receive different tensors isn't supported until its hooks are defined here. `rule:hook.moe-block`

#### B.4.5 Truth-set package reference
`<package>@<version>`: the package's name, which is a name (§B.4), and its version in §B.2's `MAJOR.MINOR` syntax, e.g. `planted-v1@1.0`. The string holds exactly one `@`. `rule:id.package-ref`
- **Operation `id.parse-package-ref`** (§B.13): the input is an object with exactly one key, `text`, a string. The result is `{"outcome": "accept", "package": …, "version": …}`, both strings, or `{"outcome": "reject"}`.

### B.5 Common manifest

Every directory format (§B.6) and every standalone output has a manifest with at least the fields below. An `integer` is written as §B.3 defines integers in JSON.

| Field | Type | Meaning |
|---|---|---|
| `format` | string | Format name: `bfmap`, `bfdict`, `activation-store`, `fvf`, `knockout-log`, `screen`, `pan-graph`, `invariance-report`, `bench-package`, or `bench-results` |
| `format_version` | string | `MAJOR.MINOR` (§B.2) |
| `hash_scheme` | integer | Version of the hash scheme its hashes and IDs were computed with (§B.2) |
| `kind` | string | Specific output type within the format, if any |
| `created` | timestamp | When the output was written |
| `provenance` | object | §B.7 |
| `comparability` | object | §B.9. Outputs that involve two models (difference stores, two-model dictionaries, FVF files) carry `comparability_a` and `comparability_b` instead. |
| `licensing` | object | §B.8 |
| `content_hash` | string | Directory formats only: the content hash (below), as 64 lowercase hex characters |

Directory formats store it as `manifest.json`. Single-file outputs store it in a sidecar file named `<file>.json` (e.g. `inst.fvf.json`). Formats add their own fields alongside these.

**Content hash:** the file-set hash (§B.3) of a directory's content files: each file under it, at any depth, with its path relative to the directory, its names joined by `/`. Left out, with everything under them, are the entry `manifest.json` directly in the directory and every entry, at any depth, whose name starts with `.`. A symbolic link counts as the file it resolves to. The hash is refused when an entry that isn't left out is a link to a directory, resolves to nothing, is neither a file nor a directory, or has a name that isn't UTF-8. There is no hash when a directory under it that isn't left out can't be listed. A writer computes it after writing every other file of the output, and a reader can recompute it. `rule:output.content-hash`
- **Operation `output.content-hash`** (§B.13): the input is an object with exactly one key, `entries`, a directory (§B.3). The result is `{"outcome": "accept", "content_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when rule `output.content-hash` refuses the directory.

### B.6 Output formats

#### B.6.1 Feature map (`.bfmap`)
```
my_map.bfmap/
├── manifest.json        # common manifest + map-level stats and evidence status
├── dictionary.bfdict/   # the dictionary (§B.6.3), embedded
├── features.parquet     # one row per feature
├── examples.parquet     # activating contexts per feature
├── annotations.parquet  # labels and annotation scores
└── overrides.parquet    # human labels (optional)
```

**Manifest additions:** `dict_id`; map-level stats (reconstruction MSE, fraction of variance explained, loss recovered, mean L0, dead and dense fractions, residual magnitude by token type); `evidence_evaluated` (the flags from §B.10.1 that have been evaluated for this map, so an absent flag is never confused with an untested one); `evidence_thresholds`; `fq_model` (version and coefficients of the FQ model, §B.10.2, or null); and `fq_replicate` (the dictionary reference of the seed replicate FQ's match score used, or null).

**`features.parquet`** (columns are required; values MAY be null where the producing step hasn't run):

| Column | Type | Meaning |
|---|---|---|
| `index` | u32 | Feature index |
| `coverage` | f64 | Fraction of tokens where the feature is active |
| `mean_act` | f64 | Mean activation when active |
| `max_act` | f64 | Maximum observed activation |
| `fq` | f64, nullable | Feature quality (§B.10.2) |
| `fq_calibration` | string, nullable | Truth-set package the FQ model was fit on, as `<package>@<version>` (§B.4.5) |
| `evidence_flags` | string | Flags present, a subset of `APKRC` (§B.10.1); empty if none |
| `tier` | string | `E0`–`E3`, derived from `evidence_flags` (§B.10.1) |
| `quality_flags` | list<string> | e.g. `dead`, `dense`, `positional`, `unigram`, `surface_form` |
| `invariance` | f64, nullable | Invariance score (§B.10.3) |

**`examples.parquet`:** `index`, `quantile_bin`, `doc_id`, `token_pos`, `activation`, `context_tokens` (list of token IDs), `context_text`.

**`annotations.parquet`:** `index`, `label`, `description`, `source` (`llm`, `template`, `enrichment`), `explainer_model`, `scorer_model`, `prompt_version`, `detection_bacc`, `detection_precision`, `detection_recall`, `fuzzing_bacc`, `intervention_score`, and for enrichment rows: `gene_set_id`, `gene_set_source`, `overlap`, `pvalue`, `qvalue`.

**`overrides.parquet`:** `index`, `label`, `author`, `created`, `note`. Overrides are never rewritten by tools.

#### B.6.2 Activation store (`.reads`, `.diffreads`)
```
my_store.reads/
├── manifest.json
├── index.parquet        # doc_id, token_pos, token_id, shard, row
└── shards/
    ├── 000000.safetensors
    └── ...
```
- Each shard holds one tensor per `(layer, hook)`, named `L<layer>.<hook>` (e.g. `L6.resid_post`), each of shape `[rows, d_model]`. A store of synthetic activations holds one, `L0.synthetic` (§B.4.4). Row `r` of every tensor in a shard is the same indexed position.
- **Positions:** in a store of a model's activations, `token_pos` is a token's zero-based position in the sequence of token IDs the model received for its document, counting every token it received, so a BOS, when there is one, is at position 0. A store that leaves positions out, as a sampled one does, keeps the others' numbers. `rule:store.token-pos`
- **Manifest additions:** `dtype` (storage: `BF16` or `F32`); `capture_dtype` (the precision the model ran in); `d_model`; `layers` and `hooks` (lists); `sampling` (`none`, or the sampling rules and seed); `shuffled` (bool, with the seed if true); `synthetic` (bool).
- **Evaluation stores** have `sampling: none` and `shuffled: false`, so every position of every document is present in order.
- **Difference stores** (`.diffreads`) hold `h_B − h_A`. They MUST have `dtype: F32` and `capture_dtype: F32` for both models, unless the manifest records a passed bf16 check (`bf16_check: {documents, median_relative_error}`). They carry `comparability_a` and `comparability_b`.

#### B.6.3 Dictionary (`.bfdict`)
```
my_dict.bfdict/
├── manifest.json
└── weights.safetensors
```
- **Tensors:** `weights.safetensors` holds exactly the tensors below, all of one dtype, `F32` or `BF16`, and no others. `rule:dict.tensors`
  - For `objective` `reconstruct`, `diff` or `transcode`: `W_enc` `[d_in, width]`, `b_enc` `[width]`, `W_dec` `[width, d_out]`, and `b_dec` `[d_out]`.
  - For `crosscode`, which reads the concatenation `[h_A; h_B]`: `W_enc` `[2·d_in, width]` and `b_enc` `[width]`, and a decoder for each model, `W_dec.A` and `W_dec.B` `[width, d_out]` and `b_dec.A` and `b_dec.B` `[d_out]`.
  - And `threshold`: `[width]` for `jumprelu`, `[1]` for `batchtopk`, and none for `relu` and `topk`.

  The weights hash (§B.4.2) covers these tensors and the `encoder`. The safetensors header's `__metadata__` isn't hashed, and readers take no behaviour from it. `rule:dict.metadata-ignored`
- **Operation `dict.check-tensors`** (§B.13): the input is an object with exactly six keys: `arch`, one of the four `arch` values (§B.4.2); `objective`, one of the four `objective` values below; `width`, `d_in` and `d_out`, integers from 1 to 2^53 − 1; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1. The result is `{"outcome": "accept"}` when the tensors are as rule `dict.tensors` requires, and `{"outcome": "reject"}` otherwise.
- **No input normalization:** a dictionary's tensors act on the model's activations as they are. A trainer that multiplies its inputs or its targets by constants folds them in when it writes the tensors: it multiplies each row of `W_enc` by the constant its input was multiplied by, and divides each `W_dec` and `b_dec` by the constant its target was multiplied by. The folded tensors give the same feature activations on the model's own activations, up to rounding. It records the constants with its training statistics. A dictionary can't be written this way, and is unsupported, when its inputs are normalized token by token, or when `subtract_b_dec` is true and a `b_dec` was divided by a constant other than the one the inputs it is subtracted from were multiplied by. `rule:dict.no-input-normalization`
- **Encoder:** the manifest's `encoder`, a hashed object (§B.3, rule `json.hashed-object`) with exactly these keys: `arch`, one of the four `arch` values (§B.4.2); `subtract_b_dec`, a boolean, whether `b_dec` is subtracted from the input before encoding; and, for `topk` only, `k`, an integer from 1 to `width`. The manifest has no top-level `arch` key. `rule:dict.encoder`
- **What the encoder computes**, for an input `x` of `d_in` values (`2·d_in` for a crosscoder): the pre-activations are `z = (x − b_dec)·W_enc + b_enc` when `subtract_b_dec` is true, and `z = x·W_enc + b_enc` when it is false. A crosscoder subtracts the concatenation `[b_dec.A; b_dec.B]`. `rule:dict.pre-activation` `subtract_b_dec` is true only when `d_out` equals `d_in`, and a manifest that breaks this is malformed. `rule:dict.subtract-b-dec-dims` Then, for each feature `j`:
  - `relu`: `a_j = max(z_j, 0)`. `rule:dict.encode-relu`
  - `topk`: the `k` features with the largest `z_j` are kept, and of two features with equal `z_j` the one with the lower index ranks higher. A kept feature has `a_j = max(z_j, 0)`, and every other feature has `a_j = 0`. `rule:dict.encode-topk`
  - `jumprelu`: `a_j = z_j` when `z_j > threshold[j]`, and `a_j = 0` otherwise. `rule:dict.encode-jumprelu`
  - `batchtopk`: `a_j = z_j` when `z_j > threshold[0]`, and `a_j = 0` otherwise. Training keeps the top `k` pre-activations across a batch; the single threshold replaces that at inference, and the training `k` is recorded with the training statistics, not in `encoder`. `rule:dict.encode-batchtopk`

  These rules define the values exactly; an implementation that computes in floating point rounds them.
- **Operation `dict.check-encoder`** (§B.13): the input is an object with exactly two keys: `text`, a string holding the `encoder`'s JSON text; and `width`, an integer from 1 to 2^53 − 1. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON or breaks rule `json.canonical`; when the value isn't an object; when it lacks `arch` or `subtract_b_dec`, or lacks `k` while `arch` is `topk`; or when `arch` isn't a string of lowercase ASCII letters and digits starting with a letter (rule `id.arch`), `subtract_b_dec` isn't a boolean, or `k`, where present, isn't an integer (rule `json.integer`) from 1 to `width`. Otherwise it is `{"outcome": "reject", "reason": "unsupported"}` when `arch` isn't one of the four `arch` values, or the object holds a key that rule `dict.encoder` doesn't define for its `arch`; and otherwise `{"outcome": "accept", "canonical": …}`, with the object's canonical JSON as a string.
- **Operation `dict.encode`** (§B.13): the input is an object with `encoder`, an object that `dict.check-encoder` accepts for the width below; `W_enc`, an array of `d_in` arrays of `width` integers each; `b_enc`, an array of `width` integers; `b_dec`, an array of `d_in` integers; `threshold`, an array of `width` integers for `jumprelu` or of one integer for `batchtopk`, and absent otherwise; `x`, an array of `d_in` integers; and no other key. `d_in` and `width` are from 1 to 16, and every integer is from −64 to 64, so that computing in f32 gives the exact values. The result is `{"outcome": "accept", "activations": …}`, an array of the `width` values `a_j`, as integers.
- **Manifest additions:**
  - `dict_id`, `weights_hash` (full), `width`, `d_in`, `d_out`;
  - `objective`: `reconstruct`, `diff`, `crosscode`, or `transcode`;
  - `origin`: `trained` or `imported` (with the source and its license);
  - `encoder`, above;
  - `decoder_unit_norm`: bool;
  - training stats (loss recovered, fraction of variance explained, mean L0, dead fraction), the training store's comparability key, the constants folded in, if any, BatchTopK's training `k` and how its `threshold` was estimated, and, for Matryoshka training, its prefix sizes.

#### B.6.4 Knockout log (`.knockouts.parquet`, with sidecar manifest)
One row per intervention × prompt: `feature_id`, `mode` (`zero`, `clamp`, `mean`), `clamp_value`, `positions` (rule or list), `prompt_id`, `delta_loss`, `kl`, `top_token_before`, `top_token_after`, `control` (null, `random_feature`, or `random_direction`).

#### B.6.5 Screen matrix (`.screen.parquet`, with sidecar manifest)
One row per feature × prompt: `feature_id`, `prompt_id`, `atp_estimate`, `verified` (bool), `kl`, `delta_loss`. The manifest records the prompt panel and version, the verification count, the random-sample size, and the estimated false-negative rate.

#### B.6.6 Pan-dictionary graph (`.pan` directory)
`manifest.json` (member dictionary IDs and the match threshold), `nodes.parquet` (`node_id`, `dict_id`, `index`, `class`: `core`, `shell`, or `cloud`), and `edges.parquet` (`from`, `to`, `kind`: `seed_match` or `width_split`, `score`).

#### B.6.7 Invariance report (`.invariance.parquet`, with sidecar manifest)
One row per feature: `index`, `icc`, `within_set_p`, `sets_active`, `surface_form` (bool), `pooling`. The manifest records the equivalence-set file, its version, and the thresholds used.

### B.7 Provenance

Every manifest's `provenance` object records:
- `tool`, `tool_version`, `tool_git_hash`;
- `command`: the command line with secrets removed;
- `config_hash`: SHA-256 of the canonical JSON (§B.3) of the run's settings, an object. Which settings each command records is defined with the command. `rule:provenance.config-hash`
- `seeds`;
- `hardware` and `backend`;
- `inputs`: each input, by its own identifier where it has one: a Hub model by its repository ID and revision, a local or planted model by its local weights hash and a synthetic one by its generator hash (§B.4.1), a dictionary by its `dict_id` and weights hash, and a truth-set package by its reference (§B.4.5); any other directory by its content hash (§B.5), and a single file by the SHA-256 of its bytes. `rule:provenance.input-hash`
- for annotation: explainer and scorer model IDs and prompt template versions;
- for script-produced files: script name and version.

**Provenance MUST NOT contain secrets.** Where an environment variable was used, record its name, never its value.

- **Operation `provenance.config-hash`** (§B.13): the input is an object with exactly one key, `text`, a string holding the settings as JSON text. The result is `{"outcome": "accept", "config_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when the text isn't JSON, breaks rule `json.canonical`, or isn't an object.

### B.8 Licensing and redistribution

Every manifest's `licensing` object records:

| Field | Meaning |
|---|---|
| `source_licenses` | List of `{input, license, url}` for every input: model weights, imported dictionaries, corpus, truth-set models |
| `redistributable` | `yes`, `no`, or `unknown`, from the most restrictive input; `unknown` until every input license is recorded |
| `output_license` | License chosen for this output, if shared; otherwise null |

Tools MUST refuse to publish or export outputs marked `no`, and SHOULD warn on `unknown`.

### B.9 Comparability key

Every manifest's `comparability` object (or `comparability_a` and `comparability_b` for two-model outputs) records:

| Field | Meaning |
|---|---|
| `model_repo`, `model_revision` | Full repository ID and revision (§B.4.1 for local, synthetic and planted models) |
| `layers`, `hooks` | Where activations were read (lists; single-layer outputs have one entry each) |
| `capture_dtype` | Precision the model ran in during capture |
| `quantization` | `none` or the method used |
| `tokenizer_hash` | SHA-256 of the canonical JSON (§B.3) of an object holding the tokenizer's `model` (vocabulary and merges), `normalizer`, `pre_tokenizer`, `added_tokens` and `post_processor` sections from `tokenizer.json`. `rule:comparability.tokenizer-sections` The object has exactly those five keys, each holding the member of that name of the top-level object of `tokenizer.json`, or null when it has none. The hash is refused when the text of `tokenizer.json` (§B.3) isn't JSON, breaks rule `json.canonical`, or isn't an object. `rule:comparability.tokenizer-hash` The `decoder`, `truncation` and `padding` of `tokenizer.json`, chat templates and other configuration are excluded: decoding doesn't change the token IDs a model receives, and truncation and padding are off (below). Null for synthetic models. |
| `corpus` | `{id, hash, sampling}`, where `hash` is the corpus's content hash (§B.5) when it is a directory, or the SHA-256 of its bytes when it is one file. `rule:comparability.corpus-hash` Null for synthetic models. |
| `synthetic` | Whether activations came from a truth-set generator rather than a language model |

- **Operation `comparability.tokenizer-hash`** (§B.13): the input is an object with exactly one key, `text`, a string holding the text of `tokenizer.json`. The result is `{"outcome": "accept", "tokenizer_hash": …}`, as 64 lowercase hex characters, or `{"outcome": "reject"}` when rule `comparability.tokenizer-hash` refuses it.

**Tokenization:** a tool tokenizes with the tokenizer's truncation and padding off, and refuses a language model that has no `tokenizer.json`. `rule:comparability.tokenizer-settings`

Rules for tools that compare or combine outputs:
- **Refuse** when `model_revision` differs, unless the operation is defined across models (diffing; comparing model families).
- **Refuse** when the operation needs a `(layer, hook)` that isn't present in every input.
- **Refuse** when `tokenizer_hash` differs, unless the operation is a cross-family comparison (§10.6) or a cross-model diff where, for each diffed document, the sequences of token IDs both models receive are identical, special tokens included. `rule:comparability.token-gate` That per-document check is the real gate for lineage diffs (§6.5.1): models that differ only by added special tokens or extended vocabularies pass it on documents that don't use the added tokens.
- **Warn and record** when `capture_dtype`, `quantization`, or `corpus` differ.
- Outputs with different `quantization` values MUST NOT be merged into one aggregate without being marked. Synthetic outputs are only compared with outputs from the same truth-set case.

### B.10 Quality and evidence fields

This section defines the fields. Methods for computing them are described in §6.5.3, §9, and §10 of the main spec.

#### B.10.1 Evidence flags and tiers
Flags (any combination):
- `A`: annotation holds up (held-out detection score ≥ threshold).
- `P`: independently labeled data agrees (concept-label AUROC ≥ threshold, or significant enrichment for a curated reference set).
- `K`: causal effect confirmed by exact ablation, beyond negative controls.
- `R`: recurs across dictionaries (pan-dictionary core).
- `C`: conserved across model families.

Tiers, derived from the flags present; every combination maps to exactly one tier:
- `E0`: none of `A`, `P`, `K`.
- `E1`: `A` or `P`, without `K`.
- `E2`: `K`, without `R` or `C`.
- `E3`: `K` plus `R` or `C`.

The thresholds used are recorded in the manifest (`evidence_thresholds`), along with which flags were evaluated (`evidence_evaluated`).

#### B.10.2 Quality scores
- **QUAL** (per variant): `−10·log10(p)`, where `p` is the p-value of the test named in the FVF header (`##test=`). Empirical p-values are `(r + 1)/(N + 1)` (§6.5.3), so QUAL is capped at `−10·log10(1/(N+1))`; the bootstrap z-test is capped at 50. The cap is recorded in the header. Untested rows have `QUAL=.`.
- **QVAL** (per variant): Benjamini–Hochberg q-value (or the method named in `##fdr=`) over the **family of all tested rows in the file**. Untested rows (`MATCH`, `low_count`, `not_tested`, and rows from tests of type `none`) are excluded from the family and have `QVAL=.`. The family size is in `##tests=`.
- **FILTER** (per variant): `PASS` only if `QVAL ≤ α` and the mode's effect floor is met (both in the header), except for rows whose test is `none` (crosscoder, §6.5.3), which pass on the stability criteria recorded in the header and are never counted in FDR or calibration; otherwise a semicolon-separated list of reasons from: `q>α` (written with the value, e.g. `q>0.05`), `below_effect_floor`, `low_count`, `low_validity`, `unstable`, `not_tested`. `MATCH` rows have `FILTER=.`.
- **FQ** (per feature): `−10·log10(1 − P(real))`, capped at 40, where `P(real)` comes from the FQ model named in the map manifest (`fq_model`, with version and coefficients). `fq_calibration` names the truth-set package the model was fit on.
- QUAL is **not an error probability**, and FQ's `P(real)` is a probability only on the truth-set distribution it was fit on. An estimated error rate may be reported only alongside the truth-set package and version it was calibrated on.

#### B.10.3 Invariance score
For each feature, activations are pooled over each input's span (`mean` by default, or `max`), and grouped by equivalence set. The score is the one-way ANOVA intraclass correlation ICC(1) = `(MSB − MSW) / (MSB + (k₀ − 1)·MSW)`, where `MSB` and `MSW` are the between-set and within-set mean squares, and `k₀ = (N − Σ nᵢ² / N) / (g − 1)` for `g` sets of sizes `nᵢ` totaling `N`. Sets where the feature is inactive on every member are excluded. Values near 1 mean the feature responds to which set an input belongs to; values near or below 0 mean within-set variation dominates. The score is null if the feature doesn't meet the minimum activity rule recorded in the report. The pooling method, thresholds, and `within_set_p` are recorded (§B.6.7).

### B.11 Feature Variant Format (FVF)

Tab-separated text with a `##` header block, modeled on VCF, plus a sidecar manifest `<file>.fvf.json` (§B.5) carrying provenance, licensing, and `comparability_a` and `comparability_b`.

#### B.11.1 Header
Lines starting with `##` are `key=value` metadata. Required keys:
- `fvf_version`
- `diff_mode`: `same-dict`, `match`, `diff-sae`, or `crosscoder`
- what was compared, by mode: `same-dict`: `map_a` and `model_b`; `match`: `map_a`, `map_b`, and `replicates` (comma-separated dictionary references, §B.4.3); `diff-sae`: `diff_dicts` (comma-separated, two or more seeds), `model_a`, and `model_b`; `crosscoder`: `diff_dicts`, `model_a`, and `model_b`
- `test`: the test used (`doc_bootstrap_z`, `empirical_replicate_z`, `empirical_latent_z`, `empirical_own_replicate`, `empirical_own_replicate_r2`, or `none`)
- `null`: the null used and its size (e.g. `bootstrap:2000` for `same-dict`, `latent_standardized_difference_directions:12800` for `diff-sae`)
- `qual_cap`, `fdr`, `alpha`, `effect_floor`, `min_count`, `tests` (FDR family size)
- `match_threshold` (`match` mode)
- **Per-type values:** when one file mixes tests (e.g. a Phase 4 `match` file with `SHIFT`, `INS`, and `SPLIT` rows), `test`, `null`, `qual_cap`, and `effect_floor` are given per variant type as `##test.SHIFT=…`, `##test.INS=…`, and so on. An unsuffixed key applies to every type without its own.

Optional keys: `background_correction`, `validity` (A's dictionary loss recovered on A and on B), and tool-specific keys prefixed `x-`.

The single line starting with `#` names the columns.

#### B.11.2 Columns
| Column | Meaning |
|---|---|
| `TYPE` | `MATCH`, `INS`, `DEL`, `SHIFT`, `SPLIT`, `MERGE`, or `DIFF` |
| `FEATURE_A`, `FEATURE_B` | Feature IDs; `.` if absent; comma-separated for the multi-feature side of `SPLIT` / `MERGE`. In `same-dict` files both columns hold the same A-dictionary feature. In `DIFF` rows, `FEATURE_A` is `.` and `FEATURE_B` is the diff latent's ID (§B.4.3). |
| `SCORE` | Match score (§6.5.2), if applicable; `.` otherwise |
| `QUAL`, `QVAL`, `FILTER` | §B.10.2 |
| `COV_A`, `COV_B` | Coverage on the paired statistics stores, the stores the coverage tests use (§6.5.3); comma-separated in the same order as the feature lists. In `DIFF` rows, `COV_A` is `.` and `COV_B` is the latent's firing rate on the evaluation store. |
| `LABEL` | Best available label, or `.` |
| `INFO` | Semicolon-separated `KEY=value` pairs (e.g. `LOG2R`, `LOG2R_ADJ`, `KL_CONTRIB`, `SEED_MATCH`, `NEAREST_A`); `.` if empty |

Columns are separated by **single tab characters**.

**Short forms:** this version of FVF binds no dictionary to a column or an `INFO` key, so it allows no short form (rule `id.short-form`). The short forms in §B.11.3's examples need bindings it doesn't define yet.

#### B.11.3 Examples
Space-aligned here for readability; real files use tabs. Rows are excerpts, so the q-values come from the full family named in `##tests=`.

A `same-dict` file (Phase 2a):
```
##fvf_version=0.11
##diff_mode=same-dict
##map_a=smollm2-135m@12ab34c/6.resid_post/topk-16k-s42-h5-1456ffdb3b60
##model_b=smollm2-135m-instruct@56de78f
##test=doc_bootstrap_z
##null=bootstrap:2000
##qual_cap=50
##fdr=benjamini_hochberg
##alpha=0.05
##effect_floor=abs_log2_ratio>=0.5
##min_count=20_firings,10_documents
##tests=4812
##background_correction=median_log_ratio:0.42
#TYPE  FEATURE_A  FEATURE_B  SCORE  QUAL  QVAL    FILTER                 COV_A      COV_B    LABEL              INFO
SHIFT  :4821      :4821      .      50    0.0006  PASS                   0.002      0.019    refusal phrasing   LOG2R=3.25;LOG2R_ADJ=2.83
SHIFT  :120       :120       .      47    0.001   below_effect_floor     0.012      0.019    python error msgs  LOG2R=0.66;LOG2R_ADJ=0.24
DEL    :911       :911       .      43    0.003   PASS                   0.006      0        roman numerals     LOG2R=-14.87;LOG2R_ADJ=-15.29;PSEUDOCOUNT=2e-7
SHIFT  :55        :55        .      25    0.09    q>0.05;below_effect_floor  0.030  0.042    dates              LOG2R=0.49;LOG2R_ADJ=0.07
SHIFT  :640       :640       .      .     .       low_count              0.0000005  0.000002 currency symbols   .
```

A `diff-sae` file (Phase 2b):
```
##fvf_version=0.11
##diff_mode=diff-sae
##diff_dicts=smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s42-h5-956d8a7ef168,smollm2-135m@12ab34c~smollm2-135m-instruct@56de78f/6.resid_post/topk-4k-s43-h5-ff6cd8cc5a26
##model_a=smollm2-135m@12ab34c
##model_b=smollm2-135m-instruct@56de78f
##test=empirical_latent_z
##null=latent_standardized_difference_directions:12800
##qual_cap=41
##fdr=benjamini_hochberg
##alpha=0.05
##effect_floor=kl_contrib_lower95>=0.01;seed_match>=0.7
##min_count=20_firings,10_documents
##tests=256
#TYPE  FEATURE_A  FEATURE_B  SCORE  QUAL  QVAL   FILTER    COV_A  COV_B  LABEL                      INFO
DIFF   .          :17        .      41    0.02   PASS      .      0.031  assistant-turn formatting  KL_CONTRIB=0.084;KL_CONTRIB_LOWER95=0.061;SEED_MATCH=0.91;NEAREST_A=:2210,0.62
DIFF   .          :203       .      31    0.04   unstable  .      0.004  .                          KL_CONTRIB=0.012;KL_CONTRIB_LOWER95=0.004;SEED_MATCH=0.41
```

### B.12 Truth-set packages and scoring protocol

Truth sets are released as standalone, versioned packages, so any tool can be scored against them.

#### B.12.1 Package layout
```
planted-v1.bench/
├── manifest.json        # common manifest + package name and version (§B.4.5), case list, licenses
├── README.md            # what each case tests, and how it was built
└── cases/
    └── <case_id>/
        ├── case.json            # case type, models, layer/hook, task description
        ├── models/              # one local model directory (§B.4.1) per model; a planted-diff case's are a, b and sham (§10.3's A, B and B′)
        ├── generator/           # synthetic cases only: the activation generator (weights + config)
        ├── truth/
        │   ├── features.parquet   # feature-recovery cases: index, direction (list<f32>), label
        │   ├── variants.parquet   # planted-diff cases (schema below)
        │   ├── circuit.json       # circuit cases: nodes, their high-level variables, and edges
        │   ├── labels.parquet     # optional: ground-truth labels, for scoring annotation
        │   └── effects.parquet    # optional: ground-truth causal effects, for scoring knockouts
        └── inputs/              # evaluation inputs (prompts, corpus) for the case
```
Case types: `feature-recovery`, `planted-diff`, and `circuit`. A case ID is a name (§B.4).

**`truth/variants.parquet`** (truth files are not FVF, which describes calls, not answers): `variant_id`, `type` (`SHIFT`, `DEL`, or `INS`), `status` (`expected` or `dont_care`), `direction` (list<f32>: the changed direction in activation space at the case's layer and hook; its sign is not meaningful), `effect` (expected log2 coverage ratio for `SHIFT`, or null), `mechanism` (the planted mechanism's name), and `note`. `dont_care` rows come from the sham control (§10.3).

#### B.12.2 Scoring protocol
- **Feature recovery:** a predicted feature matches a true feature when the cosine similarity of their directions is at least the case's threshold (default 0.9), using one-to-one matching. Report precision, recall, and F1.
- **Planted diffs:** each call has a direction: the decoder vector of its feature or latent (for `SHIFT`, `DEL`, `INS`, and `DIFF`), or the B-minus-A decoder difference for crosscoder latents. A call matches a truth row when the **absolute** cosine of their directions is ≥ 0.8 (or the case's threshold; signs differ between modes, e.g. a diff latent for a deletion points the opposite way to the deleted feature) and the types are compatible (`DIFF` matches any type; others must agree). Calls that match a `dont_care` row are excluded from scoring. Only `FILTER=PASS` rows count as calls. Precision and recall are reported per mode and per type, and **recall is computed only over the types a mode can call** (`same-dict`: `SHIFT`, `DEL`; `diff-sae`: all; Phase 2b `match`: `SHIFT`; crosscoder and Phase 4 `match`: all).
- **Calibration**, per mode: every **tested** row (not just `PASS` rows) is labeled correct if it matches an `expected` truth row and incorrect otherwise, excluding rows matching `dont_care`. Rows are binned by QUAL; report the error rate per bin, and the **observed false discovery rate among `PASS` rows**, with confidence intervals from a hierarchical bootstrap (resample cases, then rows within cases). Results are conditional on the package and are labeled with its name and version.
- **Circuit cases:** a feature with flag `K` maps to a circuit node when its activation correlates with that node's high-level variable at ≥ 0.8 (Pearson) on the case's inputs. Precision is the fraction of `K` features that map to some node; recall is the fraction of nodes with at least one mapped feature.
- **Annotation and knockouts** are scored only on cases that include `labels.parquet` or `effects.parquet`.
- **Baselines:** every result is reported alongside the baselines named in the case (e.g. random dictionary, PCA directions, random feature sets for KL recovery).

#### B.12.3 Results file
A `bench-results` output (manifest §B.5) containing the package name and version, tool name and version, per-case metrics, aggregate metrics, baseline metrics, and the scorer version.

#### B.12.4 Synthetic generators (`toy-v0`)
A `generator/` directory holds `generator.json` and `embedding.safetensors`, and fully determines the activations, so any tool can reproduce them:
- `generator.json`, a hashed object (§B.3, rule `json.hashed-object`) with exactly these keys: `n_features`, `d` (the activation dimension), `n_samples`, and `samples_per_document` (consecutive samples grouped into a pseudo-document, so document-level rules apply), each an integer of at least 1; `seed`, an integer of at least 0; `noise_std`, the standard deviation of the Gaussian noise added to each activation value, a number of at least 0; and `magnitude`, the distribution of active values, an object that is either `{"kind": "uniform", "low": …, "high": …}` with `low ≤ high`, or `{"kind": "exponential", "mean": …}` with `mean > 0`. Integers are written as rule `json.integer` says; other numbers are any JSON number, read as the nearest f64. A `kind` other than these two is unsupported. `rule:synth.config`
- `embedding.safetensors`: exactly two tensors, both `F32`: `E` `[n_features, d]`, the ground-truth feature directions (also written to `truth/features.parquet`); and `sparsity` `[n_features]`, each feature's probability of being active in a sample. `rule:synth.tensors` Each row of `E` has unit norm, and each value in `sparsity` is from 0 to 1. `rule:synth.values`
- **Operation `synth.check`** (§B.13): the input is an object with exactly two keys: `text`, a string holding `generator.json`'s text; and `tensors`, an object whose keys are tensor names, each mapping to an object with exactly the keys `dtype`, a string, and `shape`, an array of integers from 0 to 2^53 − 1. The result is `{"outcome": "reject", "reason": "malformed"}` when the text isn't JSON, breaks rule `json.canonical`, or breaks rule `synth.config` other than by an unsupported key or `kind`; otherwise `{"outcome": "reject", "reason": "unsupported"}` when it holds a key or a `kind` this appendix doesn't define (rule `json.hashed-object`); otherwise `{"outcome": "reject", "reason": "malformed"}` when the tensors break rule `synth.tensors`; otherwise `{"outcome": "accept"}`.
- **Sampling:** the random number generator is ChaCha8 (as in the `rand_chacha` crate) seeded from `seed`. For each sample, in order: for each feature `i` in index order, draw a uniform number to decide whether it's active, with probability `sparsity[i]`, then, if active, draw its magnitude; then draw `d` Gaussian noise values. The activation is `x = Σ mᵢ·E[i] + noise`. Token IDs are null, and positions are zero-based sample indices within the pseudo-document. The activations are stored at layer 0, hook `synthetic` (§B.4.4).

### B.13 Conformance

- **Rules:** a requirement that has an ID ends with it in a code span, after the prefix `rule:`. IDs are added section by section; `cargo xtask trace` lists the sections that have them. An ID is two or more segments joined by `.`; each segment is lowercase ASCII letters and digits, with single hyphens between words, as in `version.syntax`. IDs are names, not section numbers, so renumbering doesn't change them; a rule whose requirement changes gets a new ID. Statements about how this appendix itself changes carry no ID.
- **Test vectors:** `formats/testdata/` holds vector files. A vector file is UTF-8 JSON, without a byte-order mark, with no duplicate keys, no unpaired surrogates in strings, no number other than an integer (§B.3, rule `json.integer`), and no value nested more than 32 deep, counting the top-level object as depth 1. It is an object with exactly two keys: `op`, the operation its vectors exercise, and `vectors`, a non-empty array. Each vector is an object with `id`, a string unique in its file; `rules`, a non-empty array of the IDs it tests; `input`, valid input for the operation; `expected`; optionally `note`, a string; and no other keys. Both implementations reject a file that breaks any of this. `formats/invalid-vectors/` holds examples, each with one defect, named `<reason>--<name>.json`. The reasons are `json` (not UTF-8 JSON as above: a byte-order mark, an unpaired surrogate, or text that isn't JSON), `duplicate-key`, `number`, `depth`, `shape` (keys or value types that break the rules above, including a rule ID's form), `duplicate-id`, `op` (an operation this appendix doesn't define) and `input` (an `input` that isn't valid input for the operation). Each operation is defined next to the rules it tests, as `version.check` is in §B.2. Validating a file is an operation too: each format's validation vectors give an input and the expected outcome.
- **Every rule has a vector**, except the rules listed in `formats/pending.json`, each with the reason it has none yet.
- **Two implementations:** a vector belongs to the conformance suite only when two independent implementations, written in different languages, compute its `expected` value: `brightfield-formats` and a reference implementation.
- **Matching:** a result matches `expected` when the two are the same JSON value. Vectors check what an operation returns; the wording of error messages is tested by `brightfield-formats`' own tests.
- **Vectors win:** when this text and a vector in the suite disagree, the vector is authoritative, and the next version of this appendix corrects the text.
- **Schemas:** `formats/schemas/` holds a JSON Schema for each hashed object (§B.3). A schema checks an object's structure, but not every rule: JSON Schema's `integer` accepts `1.0`, which rule `json.integer` rejects. So the validator decides, and every object a schema rejects, the validator rejects too.
- **Validator:** the `brightfield-formats` crate provides readers, writers, and validators with no dependency on models or GPUs.
- **Examples:** the identifiers this spec gives as examples are computed from the fixtures in `formats/spec-examples.json`, whose Hub revisions are made up.
- **Conformant implementation:** one whose result matches `expected` for every vector in the suite, and whose outputs pass the validator.

### B.14 Changelog

**0.8** — Composed identifiers and references, with operations that test them (§B.13).
- §B.4: a hash scheme's version, in an identifier, is a number. A planted model's directory is no longer among the names, since its name is fixed (§B.4.1).
- §B.4.1: a planted-difference case has three models, the local model directories `a`, `b` and `sham`, and the rule no longer says where their training is recorded. A synthetic model's `model_repo` names its package and case, and its `model_revision` is its generator hash. Operation `id.model-ref` gives a model's reference, `model_repo` and `model_revision`.
- §B.4.2: a dictionary ID has a fifth part, `h<scheme>`, the hash scheme its hashes were computed with, which also covers the `rev7` of each local, planted or synthetic model in the same feature ID. Two dictionaries collide when their IDs are the same and their weights hashes differ, and a program that has read both hashes stops with an error that names them. Operations `id.dict-id` and `id.check-collisions`.
- §B.4.3: a header or manifest names a dictionary another file holds by its dictionary reference. A short form stands for a feature of the dictionary the format binds to its field, and is malformed in a field with none; it no longer refers to the first dictionary a header lists. Operation `id.parse-feature` gives the hash scheme. Operations `id.format-feature` and `id.resolve-short`.
- §B.11: `replicates` holds dictionary references. FVF binds no dictionary to a column or `INFO` key yet, so it allows no short form.
- §B.12.1: a case's `models/` holds local model directories, and no references.
- §B.13: the example identifiers are computed from fixtures.
- The hash scheme goes to `5` (§B.2), since dictionary and feature IDs change. Every format's version goes up: FVF to 0.11 and the others to 0.8.

**0.7** — The hash rules, with operations that test them (§B.13).
- §B.3: the file-set hash covers each file's path, as its UTF-8 bytes, byte length and SHA-256, so files can be hashed in parallel, and there is none when a file can't be read. Nothing is removed from a file read as text, not even a byte-order mark. An operation's input can give a directory.
- §B.4.1: a local model's identity files are `config.json`, `model.safetensors.index.json` and the `.safetensors` files directly in its directory whose names don't start with `.`, and its weights hash is their file-set hash; other files and subdirectories are left out, and a symbolic link counts as what it resolves to. A synthetic model's `rev7` comes from its generator hash, over `generator.json`'s canonical JSON and its tensors, so other files and formatting don't change it. A planted model is identified by the weights its package ships, its `model_repo` names the package, case and model, and its directory's name is a name (rule `id.name`).
- §B.4.2: tensor elements are hashed in row-major order.
- §B.5: a directory format's manifest records `content_hash`, the file-set hash of its files, leaving out the top-level `manifest.json` and entries whose names start with `.`; there is none when a directory under it that isn't left out can't be listed.
- §B.7: `config_hash` is the SHA-256 of the canonical JSON of the run's settings, and each input is recorded by its own identifier or hash.
- §B.9: the tokenizer hash covers one object holding the five sections, null for one `tokenizer.json` lacks, and is refused when the whole file breaks rule `json.canonical` or isn't an object. A corpus's `hash` is its content hash, or its file's SHA-256.
- §B.12.1: a case's `models/` holds one local model directory per model, or a reference.
- The hash scheme goes to `4` (§B.2), and covers the file-set, content and settings hashes. Every format's version goes up: FVF to 0.10 and the others to 0.7.

**0.6** — The schemas of the content that gets hashed, with operations that test them (§B.13).
- §B.3: a hashed object has no default values. It holds every key defined for it and no other: a reader rejects one that lacks a key, or holds a value of the wrong form, as malformed, and otherwise one with an unknown key as unsupported. Adding a key to one changes the hash scheme.
- §B.4.2: the weights hash covers the tensors and the `encoder` only; nothing else is hashed. A dictionary re-saved in another dtype gets a different hash.
- §B.4.4: in a layer with a mixture-of-experts block, `mlp_in` is what its router and experts receive, and `mlp_out` is what it adds to the residual stream. One expert's output and the router's choices have no hooks. A block whose router and experts receive different tensors isn't supported. This changes L2's hook text.
- §B.6.2: `token_pos` counts every token the model received, so a BOS is at position 0. A store that leaves positions out, as a sampled one does, keeps the others' numbers.
- §B.6.3: a dictionary holds exactly the tensors its `arch` and `objective` require, all `F32` or all `BF16`. BatchTopK's threshold is one tensor of shape `[1]`. `encoder` has the keys `arch`, `subtract_b_dec` and, for `topk`, `k`, and the manifest has no top-level `arch` key. What each `arch` computes is defined, including how TopK breaks ties; `subtract_b_dec` is true only when `d_out` equals `d_in`. There is no `input_normalization`: a scale is folded into the tensors. A dictionary is unsupported when its inputs are normalized token by token, or when `subtract_b_dec` is true and a `b_dec` was divided by a constant other than the one the inputs it is subtracted from were multiplied by. The constants folded in, BatchTopK's training `k` and how its threshold was estimated are recorded beside the training stats. Readers take no behaviour from the safetensors `__metadata__`.
- §B.9: the tokenizer hash also covers `post_processor`. Tokenization runs with truncation and padding off, and a language model without a `tokenizer.json` is refused. The per-document gate compares the token IDs the models receive, special tokens included.
- §B.12.4: each feature has its own probability of being active, in a tensor `sparsity`, and `generator.json`'s keys and values are defined. `embedding.safetensors` holds exactly two tensors, both `F32`. Sample positions are zero-based.
- §B.13: a schema doesn't decide where the validator does, and `formats/schemas/` holds one for each hashed object. The reasons an invalid vector file is rejected are listed, and each example has one defect.
- The hash scheme goes to `3` (§B.2), and covers rule `json.hashed-object`. Every format's version goes up: FVF to 0.9 and the others to 0.6.

**0.5** — JSON atoms and identifier grammars, with operations that test them (§B.13).
- §B.3: integers in JSON are limited to ±(2^53 − 1); hashed JSON is canonical as RFC 8785 defines it, and nested at most 32 deep; a value stored as an f32 is written as its exact f64 value. Vector files may hold integers (§B.13).
- §B.4: grammars for names, numbers, model references, dictionary IDs, sites, feature IDs and package references, and when a reader rejects an identifier as malformed or as unsupported. Some identifiers 0.4 allowed are malformed now, `matryoshka` is no longer an `arch`, and a default `model_short` can differ from 0.4's. A repository revision is a full git commit ID, of 40 or 64 lowercase hex characters.
- §B.4.4: hooks are defined, including `synthetic` at layer 0.
- §B.6.3: Matryoshka prefix sizes leave the hashed `encoder`.
- The hash scheme goes to `2` (§B.2), and covers §B.3's rules for hashed JSON. Every format's version goes up: FVF to 0.8 and the others to 0.5.

**0.4** — Versioning and conformance. Version strings have a syntax. Before 1.0 a reader accepts only the exact `0.x` versions it implements; from 1.0, any MINOR of a MAJOR it implements. Per-format versions are listed (§B.2) for the first time: every format is at 0.4 except FVF, which keeps its own numbering and goes to 0.7: one bump for formats 0.3's change to FVF, which didn't bump it, and for this version's. Every manifest records a hash-scheme version, `hash_scheme`, now `1`. §B.13 defines rule IDs, computed-value test vectors in a strict file format, two independent implementations, and vectors as authoritative when they disagree with the text. FVF: `COV_A` and `COV_B` come from the statistics stores, except in `DIFF` rows, and the `null` examples match §6.5.3.

**0.3** — Second review fixes: 12-character dictionary hash that also covers encoder and normalization settings, with no length fallback; alias character rule; precise local-weights hash and synthetic `rev7`; dictionary references and short forms with several dictionaries; crosscoder encoder tensors; canonical tokenizer hash plus a per-document token-ID gate; empirical p-value formula, z-test cap of 50, and the `none` test exception; ICC `k₀` formula; per-type FVF header values and new test names; FVF examples updated; planted cases include a sham model; sign-free direction matching and per-mode recall over callable types; per-mode calibration with hierarchical bootstrap and observed FDR; normative `toy-v0` generator specification (§B.12.4). Formats first exercised in Phase 4 remain provisional.

**0.2** — Review fixes: canonical weights hash with explicit length prefixes; width naming rule; `arch` split from `objective` and `origin`; model references for local and synthetic models; two-model feature IDs; sidecar manifests for single-file outputs; dictionary format (`.bfdict`) with normative tensor names and encoder settings; shard layout, capture dtype, sampling, and bf16 check for stores; knockout log, screen matrix, pan graph, and invariance report formats; nullable evidence and FQ columns with `evidence_evaluated`; total tier rule; comparability key with layer and hook lists, synthetic models, and a tokenizer rule; QUAL test types, FDR family, effect floors, and FILTER reasons; FQ defined; ICC(1) invariance; FVF 0.6 with `DIFF` rows, mode-specific headers, and new examples; truth-variant schema with don't-care rows; scoring for calibration over all tested rows and for circuit cases.

**0.1** — Initial draft (as a separate file in spec v0.10, merged into this appendix in v0.11): identifiers, common manifest, `.bfmap`, activation stores, provenance, licensing, comparability key, quality and evidence fields, FVF 0.5, truth-set packages and scoring protocol, conformance.

