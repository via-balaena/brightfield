# Readings for Section B.4.5 (Truth-Set Package Reference) and Section B.2 (`rule:version.syntax`)

This file records every point where the specification text for Section B.2's `rule:version.syntax` and Section B.4.5's `rule:id.package-ref` (as used by `id.model-ref` for `planted` and `synthetic` models) admits more than one reading, including readings considered and dismissed.

---

## `rule:version.syntax` (Section B.2)

### Point 1: Upper bound of `4294967295` (`2^32 - 1`) versus Section B.4's `9007199254740991` (`2^53 - 1`)
- **Quote:** "Version strings: a version is `MAJOR.MINOR`: two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them. A reader rejects a file whose version string has any other form. `rule:version.syntax`"
- **Readings:**
  - **Reading A:** Both `MAJOR` and `MINOR` in a package reference's `<version>` must be at most `4294967295` (`2^32 - 1`), as `rule:version.syntax` defines; `4294967296` is rejected.
  - **Reading B:** Because `<package>@<version>` is an identifier in Section B.4, `MAJOR` and `MINOR` follow `rule:id.number` and allow values up to `9007199254740991` (`2^53 - 1`).
- **Differentiating input:** For `id.model-ref`, `{"kind": "synthetic", "package": "planted-v1@1.4294967296", "case_id": "c1", "generator_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A returns `{"outcome": "reject"}`; Reading B returns `{"outcome": "accept", ...}`.
- **Chosen reading and why:** **Reading A.** Section B.4.5 explicitly delegates version validation to Section B.2 ("and its version in Section B.2's `MAJOR.MINOR` syntax"), whose rule `version.syntax` fixes the upper bound at `4294967295`. Reading B is dismissed.

### Point 2: Version `"0.0"`, three-part versions (`1.0.0`), and `v`-prefixes (`v1.0`)
- **Quote:** "two decimal integers written in ASCII digits, each from 0 to 4294967295, with no sign, no leading zero (except in `0` itself), and nothing else around them. `rule:version.syntax`"
- **Readings:**
  - **Reading A:** `"0.0"` is valid (both `MAJOR` and `MINOR` may be `0`), while `"1.0.0"`, `"1"`, `"v1.0"`, `"01.0"`, `"1.00"`, and `"+1.0"` are all rejected.
  - **Reading B:** `"0.0"` is disallowed (requiring at least `"0.1"`), or three-component semver `"1.0.0"` is accepted for truth-set packages.
- **Differentiating input:** For `id.model-ref`, `{"kind": "synthetic", "package": "toy-v0@0.0", "case_id": "c1", "generator_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A accepts; the `0.0`-disallowed variant of Reading B rejects.
- **Chosen reading and why:** **Reading A.** "each from 0 to 4294967295" explicitly permits `0` in both positions, and "two decimal integers ... and nothing else around them" excludes 3-part versions and `v` prefixes. Reading B is dismissed.

---

## `rule:id.package-ref` (Section B.4.5)

### Point 1: Syntax-only version check versus format-version compatibility check
- **Quote:** "`<package>@<version>`: the package's name, which is a name (Section B.4), and its version in Section B.2's `MAJOR.MINOR` syntax, e.g. `planted-v1@1.0`. The string holds exactly one `@`. `rule:id.package-ref`"
- **Readings:**
  - **Reading A:** A truth-set package reference checks `<package>` against `rule:id.name`, checks that there is a single `@`, and checks `<version>` against `rule:version.syntax` only. Section B.2's format-version compatibility rules (`rule:version.zero-major-exact`, `rule:version.same-major-any-minor`, `rule:version.reject-unsupported`, where `bench-package` is at format version `0.8`) do not apply to the truth-set package's own release version.
  - **Reading B:** `<version>` is also checked for compatibility with `bench-package`'s format version `0.8` under Section B.2's reader rules.
- **Differentiating input:** For `id.model-ref`, `{"kind": "synthetic", "package": "planted-v1@1.0", "case_id": "c1", "generator_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A accepts; Reading B rejects `"1.0"` because `bench-package` format version is `"0.8"`.
- **Chosen reading and why:** **Reading A.** Section B.4.5 explicitly says "in Section B.2's `MAJOR.MINOR` syntax", and its own normative example is `planted-v1@1.0` while the `bench-package` format is at version `0.8`. Reading B is dismissed.

### Point 2: Splitting on `@` and empty components
- **Quote:** "`<package>@<version>`: the package's name, which is a name (Section B.4), and its version in Section B.2's `MAJOR.MINOR` syntax, e.g. `planted-v1@1.0`. The string holds exactly one `@`. `rule:id.package-ref`"
- **Readings:**
  - **Reading A:** The string must contain exactly one `@`; the substring before `@` must be a valid `rule:id.name` (hence non-empty and matching `[a-z0-9][a-z0-9.-]*`); and the substring after `@` must satisfy `rule:version.syntax` (hence non-empty `MAJOR.MINOR`).
  - **Reading B:** Whitespace around `@` or around the package reference is trimmed before validation.
- **Differentiating input:** For `id.model-ref`, `{"kind": "synthetic", "package": "planted-v1@1.0 ", "case_id": "c1", "generator_hash": "0000000000000000000000000000000000000000000000000000000000000000"}`. Reading A returns `{"outcome": "reject"}`; Reading B trims and accepts.
- **Chosen reading and why:** **Reading A.** `rule:version.syntax` explicitly states "and nothing else around them", and `rule:id.name` allows no spaces. Reading B is dismissed.
