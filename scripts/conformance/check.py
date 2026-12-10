"""Independent reference for the conformance vectors (SPEC.md §B.13). Standard library only.

Given formats/testdata, it validates every vector file, recomputes every vector's expected
value, and exits 1 on an invalid file, a mismatch, or an operation it does not implement.
Given --invalid formats/invalid-vectors, it exits 1 unless it rejects every file there for the
reason the file's name gives (the part before "--").
"""

import json
import math
import re
import struct
import sys
from pathlib import Path

USAGE = """usage: python3 -I scripts/conformance/check.py formats/testdata
       python3 -I scripts/conformance/check.py --invalid formats/invalid-vectors"""

MAX_DEPTH = 32  # §B.13; the top-level object is depth 1
VECTOR_KEYS = {"id", "rules", "input", "expected"}


class Invalid(Exception):
    """A vector file §B.13 rejects. `code` names the reason, and the files in
    formats/invalid-vectors/ are named after the codes. For a file with one defect,
    brightfield-formats' conformance test gives the same code; a file with several may be
    rejected for any of them."""

    def __init__(self, code, message):
        super().__init__(f"{message} [{code}]")
        self.code = code


# §B.2, rule version.syntax: two components of ASCII digits, no leading zeros, each < 2**32.
# [0-9] rather than \d, because \d matches every Unicode decimal digit in Python.
VERSION = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
U32_LIMIT = 2**32


def parse_version(text):
    """Returns (major, minor), or None when the string breaks rule version.syntax."""
    match = VERSION.fullmatch(text)
    if match is None:
        return None
    # 4294967295 has 10 digits. Checking length first also keeps int() under CPython's limit
    # on the number of digits it converts.
    if any(len(part) > 10 for part in match.groups()):
        return None
    major, minor = int(match.group(1)), int(match.group(2))
    if major >= U32_LIMIT or minor >= U32_LIMIT:
        return None
    return major, minor


def version_check_input(inp):
    """Valid input for version.check (§B.2), or Invalid."""
    if not isinstance(inp, dict) or set(inp) != {"implemented", "file"}:
        raise Invalid("input", "input must be an object with exactly implemented and file")
    if not isinstance(inp["file"], str):
        raise Invalid("input", "file must be a string")
    implemented = inp["implemented"]
    if not isinstance(implemented, list) or not all(
        isinstance(text, str) and parse_version(text) is not None for text in implemented
    ):
        raise Invalid("input", "implemented must be an array of well-formed versions")


def version_check(inp):
    """Operation version.check (§B.2)."""
    file_version = parse_version(inp["file"])
    if file_version is None:
        return {"outcome": "reject", "reason": "malformed"}
    implemented = [parse_version(text) for text in inp["implemented"]]
    major = file_version[0]
    if major == 0:
        accepted = file_version in implemented  # rule version.zero-major-exact
    else:
        accepted = any(v[0] == major for v in implemented)  # rule version.same-major-any-minor
    if accepted:
        return {"outcome": "accept"}
    return {"outcome": "reject", "reason": "unsupported"}  # rule version.reject-unsupported


# §B.3, rule json.integer.
MAX_INTEGER = 2**53 - 1
INTEGER = re.compile(r"-?(0|[1-9][0-9]*)")


def read_integer(text):
    """The value of `text` when it is exactly an integer as rule json.integer defines one,
    else None. The length check keeps int() under CPython's limit on digits."""
    if INTEGER.fullmatch(text) is None or text == "-0" or len(text.lstrip("-")) > 16:
        return None
    value = int(text)
    return value if abs(value) <= MAX_INTEGER else None


class Reject(Exception):
    """Input that rule json.canonical refuses."""


def parse_for_canonical(text):
    """Parses JSON text with the limits of rule json.canonical; each number becomes the nearest
    float. Raises Reject."""

    def members(pairs):
        names = set()
        for name, _ in pairs:
            if name in names:
                raise Reject(f"duplicate member name {name!r}")
            names.add(name)
        return dict(pairs)

    def number(token):
        x = float(token)  # correctly rounded
        if math.isinf(x):
            raise Reject(f"a number that rounds to an infinite f64: {token}")
        return x

    def constant(name):
        raise Reject(f"{name} is not JSON")

    try:
        value = json.loads(
            text,
            object_pairs_hook=members,
            parse_int=number,
            parse_float=number,
            parse_constant=constant,
        )
    except (json.JSONDecodeError, RecursionError) as e:
        raise Reject(str(e)) from None
    strings, _, deepest = walk(value)
    if any(0xD800 <= ord(c) <= 0xDFFF for s in strings for c in s):
        raise Reject("an unpaired surrogate")
    if deepest > MAX_DEPTH:
        raise Reject(f"a value nested more than {MAX_DEPTH} deep")
    return value


