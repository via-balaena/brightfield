#!/usr/bin/env python3
"""Blind reference implementation of five Appendix B conformance operations."""

import hashlib
import json
import math
import struct
import sys

BS = chr(0x5C)
QT = chr(0x22)
SL = chr(0x2F)
CH_BS = chr(0x08)
CH_TAB = chr(0x09)
CH_LF = chr(0x0A)
CH_FF = chr(0x0C)
CH_CR = chr(0x0D)
CH_BOM = chr(0xFEFF)

JSON_WS = frozenset((chr(0x20), CH_TAB, CH_LF, CH_CR))
ASCII_DIGITS = frozenset("0123456789")
HEX_LOWER = frozenset("0123456789abcdef")
HEX_ANY = frozenset("0123456789abcdefABCDEF")

MAX_SAFE_INT = 9007199254740991  # 2^53 - 1
MAX_JSON_DEPTH = 32

TOKENIZER_SECTION_KEYS = (
    "added_tokens",
    "model",
    "normalizer",
    "post_processor",
    "pre_tokenizer",
)


class JsonReject(Exception):
    """Raised when JSON text is malformed or breaks rule json.canonical."""


class InvalidInputError(Exception):
    """Raised when an operation input object is not valid input for OP."""


class JNull:
    __slots__ = ()


JNULL = JNull()


class JBool:
    __slots__ = ("val",)

    def __init__(self, val: bool) -> None:
        self.val = val


class JNumber:
    __slots__ = ("val",)

    def __init__(self, val: float) -> None:
        self.val = val


class JString:
    __slots__ = ("val",)

    def __init__(self, val: str) -> None:
        self.val = val


class JArray:
    __slots__ = ("items",)

    def __init__(self, items: list) -> None:
        self.items = items


class JObject:
    __slots__ = ("members",)

    def __init__(self, members: dict) -> None:
        self.members = members


class _BadInt:
    """Sentinel for a JSON number in FILE that does not satisfy json.integer."""

    __slots__ = ()


class _BadObject:
    """Sentinel for a JSON object in FILE that had duplicate keys."""

    __slots__ = ()


def _skip_ws(text: str, idx: int) -> int:
    n = len(text)
    while idx < n and text[idx] in JSON_WS:
        idx += 1
    return idx


def _parse_json_string(text: str, idx: int) -> tuple[str, int]:
    n = len(text)
    if idx >= n or text[idx] != QT:
        raise JsonReject("expected string")
    idx += 1
    chars: list[str] = []
    while idx < n:
        ch = text[idx]
        if ch == QT:
            return "".join(chars), idx + 1
        if ch == BS:
            idx += 1
            if idx >= n:
                raise JsonReject("unterminated escape")
            esc = text[idx]
            idx += 1
            if esc == QT:
                chars.append(QT)
            elif esc == BS:
                chars.append(BS)
            elif esc == SL:
                chars.append(SL)
            elif esc == "b":
                chars.append(CH_BS)
            elif esc == "f":
                chars.append(CH_FF)
            elif esc == "n":
                chars.append(CH_LF)
            elif esc == "r":
                chars.append(CH_CR)
            elif esc == "t":
                chars.append(CH_TAB)
            elif esc == "u":
                if idx + 4 > n:
                    raise JsonReject("short unicode escape")
                h1 = text[idx : idx + 4]
                if not all(c in HEX_ANY for c in h1):
                    raise JsonReject("bad hex in unicode escape")
                idx += 4
                code = int(h1, 16)
                if 0xDC00 <= code <= 0xDFFF:
                    raise JsonReject("lone low surrogate")
                if 0xD800 <= code <= 0xDBFF:
                    if idx + 6 > n or text[idx] != BS or text[idx + 1] != "u":
                        raise JsonReject("lone high surrogate")
                    h2 = text[idx + 2 : idx + 6]
                    if not all(c in HEX_ANY for c in h2):
                        raise JsonReject("bad hex in low surrogate")
                    low = int(h2, 16)
                    if not (0xDC00 <= low <= 0xDFFF):
                        raise JsonReject("unpaired high surrogate")
                    idx += 6
                    scalar = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00)
                    chars.append(chr(scalar))
                else:
                    chars.append(chr(code))
            else:
                raise JsonReject("invalid escape")
        else:
            cp = ord(ch)
            if cp < 0x20:
                raise JsonReject("unescaped control character")
            if 0xD800 <= cp <= 0xDFFF:
                raise JsonReject("raw unpaired surrogate")
            chars.append(ch)
            idx += 1
    raise JsonReject("unterminated string")


