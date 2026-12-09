"""Independent reference for the conformance vectors in formats/testdata/ (SPEC.md §B.13).

Recomputes every vector's expected result and exits non-zero on any mismatch, on a malformed
vector file, or on an operation this reference does not implement. Standard library only.

Usage: python3 -I scripts/conformance/check.py formats/testdata
"""

import json
import re
import sys
from pathlib import Path

VECTOR_KEYS = {"id", "rules", "input", "expected", "note"}

# §B.2, rule version.syntax: two components of ASCII digits, no leading zeros, each < 2**32.
# [0-9] rather than \d, because \d matches every Unicode decimal digit in Python.
VERSION = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
U32_LIMIT = 2**32


def parse_version(text):
    """Returns (major, minor), or None when the string breaks rule version.syntax."""
    match = VERSION.fullmatch(text)
    if match is None:
        return None
    major, minor = int(match.group(1)), int(match.group(2))
    if major >= U32_LIMIT or minor >= U32_LIMIT:
        return None
    return major, minor


def version_check(inp):
    """Operation version.check (§B.2)."""
    file_version = parse_version(inp["file"])
    if file_version is None:
        return {"outcome": "reject", "reason": "malformed"}
    implemented = []
    for text in inp["implemented"]:
        parsed = parse_version(text)
        if parsed is None:
            raise ValueError(f"implemented holds a malformed version: {text!r}")
        implemented.append(parsed)
    major = file_version[0]
    if major == 0:
        accepted = file_version in implemented  # rule version.zero-major-exact
    else:
        accepted = any(v[0] == major for v in implemented)  # rule version.same-major-any-minor
    if accepted:
        return {"outcome": "accept"}
    return {"outcome": "reject", "reason": "unsupported"}  # rule version.reject-unsupported


OPERATIONS = {"version.check": version_check}


def same(a, b):
    """JSON equality with types kept apart: Python's == treats True as 1 and 1 as 1.0."""
    if type(a) is not type(b):
        return False
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    return a == b


def no_duplicate_keys(pairs):
    keys = [k for k, _ in pairs]
    if len(keys) != len(set(keys)):
        raise ValueError(f"duplicate key in {keys}")
    return dict(pairs)


def no_constants(name):
    raise ValueError(f"{name} is not JSON")


def load(path):
    """Parses strictly: no duplicate keys, no NaN or Infinity."""
    return json.loads(
        path.read_text(encoding="utf-8"),
        object_pairs_hook=no_duplicate_keys,
        parse_constant=no_constants,
    )


def check_file(path, name):
    """Returns (number of vectors, list of failure messages)."""
    doc = load(path)
    if not isinstance(doc, dict) or set(doc) != {"op", "vectors"}:
        return 0, [f"{name}: top-level keys must be exactly op and vectors"]
    op = doc["op"]
    if op not in OPERATIONS:
        return 0, [f"{name}: operation {op} not implemented"]
    failures, seen = [], set()
    for vector in doc["vectors"]:
        vid = vector.get("id")
        if vid in seen:
            failures.append(f"{name}: duplicate id {vid}")
        seen.add(vid)
        unknown = set(vector) - VECTOR_KEYS
        if unknown:
            failures.append(f"{name}/{vid}: unknown keys {sorted(unknown)}")
        got = OPERATIONS[op](vector["input"])
        if not same(got, vector["expected"]):
            failures.append(f"{name}/{vid}: expected {vector['expected']}, got {got}")
    return len(doc["vectors"]), failures


def main(argv):
    if len(argv) != 2:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    root = Path(argv[1])
    files = sorted(root.rglob("*.json"))
    if not files:
        print(f"no vector files under {root}", file=sys.stderr)
        return 1
    total, failures = 0, []
    for path in files:
        count, problems = check_file(path, path.relative_to(root).as_posix())
        total += count
        failures.extend(problems)
    for problem in failures:
        print(problem, file=sys.stderr)
    if failures:
        return 1
    print(f"{total} vectors in {len(files)} files match")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