def format_number(x):
    """A finite float as ECMAScript writes it (RFC 8785), or None for NaN and the infinities.
    repr() gives the shortest digits that read back as x."""
    if math.isnan(x) or math.isinf(x):
        return None
    if x == 0:
        return "0"  # -0 as well
    if x < 0:
        return "-" + format_number(-x)
    mantissa, _, exponent = repr(x).partition("e")
    whole, _, fraction = mantissa.partition(".")
    digits = (whole + fraction).lstrip("0")
    e = (int(exponent) if exponent else 0) - len(fraction)  # x = int(digits) * 10**e
    stripped = digits.rstrip("0")
    e += len(digits) - len(stripped)
    digits = stripped
    k = len(digits)
    n = e + k  # x = 0.d1d2...dk * 10**n
    if k <= n <= 21:
        return digits + "0" * (n - k)
    if 0 < n <= 21:
        return digits[:n] + "." + digits[n:]
    if -6 < n <= 0:
        return "0." + "0" * -n + digits
    sign = "-" if n - 1 < 0 else "+"
    head = digits[0] + ("." + digits[1:] if k > 1 else "")
    return f"{head}e{sign}{abs(n - 1)}"


ESCAPES = {'"': '\\"', "\\": "\\\\", "\b": "\\b", "\f": "\\f", "\n": "\\n", "\r": "\\r", "\t": "\\t"}


def format_string(s):
    out = ['"']
    for c in s:
        if c in ESCAPES:
            out.append(ESCAPES[c])
        elif c < " ":
            out.append(f"\\u{ord(c):04x}")
        else:
            out.append(c)
    out.append('"')
    return "".join(out)


def canonical(value):
    """RFC 8785 for a value parse_for_canonical returned."""
    if value is None:
        return "null"
    if value is True:
        return "true"
    if value is False:
        return "false"
    if isinstance(value, float):
        return format_number(value)
    if isinstance(value, str):
        return format_string(value)
    if isinstance(value, list):
        return "[" + ",".join(canonical(item) for item in value) + "]"
    # UTF-16BE bytes sort in the order of UTF-16 code units.
    names = sorted(value, key=lambda name: name.encode("utf-16-be"))
    return "{" + ",".join(format_string(n) + ":" + canonical(value[n]) for n in names) + "}"


def one_key(inp, name, valid):
    if not isinstance(inp, dict) or set(inp) != {name} or not valid(inp[name]):
        raise Invalid("input", f"input must be an object with exactly one valid key, {name}")


def text_input(inp):
    """Input for json.canonicalize and json.read-integer (§B.3)."""
    one_key(inp, "text", lambda v: isinstance(v, str))


BITS = re.compile(r"[0-9a-f]{8}|[0-9a-f]{16}")


def bits_input(inp):
    """Input for json.format-number (§B.3)."""
    one_key(inp, "bits", lambda v: isinstance(v, str) and BITS.fullmatch(v) is not None)


def json_canonicalize(inp):
    """Operation json.canonicalize (§B.3)."""
    try:
        return {"outcome": "accept", "canonical": canonical(parse_for_canonical(inp["text"]))}
    except Reject:
        return {"outcome": "reject"}


def json_format_number(inp):
    """Operation json.format-number (§B.3). Unpacking an f32 into a Python float widens it
    exactly (rule json.f32-exact)."""
    bits = bytes.fromhex(inp["bits"])
    (x,) = struct.unpack(">f" if len(bits) == 4 else ">d", bits)
    text = format_number(x)
    return {"outcome": "reject"} if text is None else {"outcome": "accept", "canonical": text}


def json_read_integer(inp):
    """Operation json.read-integer (§B.3)."""
    value = read_integer(inp["text"])
    return {"outcome": "reject"} if value is None else {"outcome": "accept", "value": value}