def _scan_number_token(text: str, idx: int) -> tuple[str, int]:
    start = idx
    n = len(text)
    if idx < n and text[idx] == "-":
        idx += 1
    if idx >= n:
        raise JsonReject("bare minus")
    if text[idx] == "0":
        idx += 1
        if idx < n and text[idx] in ASCII_DIGITS:
            raise JsonReject("leading zero")
    elif "1" <= text[idx] <= "9":
        idx += 1
        while idx < n and text[idx] in ASCII_DIGITS:
            idx += 1
    else:
        raise JsonReject("expected digit")

    if idx < n and text[idx] == ".":
        idx += 1
        if idx >= n or text[idx] not in ASCII_DIGITS:
            raise JsonReject("expected fraction digit")
        while idx < n and text[idx] in ASCII_DIGITS:
            idx += 1

    if idx < n and text[idx] in ("e", "E"):
        idx += 1
        if idx < n and text[idx] in ("+", "-"):
            idx += 1
        if idx >= n or text[idx] not in ASCII_DIGITS:
            raise JsonReject("expected exponent digit")
        while idx < n and text[idx] in ASCII_DIGITS:
            idx += 1

    return text[start:idx], idx


def _parse_hashed_value(text: str, idx: int, depth: int):
    if depth > MAX_JSON_DEPTH:
        raise JsonReject("nesting depth exceeds 32")
    n = len(text)
    if idx >= n:
        raise JsonReject("unexpected end of JSON")
    ch = text[idx]
    if ch == QT:
        s, idx = _parse_json_string(text, idx)
        return JString(s), idx
    if ch == "{":
        idx = _skip_ws(text, idx + 1)
        if idx < n and text[idx] == "}":
            return JObject({}), idx + 1
        members: dict[str, object] = {}
        while True:
            if idx >= n or text[idx] != QT:
                raise JsonReject("expected object key")
            key, idx = _parse_json_string(text, idx)
            if key in members:
                raise JsonReject("duplicate member name")
            idx = _skip_ws(text, idx)
            if idx >= n or text[idx] != ":":
                raise JsonReject("expected colon")
            idx = _skip_ws(text, idx + 1)
            val, idx = _parse_hashed_value(text, idx, depth + 1)
            members[key] = val
            idx = _skip_ws(text, idx)
            if idx >= n:
                raise JsonReject("unterminated object")
            if text[idx] == "}":
                return JObject(members), idx + 1
            if text[idx] != ",":
                raise JsonReject("expected comma or closing brace")
            idx = _skip_ws(text, idx + 1)
    if ch == "[":
        idx = _skip_ws(text, idx + 1)
        if idx < n and text[idx] == "]":
            return JArray([]), idx + 1
        items: list[object] = []
        while True:
            val, idx = _parse_hashed_value(text, idx, depth + 1)
            items.append(val)
            idx = _skip_ws(text, idx)
            if idx >= n:
                raise JsonReject("unterminated array")
            if text[idx] == "]":
                return JArray(items), idx + 1
            if text[idx] != ",":
                raise JsonReject("expected comma or closing bracket")
            idx = _skip_ws(text, idx + 1)
    if ch == "t" and text[idx : idx + 4] == "true":
        return JBool(True), idx + 4
    if ch == "f" and text[idx : idx + 5] == "false":
        return JBool(False), idx + 5
    if ch == "n" and text[idx : idx + 4] == "null":
        return JNULL, idx + 4
    if ch == "-" or ch in ASCII_DIGITS:
        token, idx = _scan_number_token(text, idx)
        try:
            fval = float(token)
        except OverflowError as exc:
            raise JsonReject("number overflows f64") from exc
        if math.isinf(fval) or math.isnan(fval):
            raise JsonReject("number rounds to non-finite f64")
        return JNumber(fval), idx
    raise JsonReject("unexpected character")


def parse_hashed_json(text: str):
    idx = _skip_ws(text, 0)
    val, idx = _parse_hashed_value(text, idx, 1)
    idx = _skip_ws(text, idx)
    if idx != len(text):
        raise JsonReject("trailing content")
    return val