# §B.4: identifiers. Character classes are spelled out, because \d and str.isdigit() accept
# non-ASCII digits and str.lower() lowercases non-ASCII letters.
NAME = re.compile(r"[a-z0-9][a-z0-9.-]*")
DIGITS = re.compile(r"[0-9]+")
LOWER_HEX = re.compile(r"[0-9a-f]+")
ARCH_SHAPE = re.compile(r"[a-z][a-z0-9]*")
SITE_CHARS = re.compile(r"[a-z0-9._-]+")
SINGLE_SITE = re.compile(r"([0-9]+)\.([a-z][a-z0-9_]*)")
ARCHS = {"relu", "topk", "batchtopk", "jumprelu"}
HOOKS = {"resid_pre", "attn_out", "mlp_in", "mlp_out", "resid_post", "synthetic"}
KEEP = set("abcdefghijklmnopqrstuvwxyz0123456789.-")


class Malformed(Exception):
    """An identifier that breaks a rule of §B.4."""


def is_name(text):
    """Rule id.name."""
    return NAME.fullmatch(text) is not None


def id_number(text):
    """Rule id.number: the value, or None. The length check keeps int() under CPython's limit
    on digits (vector index-five-thousand-digits)."""
    if DIGITS.fullmatch(text) is None or (len(text) > 1 and text[0] == "0") or len(text) > 16:
        return None
    value = int(text)
    return value if value <= MAX_INTEGER else None


def lower_hex(text, length):
    return len(text) == length and LOWER_HEX.fullmatch(text) is not None


def model_short_from_repo(repo):
    """Rule id.model-short-from-repo: the default model_short, or None."""
    name = repo.rpartition("/")[2]
    short = "".join(
        chr(ord(c) + 32) if "A" <= c <= "Z" else c if c in KEEP else "-" for c in name
    )
    return short if is_name(short) else None


def rev7_from_revision(revision):
    """Rule id.rev7-from-revision: the rev7 of a full git commit ID, or None."""
    return revision[:7] if lower_hex(revision, 40) or lower_hex(revision, 64) else None


def width_from_text(text):
    """Rule id.width: k if and only if a multiple of 1,024."""
    if text.endswith("k"):
        n = id_number(text[:-1])
        width = None if n is None else n * 1024
    else:
        width = id_number(text)
        if width is not None and width % 1024 == 0:
            width = None
    if width is None or not 1 <= width <= MAX_INTEGER:
        raise Malformed(f"width {text!r}")
    return width


def parse_feature(text):
    """§B.4.3. Returns the operation's accept result, or raises Malformed; the caller decides
    unsupported from arch, hook and site, after the whole text is known to be well formed."""
    body, colon, index_text = text.partition(":")
    segments = body.split("/")
    if len(segments) != 3:
        raise Malformed("expected <models>/<site>/<dict_id>")
    model_texts, site_text, dict_text = segments
    model_parts = model_texts.split("~")
    if len(model_parts) > 2:
        raise Malformed("more than two model references")
    models = []
    for part in model_parts:
        short, at, rev7 = part.partition("@")
        if not at or not is_name(short) or not lower_hex(rev7, 7):
            raise Malformed(f"model reference {part!r}")
        models.append({"model_short": short, "rev7": rev7})
    if SITE_CHARS.fullmatch(site_text) is None:
        raise Malformed(f"site {site_text!r}")
    single = SINGLE_SITE.fullmatch(site_text)
    layer = hook = None
    if single:
        layer = id_number(single.group(1))
        hook = single.group(2)
        if layer is None:
            raise Malformed(f"layer {single.group(1)!r}")
        if hook == "synthetic" and layer != 0:
            raise Malformed("hook synthetic is only at layer 0")
    dict_parts = dict_text.split("-")
    if len(dict_parts) != 4:
        raise Malformed(f"dictionary ID {dict_text!r}")
    arch, width_text, seed_text, hash12 = dict_parts
    if ARCH_SHAPE.fullmatch(arch) is None:
        raise Malformed(f"arch {arch!r}")
    width = width_from_text(width_text)
    seed = id_number(seed_text[1:]) if seed_text.startswith("s") else None
    if seed is None:
        raise Malformed(f"seed {seed_text!r}")
    if not lower_hex(hash12, 12):
        raise Malformed(f"hash12 {hash12!r}")
    index = None
    if colon:
        index = id_number(index_text)
        if index is None or index >= width:
            raise Malformed(f"index {index_text!r} for width {width}")
    supported = arch in ARCHS and single is not None and hook in HOOKS
    return supported, {
        "outcome": "accept",
        "models": models,
        "layer": layer,
        "hook": hook,
        "arch": arch,
        "width": width,
        "seed": seed,
        "hash12": hash12,
        "index": index,
    }