def format_ecmascript_number(val: float) -> str:
    if math.isnan(val) or math.isinf(val):
        raise ValueError("cannot format non-finite number")
    if val == 0.0:
        return "0"
    sign = ""
    if val < 0.0:
        sign = "-"
        val = -val
    r = repr(val)
    if "e" in r or "E" in r:
        mant, exp_s = r.lower().split("e")
        exp = int(exp_s)
        digits = mant.replace(".", "").rstrip("0") or "0"
        n = exp + 1
    else:
        int_part, frac_part = r.split(".")
        if int_part != "0":
            n = len(int_part)
            digits = (int_part + ("" if frac_part == "0" else frac_part)).rstrip("0")
        else:
            stripped = frac_part.lstrip("0")
            zeros = len(frac_part) - len(stripped)
            n = -zeros
            digits = stripped.rstrip("0")
    k = len(digits)
    if k <= n <= 21:
        body = digits + ("0" * (n - k))
    elif 0 < n <= 21:
        body = digits[:n] + "." + digits[n:]
    elif -6 < n <= 0:
        body = "0." + ("0" * (-n)) + digits
    else:
        exp = n - 1
        exp_sign = "+" if exp > 0 else "-"
        mantissa = digits if k == 1 else (digits[0] + "." + digits[1:])
        body = mantissa + "e" + exp_sign + str(abs(exp))
    return sign + body


def format_canonical_string(s: str) -> str:
    out = [QT]
    for ch in s:
        cp = ord(ch)
        if ch == QT:
            out.append(BS + QT)
        elif ch == BS:
            out.append(BS + BS)
        elif cp == 0x08:
            out.append(BS + "b")
        elif cp == 0x09:
            out.append(BS + "t")
        elif cp == 0x0A:
            out.append(BS + "n")
        elif cp == 0x0C:
            out.append(BS + "f")
        elif cp == 0x0D:
            out.append(BS + "r")
        elif cp < 0x20:
            out.append(f"{BS}u{cp:04x}")
        else:
            out.append(ch)
    out.append(QT)
    return "".join(out)


def to_canonical_json(val) -> str:
    if val is JNULL:
        return "null"
    if isinstance(val, JBool):
        return "true" if val.val else "false"
    if isinstance(val, JNumber):
        return format_ecmascript_number(val.val)
    if isinstance(val, JString):
        return format_canonical_string(val.val)
    if isinstance(val, JArray):
        return "[" + ",".join(to_canonical_json(item) for item in val.items) + "]"
    if isinstance(val, JObject):
        sorted_items = sorted(
            val.members.items(), key=lambda kv: kv[0].encode("utf-16-be")
        )
        return (
            "{"
            + ",".join(
                format_canonical_string(k) + ":" + to_canonical_json(v)
                for k, v in sorted_items
            )
            + "}"
        )
    raise TypeError(f"unexpected AST node: {type(val)!r}")


def _is_json_integer_token(token: str) -> bool:
    if "." in token or "e" in token or "E" in token:
        return False
    if token == "-0" or len(token) > 20:
        return False
    ival = int(token)
    return -MAX_SAFE_INT <= ival <= MAX_SAFE_INT


def _parse_input_file_value(text: str, idx: int, depth: int):
    if depth > MAX_JSON_DEPTH:
        raise JsonReject("input file exceeds max depth")
    n = len(text)
    if idx >= n:
        raise JsonReject("unexpected EOF")
    ch = text[idx]
    if ch == QT:
        return _parse_json_string(text, idx)
    if ch == "{":
        idx = _skip_ws(text, idx + 1)
        if idx < n and text[idx] == "}":
            return {}, idx + 1
        members: dict[str, object] = {}
        dup = False
        while True:
            if idx >= n or text[idx] != QT:
                raise JsonReject("expected object key")
            key, idx = _parse_json_string(text, idx)
            if key in members:
                dup = True
            idx = _skip_ws(text, idx)
            if idx >= n or text[idx] != ":":
                raise JsonReject("expected colon")
            idx = _skip_ws(text, idx + 1)
            val, idx = _parse_input_file_value(text, idx, depth + 1)
            members[key] = val
            idx = _skip_ws(text, idx)
            if idx >= n:
                raise JsonReject("unterminated object")
            if text[idx] == "}":
                return (_BadObject() if dup else members), idx + 1
            if text[idx] != ",":
                raise JsonReject("expected comma or closing brace")
            idx = _skip_ws(text, idx + 1)
    if ch == "[":
        idx = _skip_ws(text, idx + 1)
        if idx < n and text[idx] == "]":
            return [], idx + 1
        items: list[object] = []
        while True:
            val, idx = _parse_input_file_value(text, idx, depth + 1)
            items.append(val)
            idx = _skip_ws(text, idx)
            if idx >= n:
                raise JsonReject("unterminated array")
            if text[idx] == "]":
                return items, idx + 1
            if text[idx] != ",":
                raise JsonReject("expected comma or closing bracket")
            idx = _skip_ws(text, idx + 1)
    if ch == "t" and text[idx : idx + 4] == "true":
        return True, idx + 4
    if ch == "f" and text[idx : idx + 5] == "false":
        return False, idx + 5
    if ch == "n" and text[idx : idx + 4] == "null":
        return None, idx + 4
    if ch == "-" or ch in ASCII_DIGITS:
        token, idx = _scan_number_token(text, idx)
        if _is_json_integer_token(token):
            return int(token), idx
        return _BadInt(), idx
    raise JsonReject("unexpected character in input file")


def load_compute_file(path: str) -> dict:
    with open(path, "rb") as f:
        raw = f.read()
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ValueError("input file is not valid UTF-8") from exc
    if text.startswith(CH_BOM):
        raise ValueError("input file has UTF-8 BOM")
    idx = _skip_ws(text, 0)
    doc, idx = _parse_input_file_value(text, idx, 1)
    idx = _skip_ws(text, idx)
    if idx != len(text):
        raise ValueError("trailing characters in input file")
    if not isinstance(doc, dict):
        raise ValueError("top-level JSON value must be an object without duplicate keys")
    return doc


def _decode_lowercase_hex(s: object) -> bytes:
    if type(s) is not str:
        raise InvalidInputError("hex data must be a string")
    if len(s) % 2 != 0:
        raise InvalidInputError("hex data must have even length")
    if not all(c in HEX_LOWER for c in s):
        raise InvalidInputError("hex data must be lowercase hex digits")
    return bytes.fromhex(s)


def _validate_directory_input(inp: object) -> list[dict]:
    if type(inp) is not dict or set(inp.keys()) != {"entries"}:
        raise InvalidInputError("directory operation input must have sole key 'entries'")
    entries = inp["entries"]
    if type(entries) is not list:
        raise InvalidInputError("'entries' must be an array")

    by_path: dict[str, dict] = {}
    parsed: list[dict] = []

    for entry in entries:
        if type(entry) is not dict:
            raise InvalidInputError("directory entry must be an object")
        if "kind" not in entry:
            raise InvalidInputError("entry missing 'kind'")
        kind = entry["kind"]
        if type(kind) is not str or kind not in ("file", "directory", "missing", "other"):
            raise InvalidInputError("invalid entry 'kind'")

        expected_keys = (
            {"path", "kind", "link", "data"}
            if kind == "file"
            else {"path", "kind", "link"}
        )
        if set(entry.keys()) != expected_keys:
            raise InvalidInputError("entry keys do not match kind")

        path = entry["path"]
        if type(path) is not str:
            raise InvalidInputError("entry 'path' must be a string")
        segments = path.split("/")
        for seg in segments:
            if seg == "" or seg in (".", ".."):
                raise InvalidInputError("invalid path segment")

        link = entry["link"]
        if type(link) is not bool:
            raise InvalidInputError("entry 'link' must be a boolean")
        if kind == "missing" and not link:
            raise InvalidInputError("'missing' entry must have link=true")

        file_bytes = b""
        if kind == "file":
            file_bytes = _decode_lowercase_hex(entry["data"])

        if path in by_path:
            raise InvalidInputError("duplicate entry path")

        item = {
            "path": path,
            "segments": segments,
            "kind": kind,
            "link": link,
            "bytes": file_bytes,
        }
        by_path[path] = item
        parsed.append(item)

    for item in parsed:
        path = item["path"]
        if "/" in path:
            parent_path = path.rsplit("/", 1)[0]
            parent = by_path.get(parent_path)
            if parent is None:
                raise InvalidInputError("missing parent directory entry")
            if parent["kind"] != "directory" or parent["link"]:
                raise InvalidInputError("parent entry must be a non-link directory")

    return parsed