def id_parse_feature(inp):
    """Operation id.parse-feature (§B.4.3)."""
    try:
        supported, result = parse_feature(inp["text"])
    except Malformed:
        return {"outcome": "reject", "reason": "malformed"}
    return result if supported else {"outcome": "reject", "reason": "unsupported"}


def repo_input(inp):
    """Input for id.model-short (§B.4.1)."""
    one_key(inp, "repo", lambda v: isinstance(v, str))


def id_model_short(inp):
    """Operation id.model-short (§B.4.1)."""
    short = model_short_from_repo(inp["repo"])
    return {"outcome": "reject"} if short is None else {"outcome": "accept", "model_short": short}


def revision_input(inp):
    """Input for id.rev7 (§B.4.1)."""
    one_key(inp, "revision", lambda v: isinstance(v, str))


def id_rev7(inp):
    """Operation id.rev7 (§B.4.1)."""
    rev7 = rev7_from_revision(inp["revision"])
    return {"outcome": "reject"} if rev7 is None else {"outcome": "accept", "rev7": rev7}


def id_parse_package_ref(inp):
    """Operation id.parse-package-ref (§B.4.5)."""
    package, at, version = inp["text"].partition("@")
    if not at or not is_name(package) or parse_version(version) is None:
        return {"outcome": "reject"}
    return {"outcome": "accept", "package": package, "version": version}


# Operation name -> (input validator, operation).
OPERATIONS = {
    "version.check": (version_check_input, version_check),
    "json.canonicalize": (text_input, json_canonicalize),
    "json.format-number": (bits_input, json_format_number),
    "json.read-integer": (text_input, json_read_integer),
    "id.parse-feature": (text_input, id_parse_feature),
    "id.model-short": (repo_input, id_model_short),
    "id.rev7": (revision_input, id_rev7),
    "id.parse-package-ref": (text_input, id_parse_package_ref),
}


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
    seen = set()
    for key, _ in pairs:
        if key in seen:
            raise Invalid("duplicate-key", f"duplicate key {key!r}")
        seen.add(key)
    return dict(pairs)


class Number:
    """A number §B.13 doesn't allow in a vector file: anything but an integer as rule
    json.integer defines one. It is reported once the whole file has parsed, so that text like
    `01` or `1.` is a JSON syntax error here, as it is in serde_json."""

    def __init__(self, text):
        self.text = text


def vector_int(text):
    value = read_integer(text)
    return Number(text) if value is None else value


def no_constant(name):
    raise Invalid("json", f"{name} is not JSON")


def walk(doc):
    """(strings, numbers, depth) of a parsed value: every string, object keys included; every
    Number; and the depth of the most deeply nested value, counting `doc` itself as 1. Not
    recursive, so a deeply nested file can't exhaust Python's stack here."""
    strings, numbers, deepest = [], [], 0
    stack = [(doc, 1)]
    while stack:
        value, level = stack.pop()
        deepest = max(deepest, level)
        if isinstance(value, str):
            strings.append(value)
        elif isinstance(value, Number):
            numbers.append(value)
        elif isinstance(value, list):
            stack.extend((item, level + 1) for item in value)
        elif isinstance(value, dict):
            strings.extend(value)
            stack.extend((item, level + 1) for item in value.values())
    return strings, numbers, deepest