def compute_file_set_hash(files: list[tuple[str, bytes]]) -> str:
    """Compute rule:hash.file-set over (path, raw_bytes) pairs."""
    encoded = [(path.encode("utf-8"), data) for path, data in files]
    encoded.sort(key=lambda pair: pair[0])
    outer = hashlib.sha256()
    for path_bytes, file_bytes in encoded:
        outer.update(struct.pack("<Q", len(path_bytes)))
        outer.update(path_bytes)
        outer.update(struct.pack("<Q", len(file_bytes)))
        outer.update(hashlib.sha256(file_bytes).digest())
    return outer.hexdigest()


def _is_identity_file_name(name: str) -> bool:
    if name in ("config.json", "model.safetensors.index.json"):
        return True
    return (not name.startswith(".")) and name.endswith(".safetensors")


def op_id_local_weights_hash(inp: object) -> dict:
    entries = _validate_directory_input(inp)
    has_config = False
    has_safetensors = False
    identity_files: list[tuple[str, bytes]] = []

    for item in entries:
        if len(item["segments"]) != 1:
            continue
        name = item["path"]
        if not _is_identity_file_name(name):
            continue
        if item["kind"] != "file":
            return {"outcome": "reject"}
        if name == "config.json":
            has_config = True
        if (not name.startswith(".")) and name.endswith(".safetensors"):
            has_safetensors = True
        identity_files.append((name, item["bytes"]))

    if not has_config or not has_safetensors:
        return {"outcome": "reject"}

    digest = compute_file_set_hash(identity_files)
    return {
        "outcome": "accept",
        "local_weights_hash": digest,
        "rev7": digest[:7],
    }


def _validate_tensors_input(tensors: object) -> list[dict]:
    if type(tensors) is not list:
        raise InvalidInputError("'tensors' must be an array")
    seen_names: set[str] = set()
    parsed: list[dict] = []

    for tensor in tensors:
        if type(tensor) is not dict or set(tensor.keys()) != {
            "name",
            "dtype",
            "shape",
            "data",
        }:
            raise InvalidInputError("invalid tensor object keys")
        name = tensor["name"]
        if type(name) is not str:
            raise InvalidInputError("tensor 'name' must be a string")
        if name in seen_names:
            raise InvalidInputError("duplicate tensor name")
        seen_names.add(name)

        dtype = tensor["dtype"]
        if type(dtype) is not str or dtype not in ("F32", "BF16"):
            raise InvalidInputError("tensor 'dtype' must be F32 or BF16")
        elem_bytes = 4 if dtype == "F32" else 2

        shape = tensor["shape"]
        if type(shape) is not list:
            raise InvalidInputError("tensor 'shape' must be an array")
        dims: list[int] = []
        for dim in shape:
            if type(dim) is not int or dim < 0 or dim > MAX_SAFE_INT:
                raise InvalidInputError("invalid tensor dimension")
            dims.append(dim)

        raw_data = _decode_lowercase_hex(tensor["data"])
        required_bytes = math.prod(dims) * elem_bytes
        if len(raw_data) != required_bytes:
            raise InvalidInputError("tensor 'data' byte length mismatch")

        parsed.append(
            {
                "name_bytes": name.encode("utf-8"),
                "dtype_bytes": dtype.encode("utf-8"),
                "dims": dims,
                "data": raw_data,
            }
        )
    return parsed


def compute_weights_hash(tensors: list[dict], canonical_json_bytes: bytes) -> str:
    sorted_tensors = sorted(tensors, key=lambda t: t["name_bytes"])
    h = hashlib.sha256()
    for t in sorted_tensors:
        name_b = t["name_bytes"]
        dtype_b = t["dtype_bytes"]
        dims = t["dims"]
        data_b = t["data"]
        h.update(struct.pack("<Q", len(name_b)))
        h.update(name_b)
        h.update(struct.pack("<Q", len(dtype_b)))
        h.update(dtype_b)
        h.update(struct.pack("<Q", len(dims)))
        for d in dims:
            h.update(struct.pack("<Q", d))
        h.update(struct.pack("<Q", len(data_b)))
        h.update(data_b)
    h.update(struct.pack("<Q", len(canonical_json_bytes)))
    h.update(canonical_json_bytes)
    return h.hexdigest()


def op_id_generator_hash(inp: object) -> dict:
    if type(inp) is not dict or set(inp.keys()) != {"text", "tensors"}:
        raise InvalidInputError("id.generator-hash expects keys 'text' and 'tensors'")
    text = inp["text"]
    if type(text) is not str:
        raise InvalidInputError("'text' must be a string")
    tensors = _validate_tensors_input(inp["tensors"])

    try:
        parsed_json = parse_hashed_json(text)
    except JsonReject:
        return {"outcome": "reject"}

    canonical_bytes = to_canonical_json(parsed_json).encode("utf-8")
    digest = compute_weights_hash(tensors, canonical_bytes)
    return {
        "outcome": "accept",
        "generator_hash": digest,
        "rev7": digest[:7],
    }


def _is_content_hash_excluded(item: dict) -> bool:
    path = item["path"]
    if path == "manifest.json" or path.startswith("manifest.json/"):
        return True
    return any(seg.startswith(".") for seg in item["segments"])


def op_output_content_hash(inp: object) -> dict:
    entries = _validate_directory_input(inp)
    content_files: list[tuple[str, bytes]] = []

    for item in entries:
        if _is_content_hash_excluded(item):
            continue
        kind = item["kind"]
        link = item["link"]
        if kind == "directory":
            if link:
                return {"outcome": "reject"}
            continue
        if kind == "file":
            content_files.append((item["path"], item["bytes"]))
            continue
        return {"outcome": "reject"}

    digest = compute_file_set_hash(content_files)
    return {
        "outcome": "accept",
        "content_hash": digest,
    }


def _validate_single_text_input(inp: object) -> str:
    if type(inp) is not dict or set(inp.keys()) != {"text"}:
        raise InvalidInputError("operation expects sole key 'text'")
    text = inp["text"]
    if type(text) is not str:
        raise InvalidInputError("'text' must be a string")
    return text


def op_provenance_config_hash(inp: object) -> dict:
    text = _validate_single_text_input(inp)
    try:
        parsed = parse_hashed_json(text)
    except JsonReject:
        return {"outcome": "reject"}
    if not isinstance(parsed, JObject):
        return {"outcome": "reject"}
    canonical_bytes = to_canonical_json(parsed).encode("utf-8")
    digest = hashlib.sha256(canonical_bytes).hexdigest()
    return {
        "outcome": "accept",
        "config_hash": digest,
    }


def op_comparability_tokenizer_hash(inp: object) -> dict:
    text = _validate_single_text_input(inp)
    try:
        parsed = parse_hashed_json(text)
    except JsonReject:
        return {"outcome": "reject"}
    if not isinstance(parsed, JObject):
        return {"outcome": "reject"}

    projected = JObject(
        {k: parsed.members.get(k, JNULL) for k in TOKENIZER_SECTION_KEYS}
    )
    canonical_bytes = to_canonical_json(projected).encode("utf-8")
    digest = hashlib.sha256(canonical_bytes).hexdigest()
    return {
        "outcome": "accept",
        "tokenizer_hash": digest,
    }


OPERATIONS = {
    "id.local-weights-hash": op_id_local_weights_hash,
    "id.generator-hash": op_id_generator_hash,
    "output.content-hash": op_output_content_hash,
    "provenance.config-hash": op_provenance_config_hash,
    "comparability.tokenizer-hash": op_comparability_tokenizer_hash,
}


def run_compute(file_path: str) -> list[dict]:
    doc = load_compute_file(file_path)
    if "op" not in doc or "inputs" not in doc:
        raise ValueError("compute file must contain 'op' and 'inputs'")
    allowed_top_keys = {"op", "inputs", "expected"}
    if not set(doc.keys()).issubset(allowed_top_keys):
        raise ValueError("unexpected top-level keys in compute file")
    op_name = doc["op"]
    if type(op_name) is not str or op_name not in OPERATIONS:
        raise ValueError(f"unsupported operation: {op_name!r}")
    inputs = doc["inputs"]
    if type(inputs) is not list:
        raise ValueError("'inputs' must be a JSON array")

    handler = OPERATIONS[op_name]
    results: list[dict] = []
    for inp in inputs:
        try:
            results.append(handler(inp))
        except InvalidInputError:
            results.append({"invalid_input": True})
    return results


def main(argv: list[str]) -> int:
    if len(argv) != 3 or argv[1] != "--compute":
        sys.stderr.write("Usage: python3 -I l4.py --compute FILE\n")
        return 2
    try:
        results = run_compute(argv[2])
    except Exception as exc:
        sys.stderr.write(f"Error: {exc}\n")
        return 1
    sys.stdout.write(json.dumps(results, ensure_ascii=True) + CH_LF)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