def load(data):
    """Parses a vector file's bytes as §B.13 requires, or raises Invalid."""
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as e:
        raise Invalid("json", f"not UTF-8: {e}") from None
    try:
        doc = json.loads(
            text,
            object_pairs_hook=no_duplicate_keys,
            parse_int=vector_int,
            parse_float=Number,
            parse_constant=no_constant,
        )
    except json.JSONDecodeError as e:
        raise Invalid("json", str(e)) from None
    except RecursionError:
        # How deep Python's parser goes depends on the Python version; serde_json stops at 128.
        raise Invalid("depth", f"nested more than {MAX_DEPTH} deep") from None
    strings, numbers, deepest = walk(doc)
    # Python decodes an unpaired surrogate escape into a lone surrogate; serde_json refuses it.
    if any(0xD800 <= ord(c) <= 0xDFFF for s in strings for c in s):
        raise Invalid("json", "a string holds an unpaired surrogate")
    if numbers:
        raise Invalid("number", f"a number ({numbers[0].text})")
    if deepest > MAX_DEPTH:
        raise Invalid("depth", f"nested more than {MAX_DEPTH} deep")
    return doc


def validate(doc):
    """Checks a parsed vector file's structure (§B.13); returns its operation and vectors."""
    if not isinstance(doc, dict) or set(doc) != {"op", "vectors"}:
        raise Invalid("shape", "the top level must be an object with exactly op and vectors")
    op, vectors = doc["op"], doc["vectors"]
    if not isinstance(op, str):
        raise Invalid("shape", "op must be a string")
    if not isinstance(vectors, list) or not vectors:
        raise Invalid("shape", "vectors must be a non-empty array")
    if op not in OPERATIONS:
        raise Invalid("op", f"operation {op} is not implemented")
    valid_input = OPERATIONS[op][0]
    ids = set()
    for vector in vectors:
        if not isinstance(vector, dict):
            raise Invalid("shape", "a vector must be an object")
        if not VECTOR_KEYS <= set(vector) <= VECTOR_KEYS | {"note"}:
            raise Invalid("shape", f"a vector has keys {sorted(vector)}")
        vid = vector["id"]
        if not isinstance(vid, str):
            raise Invalid("shape", "id must be a string")
        if vid in ids:
            raise Invalid("duplicate-id", f"duplicate id {vid}")
        ids.add(vid)
        rules = vector["rules"]
        if not isinstance(rules, list) or not rules or not all(isinstance(r, str) for r in rules):
            raise Invalid("shape", f"{vid}: rules must be a non-empty array of strings")
        if "note" in vector and not isinstance(vector["note"], str):
            raise Invalid("shape", f"{vid}: note must be a string")
        try:
            valid_input(vector["input"])
        except Invalid as e:
            raise Invalid(e.code, f"{vid}: {e}") from None
    return op, vectors


def check_file(path, name):
    """Returns (number of vectors, list of failure messages)."""
    try:
        op, vectors = validate(load(path.read_bytes()))
    except Invalid as e:
        return 0, [f"{name}: invalid: {e}"]
    operation = OPERATIONS[op][1]
    failures = []
    for vector in vectors:
        got = operation(vector["input"])
        if not same(got, vector["expected"]):
            failures.append(f"{name}/{vector['id']}: expected {vector['expected']}, got {got}")
    return len(vectors), failures


def check_invalid(path, name):
    """Returns a failure message, or None when the file is rejected for its named reason."""
    want = path.stem.split("--")[0]
    try:
        validate(load(path.read_bytes()))
    except Invalid as e:
        return None if e.code == want else f"{name}: rejected as {e.code}, not {want}: {e}"
    return f"{name}: accepted, but it should be rejected as {want}"


def main(argv):
    args = argv[1:]
    invalid = args[:1] == ["--invalid"]
    if invalid:
        args = args[1:]
    if len(args) != 1:
        print(USAGE, file=sys.stderr)
        return 2
    root = Path(args[0])
    files = sorted(p for p in root.rglob("*.json") if p.is_file())
    if not files:
        print(f"no vector files under {root}", file=sys.stderr)
        return 1
    total, failures = 0, []
    for path in files:
        name = path.relative_to(root).as_posix()
        if invalid:
            problem = check_invalid(path, name)
            failures.extend([problem] if problem else [])
        else:
            count, problems = check_file(path, name)
            total += count
            failures.extend(problems)
    for problem in failures:
        print(problem, file=sys.stderr)
    if failures:
        return 1
    if invalid:
        print(f"{len(files)} invalid files rejected, each for the reason its name gives")
    else:
        print(f"{total} vectors in {len(files)} files match")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
