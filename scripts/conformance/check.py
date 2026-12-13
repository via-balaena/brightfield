#!/usr/bin/env python3
"""Blind reference implementation of Appendix B formats specification."""

import fractions
import hashlib
import json
import math
import os
import re
import struct
import sys

BS = chr(0x5C)
DQ = chr(0x22)
BOM_UTF8 = bytes([0xEF, 0xBB, 0xBF])
JSON_WS = frozenset([chr(0x20), chr(0x09), chr(0x0A), chr(0x0D)])
HEX_LOWER = frozenset("0123456789abcdef")
HEX_ANY = frozenset("0123456789abcdefABCDEF")

SIMPLE_ESCAPES = {
    DQ: DQ,
    BS: BS,
    "/": "/",
    "b": chr(0x08),
    "f": chr(0x0C),
    "n": chr(0x0A),
    "r": chr(0x0D),
    "t": chr(0x09),
}

MAX_SAFE_INT = 9007199254740991  # 2^53 - 1
MAX_U32 = 4294967295  # 2^32 - 1

RULE_ID_RE = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*([.][a-z0-9]+(-[a-z0-9]+)*)+\Z")
ID_NAME_RE = re.compile(r"^[a-z0-9][a-z0-9.-]*\Z")
ID_ARCH_RE = re.compile(r"^[a-z][a-z0-9]*\Z")
SITE_STD_RE = re.compile(r"^([0-9]+)[.]([a-z][a-z0-9_]*)\Z")
SITE_RES_RE = re.compile(r"^[a-z0-9._-]+\Z")
JSON_INT_RE = re.compile(r"^(0|-?[1-9][0-9]*)\Z")

KNOWN_ARCHS = frozenset(["relu", "topk", "batchtopk", "jumprelu"])
KNOWN_OBJECTIVES = frozenset(["reconstruct", "diff", "crosscode", "transcode"])
KNOWN_HOOKS = frozenset(
    ["resid_pre", "attn_out", "mlp_in", "mlp_out", "resid_post", "synthetic"]
)
VALID_REASON_CODES = frozenset(
    [
        "json",
        "duplicate-key",
        "number",
        "depth",
        "shape",
        "duplicate-id",
        "op",
        "input",
    ]
)


# ---------------------------------------------------------------------------
# Custom RFC 8259 iterative JSON AST parser
# ---------------------------------------------------------------------------


class JsonParseError(Exception):
    pass


class JsonNode:
    __slots__ = ("depth",)

    def __init__(self, depth):
        self.depth = depth


class JsonNull(JsonNode):
    __slots__ = ()


class JsonBool(JsonNode):
    __slots__ = ("value",)

    def __init__(self, value, depth):
        super().__init__(depth)
        self.value = value


class JsonNumber(JsonNode):
    __slots__ = ("raw", "f64")

    def __init__(self, raw, f64, depth):
        super().__init__(depth)
        self.raw = raw
        self.f64 = f64


class JsonString(JsonNode):
    __slots__ = ("value", "has_unpaired_surrogate")

    def __init__(self, value, has_unpaired_surrogate, depth):
        super().__init__(depth)
        self.value = value
        self.has_unpaired_surrogate = has_unpaired_surrogate


class JsonArray(JsonNode):
    __slots__ = ("items",)

    def __init__(self, items, depth):
        super().__init__(depth)
        self.items = items


class JsonObject(JsonNode):
    __slots__ = ("members",)

    def __init__(self, members, depth):
        super().__init__(depth)
        # members: list of (JsonString_key, JsonNode_val)
        self.members = members


class NonSpecIntNumber:
    """Represents a valid JSON number that is not a §B.3 json.integer."""

    __slots__ = ("raw", "f64")

    def __init__(self, raw, f64):
        self.raw = raw
        self.f64 = f64


class InvalidSubtree:
    """Marks an input subtree in --compute that had duplicate keys or lone surrogates."""

    __slots__ = ()


def _scan_string(s, idx):
    """Scan a JSON string starting at opening quote s[idx] == DQ.
    Returns (decoded_str, has_unpaired_surrogate, next_idx).
    Raises JsonParseError on RFC 8259 syntax violation.
    """
    n = len(s)
    if idx >= n or s[idx] != DQ:
        raise JsonParseError("expected string")
    i = idx + 1
    out = []
    unpaired = False
    while i < n:
        ch = s[i]
        if ch == DQ:
            return "".join(out), unpaired, i + 1
        if ch == BS:
            if i + 1 >= n:
                raise JsonParseError("unterminated escape")
            esc = s[i + 1]
            if esc in SIMPLE_ESCAPES:
                out.append(SIMPLE_ESCAPES[esc])
                i += 2
            elif esc == "u":
                if i + 6 > n:
                    raise JsonParseError("incomplete unicode escape")
                hex4 = s[i + 2 : i + 6]
                if not all(c in HEX_ANY for c in hex4):
                    raise JsonParseError("invalid hex in unicode escape")
                code = int(hex4, 16)
                i += 6
                if 0xD800 <= code <= 0xDBFF:
                    # Check for immediately following low-surrogate escape
                    paired = False
                    if i + 6 <= n and s[i] == BS and s[i + 1] == "u":
                        hex4_lo = s[i + 2 : i + 6]
                        if all(c in HEX_ANY for c in hex4_lo):
                            code2 = int(hex4_lo, 16)
                            if 0xDC00 <= code2 <= 0xDFFF:
                                cp = 0x10000 + ((code - 0xD800) << 10) + (code2 - 0xDC00)
                                out.append(chr(cp))
                                i += 6
                                paired = True
                    if not paired:
                        unpaired = True
                        out.append(chr(code))
                elif 0xDC00 <= code <= 0xDFFF:
                    unpaired = True
                    out.append(chr(code))
                else:
                    out.append(chr(code))
            else:
                raise JsonParseError("invalid escape character")
        else:
            cp = ord(ch)
            if cp < 0x20:
                raise JsonParseError("unescaped control character")
            if 0xD800 <= cp <= 0xDFFF:
                unpaired = True
            out.append(ch)
            i += 1
    raise JsonParseError("unterminated string")


def _scan_number(s, idx):
    """Scan an RFC 8259 JSON number starting at s[idx].
    Returns (raw_str, f64_val, next_idx).
    """
    n = len(s)
    i = idx
    if i < n and s[i] == "-":
        i += 1
    if i >= n:
        raise JsonParseError("incomplete number")
    if s[i] == "0":
        i += 1
        if i < n and "0" <= s[i] <= "9":
            raise JsonParseError("leading zero in number")
    elif "1" <= s[i] <= "9":
        i += 1
        while i < n and "0" <= s[i] <= "9":
            i += 1
    else:
        raise JsonParseError("invalid integer part in number")

    if i < n and s[i] == ".":
        i += 1
        if i >= n or not ("0" <= s[i] <= "9"):
            raise JsonParseError("missing fraction digits")
        while i < n and "0" <= s[i] <= "9":
            i += 1

    if i < n and s[i] in ("e", "E"):
        i += 1
        if i < n and s[i] in ("+", "-"):
            i += 1
        if i >= n or not ("0" <= s[i] <= "9"):
            raise JsonParseError("missing exponent digits")
        while i < n and "0" <= s[i] <= "9":
            i += 1

    raw = s[idx:i]
    f64 = float(raw)
    return raw, f64, i


def parse_json_ast(s):
    """Parse string s strictly per RFC 8259 without recursion.
    Returns (root_ast_node, any_unpaired_surrogate).
    Raises JsonParseError if s is not syntactically valid RFC 8259 JSON.
    """
    n = len(s)
    i = 0
    any_unpaired = False
    stack = []  # frames: ['ARRAY', items_list, depth] or ['OBJECT', members_list, depth, pending_key]
    mode = "VALUE"
    current_val = None

    while True:
        if mode == "VALUE":
            while i < n and s[i] in JSON_WS:
                i += 1
            if i >= n:
                raise JsonParseError("unexpected end of input")
            depth = len(stack) + 1
            ch = s[i]
            if ch == "[":
                i += 1
                while i < n and s[i] in JSON_WS:
                    i += 1
                if i < n and s[i] == "]":
                    i += 1
                    current_val = JsonArray([], depth)
                    mode = "AFTER"
                else:
                    stack.append(["ARRAY", [], depth])
                    mode = "VALUE"
            elif ch == "{":
                i += 1
                while i < n and s[i] in JSON_WS:
                    i += 1
                if i < n and s[i] == "}":
                    i += 1
                    current_val = JsonObject([], depth)
                    mode = "AFTER"
                else:
                    stack.append(["OBJECT", [], depth, None])
                    mode = "KEY"
            elif ch == DQ:
                val, unp, i = _scan_string(s, i)
                if unp:
                    any_unpaired = True
                current_val = JsonString(val, unp, depth)
                mode = "AFTER"
            elif ch == "-" or ("0" <= ch <= "9"):
                raw, f64, i = _scan_number(s, i)
                current_val = JsonNumber(raw, f64, depth)
                mode = "AFTER"
            elif s.startswith("true", i):
                i += 4
                current_val = JsonBool(True, depth)
                mode = "AFTER"
            elif s.startswith("false", i):
                i += 5
                current_val = JsonBool(False, depth)
                mode = "AFTER"
            elif s.startswith("null", i):
                i += 4
                current_val = JsonNull(depth)
                mode = "AFTER"
            else:
                raise JsonParseError("unexpected character")

        elif mode == "KEY":
            while i < n and s[i] in JSON_WS:
                i += 1
            if i >= n or s[i] != DQ:
                raise JsonParseError("expected object member name")
            key_str, unp, i = _scan_string(s, i)
            if unp:
                any_unpaired = True
            key_node = JsonString(key_str, unp, len(stack) + 1)
            while i < n and s[i] in JSON_WS:
                i += 1
            if i >= n or s[i] != ":":
                raise JsonParseError("expected colon after object key")
            i += 1
            stack[-1][3] = key_node
            mode = "VALUE"

        elif mode == "AFTER":
            if not stack:
                while i < n and s[i] in JSON_WS:
                    i += 1
                if i != n:
                    raise JsonParseError("trailing characters after JSON value")
                return current_val, any_unpaired

            top = stack[-1]
            if top[0] == "ARRAY":
                top[1].append(current_val)
                while i < n and s[i] in JSON_WS:
                    i += 1
                if i >= n:
                    raise JsonParseError("unterminated array")
                if s[i] == ",":
                    i += 1
                    mode = "VALUE"
                elif s[i] == "]":
                    i += 1
                    stack.pop()
                    current_val = JsonArray(top[1], top[2])
                    mode = "AFTER"
                else:
                    raise JsonParseError("expected comma or closing bracket")
            else:
                top[1].append((top[3], current_val))
                top[3] = None
                while i < n and s[i] in JSON_WS:
                    i += 1
                if i >= n:
                    raise JsonParseError("unterminated object")
                if s[i] == ",":
                    i += 1
                    mode = "KEY"
                elif s[i] == "}":
                    i += 1
                    stack.pop()
                    current_val = JsonObject(top[1], top[2])
                    mode = "AFTER"
                else:
                    raise JsonParseError("expected comma or closing brace")


def is_json_integer_token(raw):
    if len(raw) > 17 or not JSON_INT_RE.match(raw):
        return False
    val = int(raw)
    return -MAX_SAFE_INT <= val <= MAX_SAFE_INT


def inspect_ast(root):
    """Iteratively inspect AST for duplicate keys, non-integer numbers, infinite f64, and max depth."""
    has_dup_key = False
    has_bad_number = False
    has_inf_f64 = False
    max_depth = 0

    work = [root]
    while work:
        node = work.pop()
        if node.depth > max_depth:
            max_depth = node.depth
        if isinstance(node, JsonObject):
            seen = set()
            for k_node, v_node in node.members:
                if k_node.value in seen:
                    has_dup_key = True
                else:
                    seen.add(k_node.value)
                work.append(v_node)
        elif isinstance(node, JsonArray):
            for item in node.items:
                work.append(item)
        elif isinstance(node, JsonNumber):
            if not is_json_integer_token(node.raw):
                has_bad_number = True
            if math.isinf(node.f64) or math.isnan(node.f64):
                has_inf_f64 = True

    return has_dup_key, has_bad_number, has_inf_f64, max_depth


def ast_to_python_strict(root):
    """Convert a validated vector-file AST (where all numbers are json.integer) to Python values."""
    # Iterative post-order conversion
    stack = [(root, False)]
    results = []
    while stack:
        node, visited = stack.pop()
        if isinstance(node, JsonNull):
            results.append(None)
        elif isinstance(node, JsonBool):
            results.append(node.value)
        elif isinstance(node, JsonString):
            results.append(node.value)
        elif isinstance(node, JsonNumber):
            results.append(int(node.raw))
        elif isinstance(node, JsonArray):
            if not visited:
                stack.append((node, True))
                for item in reversed(node.items):
                    stack.append((item, False))
            else:
                k = len(node.items)
                if k:
                    items = results[-k:]
                    del results[-k:]
                else:
                    items = []
                results.append(items)
        elif isinstance(node, JsonObject):
            if not visited:
                stack.append((node, True))
                for _, v_node in reversed(node.members):
                    stack.append((v_node, False))
            else:
                k = len(node.members)
                if k:
                    vals = results[-k:]
                    del results[-k:]
                else:
                    vals = []
                obj = {}
                for (k_node, _), val in zip(node.members, vals):
                    obj[k_node.value] = val
                results.append(obj)
    return results[0]


def ast_to_python_compute(root):
    """Convert an AST for --compute inputs, preserving non-spec numbers and flagging invalid subtrees."""
    stack = [(root, False)]
    results = []
    while stack:
        node, visited = stack.pop()
        if isinstance(node, JsonNull):
            results.append(None)
        elif isinstance(node, JsonBool):
            results.append(node.value)
        elif isinstance(node, JsonString):
            if node.has_unpaired_surrogate:
                results.append(InvalidSubtree())
            else:
                results.append(node.value)
        elif isinstance(node, JsonNumber):
            if is_json_integer_token(node.raw):
                results.append(int(node.raw))
            else:
                results.append(NonSpecIntNumber(node.raw, node.f64))
        elif isinstance(node, JsonArray):
            if not visited:
                stack.append((node, True))
                for item in reversed(node.items):
                    stack.append((item, False))
            else:
                k = len(node.items)
                if k:
                    items = results[-k:]
                    del results[-k:]
                else:
                    items = []
                results.append(items)
        elif isinstance(node, JsonObject):
            if not visited:
                stack.append((node, True))
                for _, v_node in reversed(node.members):
                    stack.append((v_node, False))
            else:
                k = len(node.members)
                if k:
                    vals = results[-k:]
                    del results[-k:]
                else:
                    vals = []
                obj = {}
                dup_or_surr = False
                for (k_node, _), val in zip(node.members, vals):
                    if k_node.has_unpaired_surrogate or k_node.value in obj:
                        dup_or_surr = True
                    obj[k_node.value] = val
                results.append(InvalidSubtree() if dup_or_surr else obj)
    return results[0]


# ---------------------------------------------------------------------------
# Canonical JSON (RFC 8785 / JCS) formatting
# ---------------------------------------------------------------------------


def format_f64_jcs(x):
    """Format a finite IEEE 754 binary64 float per RFC 8785 / ECMAScript Number::toString."""
    if math.isnan(x) or math.isinf(x):
        raise ValueError("non-finite float")
    if x == 0.0:
        return "0"
    if x < 0.0:
        return "-" + format_f64_jcs(-x)

    r = repr(x)
    if "e" in r or "E" in r:
        mant_s, exp_s = r.lower().split("e")
        exp10 = int(exp_s)
    else:
        mant_s, exp10 = r, 0

    if "." in mant_s:
        int_p, frac_p = mant_s.split(".")
        raw_digits = (int_p + frac_p).lstrip("0")
        p = exp10 - len(frac_p)
    else:
        raw_digits = mant_s.lstrip("0")
        p = exp10

    while len(raw_digits) > 1 and raw_digits.endswith("0"):
        raw_digits = raw_digits[:-1]
        p += 1

    k = len(raw_digits)
    s_int = int(raw_digits)

    # Verify ECMA-262 Note 2 tie-breaking (closest to exact x; ties broken to even s)
    exact_x = fractions.Fraction(x)
    ten_p = (
        fractions.Fraction(10) ** p
        if p >= 0
        else fractions.Fraction(1, 10 ** (-p))
    )
    best_s = s_int
    best_p = p
    best_dist = abs(best_s * ten_p - exact_x)

    for cand in (s_int - 1, s_int + 1):
        if cand <= 0:
            continue
        if float(f"{cand}e{p}") != x:
            continue
        c_str = str(cand)
        c_p = p
        while len(c_str) > 1 and c_str.endswith("0"):
            c_str = c_str[:-1]
            c_p += 1
        if len(c_str) > k:
            continue
        c_int = int(c_str)
        c_ten_p = (
            fractions.Fraction(10) ** c_p
            if c_p >= 0
            else fractions.Fraction(1, 10 ** (-c_p))
        )
        dist = abs(c_int * c_ten_p - exact_x)
        if len(c_str) < len(str(best_s)) or (
            len(c_str) == len(str(best_s))
            and (dist < best_dist or (dist == best_dist and c_int % 2 == 0 and best_s % 2 == 1))
        ):
            best_s = c_int
            best_p = c_p
            best_dist = dist

    digits = str(best_s)
    k = len(digits)
    n = best_p + k

    if k <= n <= 21:
        return digits + ("0" * (n - k))
    if 0 < n <= 21 and n < k:
        return digits[:n] + "." + digits[n:]
    if -6 < n <= 0:
        return "0." + ("0" * (-n)) + digits
    exp_val = n - 1
    sign_ch = "+" if exp_val > 0 else "-"
    exp_digits = str(abs(exp_val))
    if k == 1:
        return digits + "e" + sign_ch + exp_digits
    return digits[0] + "." + digits[1:] + "e" + sign_ch + exp_digits


def format_string_jcs(s):
    """Format a Unicode scalar string per RFC 8785 §3.2.2.2."""
    out = [DQ]
    for ch in s:
        cp = ord(ch)
        if ch == DQ:
            out.append(BS + DQ)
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
    out.append(DQ)
    return "".join(out)


def serialize_canonical_ast(root):
    """Serialize a validated AST (depth <= 32, no dup keys, no surrogates, no inf) to JCS."""
    if isinstance(root, JsonNull):
        return "null"
    if isinstance(root, JsonBool):
        return "true" if root.value else "false"
    if isinstance(root, JsonNumber):
        return format_f64_jcs(root.f64)
    if isinstance(root, JsonString):
        return format_string_jcs(root.value)
    if isinstance(root, JsonArray):
        return "[" + ",".join(serialize_canonical_ast(x) for x in root.items) + "]"
    if isinstance(root, JsonObject):
        sorted_members = sorted(
            root.members, key=lambda kv: kv[0].value.encode("utf-16-be")
        )
        inner = ",".join(
            format_string_jcs(k.value) + ":" + serialize_canonical_ast(v)
            for k, v in sorted_members
        )
        return "{" + inner + "}"
    raise TypeError("unknown AST node")


def check_and_serialize_canonical_py(val, depth=1):
    """Check rule:json.canonical on a Python/compute value and return canonical JSON string, or None."""
    if depth > 32 or isinstance(val, InvalidSubtree):
        return None
    if val is None:
        return "null"
    if type(val) is bool:
        return "true" if val else "false"
    if type(val) is int:
        return format_f64_jcs(float(val))
    if isinstance(val, NonSpecIntNumber):
        if math.isnan(val.f64) or math.isinf(val.f64):
            return None
        return format_f64_jcs(val.f64)
    if type(val) is str:
        if any(0xD800 <= ord(c) <= 0xDFFF for c in val):
            return None
        return format_string_jcs(val)
    if type(val) is list:
        parts = []
        for item in val:
            s = check_and_serialize_canonical_py(item, depth + 1)
            if s is None:
                return None
            parts.append(s)
        return "[" + ",".join(parts) + "]"
    if type(val) is dict:
        for k in val.keys():
            if type(k) is not str or any(0xD800 <= ord(c) <= 0xDFFF for c in k):
                return None
        sorted_items = sorted(val.items(), key=lambda kv: kv[0].encode("utf-16-be"))
        parts = []
        for k, v in sorted_items:
            sv = check_and_serialize_canonical_py(v, depth + 1)
            if sv is None:
                return None
            parts.append(format_string_jcs(k) + ":" + sv)
        return "{" + ",".join(parts) + "}"
    return None


# ---------------------------------------------------------------------------
# Common grammar and type helpers
# ---------------------------------------------------------------------------


def is_spec_int(v):
    return type(v) is int and -MAX_SAFE_INT <= v <= MAX_SAFE_INT


def is_bool(v):
    return type(v) is bool


def is_str(v):
    return type(v) is str


def is_dict(v):
    return type(v) is dict


def is_list(v):
    return type(v) is list


def _parse_uint_no_leading_zero(s, max_val):
    if not s or len(s) > 16:
        return None
    if s == "0":
        return 0
    if s[0] < "1" or s[0] > "9":
        return None
    if not all("0" <= c <= "9" for c in s):
        return None
    val = int(s)
    if val > max_val:
        return None
    return val


def parse_version_syntax(s):
    """Parse MAJOR.MINOR per rule:version.syntax. Returns (major, minor) or None."""
    if not is_str(s):
        return None
    parts = s.split(".")
    if len(parts) != 2:
        return None
    maj = _parse_uint_no_leading_zero(parts[0], MAX_U32)
    min_ = _parse_uint_no_leading_zero(parts[1], MAX_U32)
    if maj is None or min_ is None:
        return None
    return (maj, min_)


def parse_id_number(s):
    """Parse identifier number per rule:id.number. Returns int or None."""
    return _parse_uint_no_leading_zero(s, MAX_SAFE_INT)


def is_id_name(s):
    return is_str(s) and bool(ID_NAME_RE.match(s))


# ---------------------------------------------------------------------------
# The 13 Conformance Operations
# ---------------------------------------------------------------------------


def op_version_check(inp):
    if not is_dict(inp) or set(inp.keys()) != {"implemented", "file"}:
        return None
    impl = inp["implemented"]
    file_v = inp["file"]
    if not is_list(impl) or not is_str(file_v):
        return None
    impl_parsed = []
    for item in impl:
        pv = parse_version_syntax(item)
        if pv is None:
            return None
        impl_parsed.append(pv)

    pf = parse_version_syntax(file_v)
    if pf is None:
        return {"outcome": "reject", "reason": "malformed"}
    f_maj, f_min = pf
    if f_maj == 0:
        ok = (0, f_min) in impl_parsed
    else:
        ok = any(m == f_maj for m, _ in impl_parsed)
    if ok:
        return {"outcome": "accept"}
    return {"outcome": "reject", "reason": "unsupported"}


def op_json_canonicalize(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text"} or not is_str(inp["text"]):
        return None
    try:
        ast, any_unpaired = parse_json_ast(inp["text"])
    except JsonParseError:
        return {"outcome": "reject"}
    if any_unpaired:
        return {"outcome": "reject"}
    has_dup, _, has_inf, max_d = inspect_ast(ast)
    if has_dup or has_inf or max_d > 32:
        return {"outcome": "reject"}
    return {"outcome": "accept", "canonical": serialize_canonical_ast(ast)}


def op_json_format_number(inp):
    if not is_dict(inp) or set(inp.keys()) != {"bits"} or not is_str(inp["bits"]):
        return None
    bits = inp["bits"]
    if len(bits) not in (8, 16) or not all(c in HEX_LOWER for c in bits):
        return None
    raw = bytes.fromhex(bits)
    val = struct.unpack(">f", raw)[0] if len(bits) == 8 else struct.unpack(">d", raw)[0]
    if math.isnan(val) or math.isinf(val):
        return {"outcome": "reject"}
    return {"outcome": "accept", "canonical": format_f64_jcs(val)}


def op_json_read_integer(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text"} or not is_str(inp["text"]):
        return None
    text = inp["text"]
    if is_json_integer_token(text):
        return {"outcome": "accept", "value": int(text)}
    return {"outcome": "reject"}


def op_id_model_short(inp):
    if not is_dict(inp) or set(inp.keys()) != {"repo"} or not is_str(inp["repo"]):
        return None
    repo = inp["repo"]
    tail = repo.rsplit("/", 1)[-1]
    chars = []
    for ch in tail:
        if "A" <= ch <= "Z":
            chars.append(chr(ord(ch) + 32))
        elif ("a" <= ch <= "z") or ("0" <= ch <= "9") or ch in (".", "-"):
            chars.append(ch)
        else:
            chars.append("-")
    cand = "".join(chars)
    if is_id_name(cand):
        return {"outcome": "accept", "model_short": cand}
    return {"outcome": "reject"}


def op_id_rev7(inp):
    if not is_dict(inp) or set(inp.keys()) != {"revision"} or not is_str(inp["revision"]):
        return None
    rev = inp["revision"]
    if len(rev) in (40, 64) and all(c in HEX_LOWER for c in rev):
        return {"outcome": "accept", "rev7": rev[:7]}
    return {"outcome": "reject"}


def op_dict_weights_hash(inp):
    if not is_dict(inp) or set(inp.keys()) != {"encoder", "tensors"}:
        return None
    enc = inp["encoder"]
    tensors = inp["tensors"]
    if not is_dict(enc) or not is_list(tensors):
        return None
    enc_canon = check_and_serialize_canonical_py(enc, depth=1)
    if enc_canon is None:
        return None

    seen_names = set()
    parsed_tensors = []
    for t in tensors:
        if not is_dict(t) or set(t.keys()) != {"name", "dtype", "shape", "data"}:
            return None
        name = t["name"]
        dtype = t["dtype"]
        shape = t["shape"]
        data = t["data"]
        if not is_str(name) or name in seen_names:
            return None
        seen_names.add(name)
        if dtype not in ("F32", "BF16"):
            return None
        if not is_list(shape) or not all(is_spec_int(d) and 0 <= d <= MAX_SAFE_INT for d in shape):
            return None
        if not is_str(data) or not all(c in HEX_LOWER for c in data):
            return None
        elem_bytes = 4 if dtype == "F32" else 2
        expected_bytes = elem_bytes * math.prod(shape)
        if len(data) != 2 * expected_bytes:
            return None
        parsed_tensors.append((name.encode("utf-8"), dtype.encode("utf-8"), shape, bytes.fromhex(data)))

    parsed_tensors.sort(key=lambda item: item[0])
    h = hashlib.sha256()
    for name_b, dtype_b, shape, data_b in parsed_tensors:
        h.update(struct.pack("<Q", len(name_b)))
        h.update(name_b)
        h.update(struct.pack("<Q", len(dtype_b)))
        h.update(dtype_b)
        h.update(struct.pack("<Q", len(shape)))
        for dim in shape:
            h.update(struct.pack("<Q", dim))
        h.update(struct.pack("<Q", len(data_b)))
        h.update(data_b)

    enc_b = enc_canon.encode("utf-8")
    h.update(struct.pack("<Q", len(enc_b)))
    h.update(enc_b)
    digest = h.hexdigest()
    return {"outcome": "accept", "weights_hash": digest, "hash12": digest[:12]}


def op_id_parse_feature(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text"} or not is_str(inp["text"]):
        return None
    malformed = {"outcome": "reject", "reason": "malformed"}
    unsupported = {"outcome": "reject", "reason": "unsupported"}

    parts = inp["text"].split("/")
    if len(parts) != 3:
        return malformed
    models_str, site_str, dict_idx_str = parts

    # Model references (1 or 2)
    m_parts = models_str.split("~")
    if len(m_parts) not in (1, 2):
        return malformed
    models = []
    for mp in m_parts:
        at_parts = mp.split("@")
        if len(at_parts) != 2:
            return malformed
        m_short, rev7 = at_parts
        if not is_id_name(m_short):
            return malformed
        if len(rev7) != 7 or not all(c in HEX_LOWER for c in rev7):
            return malformed
        models.append({"model_short": m_short, "rev7": rev7})

    # Site
    m_site = SITE_STD_RE.match(site_str)
    if m_site:
        layer = parse_id_number(m_site.group(1))
        if layer is None:
            return malformed
        hook = m_site.group(2)
        if hook == "synthetic" and layer != 0:
            return malformed
        site_unsupported = hook not in KNOWN_HOOKS
    else:
        if not SITE_RES_RE.match(site_str):
            return malformed
        layer = None
        hook = None
        site_unsupported = True

    # Dictionary ID and optional :<index>
    if ":" in dict_idx_str:
        c_parts = dict_idx_str.split(":")
        if len(c_parts) != 2:
            return malformed
        dict_str, idx_str = c_parts
        has_index = True
    else:
        dict_str = dict_idx_str
        idx_str = None
        has_index = False

    d_parts = dict_str.split("-")
    if len(d_parts) != 4:
        return malformed
    arch_str, width_str, seed_part, hash12_str = d_parts

    if not ID_ARCH_RE.match(arch_str):
        return malformed
    arch_unsupported = arch_str not in KNOWN_ARCHS

    if width_str.endswith("k"):
        n_val = parse_id_number(width_str[:-1])
        if n_val is None or n_val < 1:
            return malformed
        width_val = n_val * 1024
        if width_val > MAX_SAFE_INT:
            return malformed
    else:
        width_val = parse_id_number(width_str)
        if width_val is None or width_val < 1 or (width_val % 1024 == 0):
            return malformed

    if not seed_part.startswith("s"):
        return malformed
    seed_val = parse_id_number(seed_part[1:])
    if seed_val is None:
        return malformed

    if len(hash12_str) != 12 or not all(c in HEX_LOWER for c in hash12_str):
        return malformed

    if has_index:
        index_val = parse_id_number(idx_str)
        if index_val is None or index_val >= width_val:
            return malformed
    else:
        index_val = None

    if site_unsupported or arch_unsupported:
        return unsupported

    return {
        "outcome": "accept",
        "models": models,
        "layer": layer,
        "hook": hook,
        "arch": arch_str,
        "width": width_val,
        "seed": seed_val,
        "hash12": hash12_str,
        "index": index_val,
    }


def op_id_parse_package_ref(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text"} or not is_str(inp["text"]):
        return None
    parts = inp["text"].split("@")
    if len(parts) != 2:
        return {"outcome": "reject"}
    pkg, ver = parts
    if is_id_name(pkg) and parse_version_syntax(ver) is not None:
        return {"outcome": "accept", "package": pkg, "version": ver}
    return {"outcome": "reject"}


def op_dict_check_tensors(inp):
    if not is_dict(inp) or set(inp.keys()) != {
        "arch",
        "objective",
        "width",
        "d_in",
        "d_out",
        "tensors",
    }:
        return None
    arch = inp["arch"]
    obj = inp["objective"]
    w = inp["width"]
    d_in = inp["d_in"]
    d_out = inp["d_out"]
    tensors = inp["tensors"]

    if not is_str(arch) or arch not in KNOWN_ARCHS or not is_str(obj) or obj not in KNOWN_OBJECTIVES:
        return None
    for dim in (w, d_in, d_out):
        if not is_spec_int(dim) or dim < 1:
            return None
    if not is_dict(tensors):
        return None
    for tname, tmeta in tensors.items():
        if not is_str(tname) or not is_dict(tmeta) or set(tmeta.keys()) != {"dtype", "shape"}:
            return None
        if not is_str(tmeta["dtype"]) or not is_list(tmeta["shape"]):
            return None
        if not all(is_spec_int(d) and 0 <= d <= MAX_SAFE_INT for d in tmeta["shape"]):
            return None

    if obj in ("reconstruct", "diff", "transcode"):
        exp = {
            "W_enc": [d_in, w],
            "b_enc": [w],
            "W_dec": [w, d_out],
            "b_dec": [d_out],
        }
    else:
        exp = {
            "W_enc": [2 * d_in, w],
            "b_enc": [w],
            "W_dec.A": [w, d_out],
            "W_dec.B": [w, d_out],
            "b_dec.A": [d_out],
            "b_dec.B": [d_out],
        }
    if arch == "jumprelu":
        exp["threshold"] = [w]
    elif arch == "batchtopk":
        exp["threshold"] = [1]

    if set(tensors.keys()) != set(exp.keys()):
        return {"outcome": "reject"}
    dtypes = {tmeta["dtype"] for tmeta in tensors.values()}
    if len(dtypes) != 1 or next(iter(dtypes)) not in ("F32", "BF16"):
        return {"outcome": "reject"}
    for k, shp in exp.items():
        if tensors[k]["shape"] != shp:
            return {"outcome": "reject"}
    return {"outcome": "accept"}


def op_dict_check_encoder(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text", "width"}:
        return None
    text = inp["text"]
    width = inp["width"]
    if not is_str(text) or not is_spec_int(width) or width < 1:
        return None

    malformed = {"outcome": "reject", "reason": "malformed"}
    unsupported = {"outcome": "reject", "reason": "unsupported"}

    try:
        ast, any_unpaired = parse_json_ast(text)
    except JsonParseError:
        return malformed
    if any_unpaired:
        return malformed
    has_dup, _, has_inf, max_d = inspect_ast(ast)
    if has_dup or has_inf or max_d > 32:
        return malformed
    if not isinstance(ast, JsonObject):
        return malformed

    members = {k.value: v for k, v in ast.members}
    if "arch" not in members or "subtract_b_dec" not in members:
        return malformed
    arch_node = members["arch"]
    sub_node = members["subtract_b_dec"]
    if not isinstance(arch_node, JsonString) or not ID_ARCH_RE.match(arch_node.value):
        return malformed
    arch_val = arch_node.value
    if arch_val == "topk" and "k" not in members:
        return malformed
    if not isinstance(sub_node, JsonBool):
        return malformed
    if "k" in members:
        k_node = members["k"]
        if not isinstance(k_node, JsonNumber) or not is_json_integer_token(k_node.raw):
            return malformed
        k_val = int(k_node.raw)
        if k_val < 1 or k_val > width:
            return malformed

    if arch_val not in KNOWN_ARCHS:
        return unsupported
    allowed = {"arch", "subtract_b_dec", "k"} if arch_val == "topk" else {"arch", "subtract_b_dec"}
    if not set(members.keys()).issubset(allowed):
        return unsupported

    return {"outcome": "accept", "canonical": serialize_canonical_ast(ast)}


def _is_int_64(v):
    return is_spec_int(v) and -64 <= v <= 64


def op_dict_encode(inp):
    if not is_dict(inp):
        return None
    base_keys = {"encoder", "W_enc", "b_enc", "b_dec", "x"}
    if not base_keys.issubset(inp.keys()):
        return None
    if not set(inp.keys()).issubset(base_keys | {"threshold"}):
        return None

    w_enc = inp["W_enc"]
    b_enc = inp["b_enc"]
    b_dec = inp["b_dec"]
    x = inp["x"]
    enc = inp["encoder"]

    if not is_list(w_enc) or not (1 <= len(w_enc) <= 16):
        return None
    d_in = len(w_enc)
    if not is_list(w_enc[0]) or not (1 <= len(w_enc[0]) <= 16):
        return None
    width = len(w_enc[0])
    for row in w_enc:
        if not is_list(row) or len(row) != width or not all(_is_int_64(v) for v in row):
            return None

    if not is_list(b_enc) or len(b_enc) != width or not all(_is_int_64(v) for v in b_enc):
        return None
    if not is_list(b_dec) or len(b_dec) != d_in or not all(_is_int_64(v) for v in b_dec):
        return None
    if not is_list(x) or len(x) != d_in or not all(_is_int_64(v) for v in x):
        return None

    # Validate encoder as an object accepted by dict.check-encoder for width
    if not is_dict(enc):
        return None
    if "arch" not in enc or not is_str(enc["arch"]) or enc["arch"] not in KNOWN_ARCHS:
        return None
    arch = enc["arch"]
    if "subtract_b_dec" not in enc or not is_bool(enc["subtract_b_dec"]):
        return None
    if arch == "topk":
        if set(enc.keys()) != {"arch", "subtract_b_dec", "k"}:
            return None
        if not is_spec_int(enc["k"]) or not (1 <= enc["k"] <= width):
            return None
    else:
        if set(enc.keys()) != {"arch", "subtract_b_dec"}:
            return None

    if arch == "jumprelu":
        if "threshold" not in inp:
            return None
        th = inp["threshold"]
        if not is_list(th) or len(th) != width or not all(_is_int_64(v) for v in th):
            return None
    elif arch == "batchtopk":
        if "threshold" not in inp:
            return None
        th = inp["threshold"]
        if not is_list(th) or len(th) != 1 or not all(_is_int_64(v) for v in th):
            return None
    else:
        if "threshold" in inp:
            return None

    x_eff = [x[i] - b_dec[i] for i in range(d_in)] if enc["subtract_b_dec"] else list(x)
    z = [sum(x_eff[i] * w_enc[i][j] for i in range(d_in)) + b_enc[j] for j in range(width)]

    if arch == "relu":
        acts = [max(zj, 0) for zj in z]
    elif arch == "topk":
        k = enc["k"]
        ranked = sorted(range(width), key=lambda j: (-z[j], j))
        kept = set(ranked[:k])
        acts = [max(z[j], 0) if j in kept else 0 for j in range(width)]
    elif arch == "jumprelu":
        th = inp["threshold"]
        acts = [z[j] if z[j] > th[j] else 0 for j in range(width)]
    else:  # batchtopk
        th0 = inp["threshold"][0]
        acts = [z[j] if z[j] > th0 else 0 for j in range(width)]

    return {"outcome": "accept", "activations": acts}


def op_synth_check(inp):
    if not is_dict(inp) or set(inp.keys()) != {"text", "tensors"}:
        return None
    text = inp["text"]
    tensors = inp["tensors"]
    if not is_str(text) or not is_dict(tensors):
        return None
    for tname, tmeta in tensors.items():
        if not is_str(tname) or not is_dict(tmeta) or set(tmeta.keys()) != {"dtype", "shape"}:
            return None
        if not is_str(tmeta["dtype"]) or not is_list(tmeta["shape"]):
            return None
        if not all(is_spec_int(d) and 0 <= d <= MAX_SAFE_INT for d in tmeta["shape"]):
            return None

    malformed = {"outcome": "reject", "reason": "malformed"}
    unsupported = {"outcome": "reject", "reason": "unsupported"}

    # Branch 1: malformed text / synth.config
    try:
        ast, any_unpaired = parse_json_ast(text)
    except JsonParseError:
        return malformed
    if any_unpaired:
        return malformed
    has_dup, _, has_inf, max_d = inspect_ast(ast)
    if has_dup or has_inf or max_d > 32:
        return malformed
    if not isinstance(ast, JsonObject):
        return malformed

    members = {k.value: v for k, v in ast.members}
    req_top = {
        "n_features",
        "d",
        "n_samples",
        "samples_per_document",
        "seed",
        "noise_std",
        "magnitude",
    }
    if not req_top.issubset(members.keys()):
        return malformed

    for k_pos in ("n_features", "d", "n_samples", "samples_per_document"):
        node = members[k_pos]
        if not isinstance(node, JsonNumber) or not is_json_integer_token(node.raw):
            return malformed
        if int(node.raw) < 1:
            return malformed

    n_features = int(members["n_features"].raw)
    d_val = int(members["d"].raw)

    seed_node = members["seed"]
    if (
        not isinstance(seed_node, JsonNumber)
        or not is_json_integer_token(seed_node.raw)
        or int(seed_node.raw) < 0
    ):
        return malformed

    noise_node = members["noise_std"]
    if not isinstance(noise_node, JsonNumber) or not (noise_node.f64 >= 0.0):
        return malformed

    mag_node = members["magnitude"]
    if not isinstance(mag_node, JsonObject):
        return malformed
    mag_members = {k.value: v for k, v in mag_node.members}
    if "kind" not in mag_members or not isinstance(mag_members["kind"], JsonString):
        return malformed

    kind_val = mag_members["kind"].value
    unsupported_mag = False
    if kind_val == "uniform":
        if "low" not in mag_members or "high" not in mag_members:
            return malformed
        low_n = mag_members["low"]
        high_n = mag_members["high"]
        if not isinstance(low_n, JsonNumber) or not isinstance(high_n, JsonNumber):
            return malformed
        if not (low_n.f64 <= high_n.f64):
            return malformed
        if set(mag_members.keys()) != {"kind", "low", "high"}:
            unsupported_mag = True
    elif kind_val == "exponential":
        if "mean" not in mag_members:
            return malformed
        mean_n = mag_members["mean"]
        if not isinstance(mean_n, JsonNumber) or not (mean_n.f64 > 0.0):
            return malformed
        if set(mag_members.keys()) != {"kind", "mean"}:
            unsupported_mag = True
    else:
        unsupported_mag = True

    # Branch 2: unsupported key or kind
    if set(members.keys()) != req_top or unsupported_mag:
        return unsupported

    # Branch 3: malformed tensors (rule:synth.tensors)
    if set(tensors.keys()) != {"E", "sparsity"}:
        return malformed
    if tensors["E"]["dtype"] != "F32" or tensors["E"]["shape"] != [n_features, d_val]:
        return malformed
    if tensors["sparsity"]["dtype"] != "F32" or tensors["sparsity"]["shape"] != [n_features]:
        return malformed

    # Branch 4: accept
    return {"outcome": "accept"}


OPERATIONS = {
    "version.check": op_version_check,
    "json.canonicalize": op_json_canonicalize,
    "json.format-number": op_json_format_number,
    "json.read-integer": op_json_read_integer,
    "id.model-short": op_id_model_short,
    "id.rev7": op_id_rev7,
    "dict.weights-hash": op_dict_weights_hash,
    "id.parse-feature": op_id_parse_feature,
    "id.parse-package-ref": op_id_parse_package_ref,
    "dict.check-tensors": op_dict_check_tensors,
    "dict.check-encoder": op_dict_check_encoder,
    "dict.encode": op_dict_encode,
    "synth.check": op_synth_check,
}


# ---------------------------------------------------------------------------
# L4's operations: l4.py, beside this file, from the L4 blind run
# (docs/blind-reference/l4/README.md), kept as its writer left it
# ---------------------------------------------------------------------------

import importlib.util  # noqa: E402


def _load_module(file_name, module_name):
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), file_name)
    spec = importlib.util.spec_from_file_location(module_name, path)
    module = importlib.util.module_from_spec(spec)
    write_bytecode = sys.dont_write_bytecode
    sys.dont_write_bytecode = True
    try:
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = write_bytecode
    return module


def _l4_operation(module, fn):
    """l4.py's operations raise InvalidInputError for invalid input; here they return None."""

    def run(inp):
        try:
            return fn(inp)
        except module.InvalidInputError:
            return None

    return run


_L4 = _load_module("l4.py", "brightfield_conformance_l4")
for _name, _fn in _L4.OPERATIONS.items():
    assert _name not in OPERATIONS, _name
    OPERATIONS[_name] = _l4_operation(_L4, _fn)


# ---------------------------------------------------------------------------
# L5's operations: l5.py, beside this file, from the L5 blind run
# (docs/blind-reference/l5/README.md), kept as its writer left it. Its
# id.parse-feature replaces op_id_parse_feature above, which reads the
# dictionary-ID grammar from before L5.
# ---------------------------------------------------------------------------


def _l5_operation(fn):
    """l5.py's operations return {"invalid_input": true} for invalid input; here they return None."""

    def run(inp):
        res = fn(inp)
        return None if res == {"invalid_input": True} else res

    return run


_L5 = _load_module("l5.py", "brightfield_conformance_l5")
for _name, _fn in _L5.OPERATIONS.items():
    assert _name not in OPERATIONS or _name == "id.parse-feature", _name
    OPERATIONS[_name] = _l5_operation(_fn)


# ---------------------------------------------------------------------------
# §B.13 Vector file validation and JSON exact value matching
# ---------------------------------------------------------------------------


def json_equal(a, b):
    """Exact JSON value equality (distinguishing bool from int)."""
    if type(a) is not type(b):
        return False
    if type(a) is dict:
        if len(a) != len(b) or set(a.keys()) != set(b.keys()):
            return False
        return all(json_equal(a[k], b[k]) for k in a)
    if type(a) is list:
        if len(a) != len(b):
            return False
        return all(json_equal(x, y) for x, y in zip(a, b))
    return a == b


def validate_and_load_vector_file(path):
    """Validate a §B.13 vector file.
    Returns (None, (op_fn, vectors_list)) if valid;
    or (reason_code, None) where reason_code is one of VALID_REASON_CODES.
    """
    with open(path, "rb") as f:
        raw_bytes = f.read()
    if raw_bytes.startswith(BOM_UTF8):
        return "json", None
    try:
        text = raw_bytes.decode("utf-8", errors="strict")
    except UnicodeDecodeError:
        return "json", None

    try:
        ast, any_unpaired = parse_json_ast(text)
    except JsonParseError:
        return "json", None
    if any_unpaired:
        return "json", None

    has_dup, has_bad_num, _, max_d = inspect_ast(ast)
    if has_dup:
        return "duplicate-key", None
    if has_bad_num:
        return "number", None
    if max_d > 32:
        return "depth", None

    root = ast_to_python_strict(ast)
    if not is_dict(root) or set(root.keys()) != {"op", "vectors"}:
        return "shape", None
    op_name = root["op"]
    vectors = root["vectors"]
    if not is_str(op_name) or not is_list(vectors) or len(vectors) == 0:
        return "shape", None

    allowed_vec_keys = {"id", "rules", "input", "expected", "note"}
    req_vec_keys = {"id", "rules", "input", "expected"}
    for vec in vectors:
        if not is_dict(vec):
            return "shape", None
        vkeys = set(vec.keys())
        if not req_vec_keys.issubset(vkeys) or not vkeys.issubset(allowed_vec_keys):
            return "shape", None
        if not is_str(vec["id"]):
            return "shape", None
        rules = vec["rules"]
        if not is_list(rules) or len(rules) == 0:
            return "shape", None
        for r in rules:
            if not is_str(r) or not RULE_ID_RE.match(r):
                return "shape", None
        if "note" in vec and not is_str(vec["note"]):
            return "shape", None

    seen_ids = set()
    for vec in vectors:
        vid = vec["id"]
        if vid in seen_ids:
            return "duplicate-id", None
        seen_ids.add(vid)

    if op_name not in OPERATIONS:
        return "op", None
    op_fn = OPERATIONS[op_name]

    computed = []
    for vec in vectors:
        res = op_fn(vec["input"])
        if res is None:
            return "input", None
        computed.append((vec, res))

    return None, computed


# ---------------------------------------------------------------------------
# CLI modes
# ---------------------------------------------------------------------------


def _write_line(s):
    sys.stdout.buffer.write((s + "\n").encode("utf-8"))


def _collect_json_files(dir_path):
    found = []
    for root, dirs, files in os.walk(dir_path):
        dirs.sort()
        for fn in sorted(files):
            if fn.endswith(".json"):
                found.append(os.path.join(root, fn))
    found.sort()
    return found


def run_valid_dir(dir_path):
    if not os.path.isdir(dir_path):
        _write_line(f"{dir_path}: not a directory")
        return 1
    ok = True
    for path in _collect_json_files(dir_path):
        reason, computed = validate_and_load_vector_file(path)
        if reason is not None:
            ok = False
            _write_line(f"{path}: invalid vector file ({reason})")
            continue
        for vec, res in computed:
            if not json_equal(res, vec["expected"]):
                ok = False
                vid_s = json.dumps(vec["id"], ensure_ascii=True)
                exp_s = json.dumps(vec["expected"], ensure_ascii=True)
                got_s = json.dumps(res, ensure_ascii=True)
                _write_line(f"{path} [{vid_s}]: expected {exp_s}, got {got_s}")
    return 0 if ok else 1


def run_invalid_dir(dir_path):
    if not os.path.isdir(dir_path):
        _write_line(f"{dir_path}: not a directory")
        return 1
    ok = True
    for path in _collect_json_files(dir_path):
        base = os.path.basename(path)
        exp_reason = base.split("--", 1)[0] if "--" in base else ""
        reason, _ = validate_and_load_vector_file(path)
        if reason is None:
            ok = False
            _write_line(f"{path}: expected rejection ({exp_reason}), but accepted")
        elif exp_reason not in VALID_REASON_CODES or reason != exp_reason:
            ok = False
            _write_line(f"{path}: expected {exp_reason}, got {reason}")
    return 0 if ok else 1


def run_compute_file(file_path):
    if not os.path.isfile(file_path):
        sys.stderr.write(f"{file_path}: not a file\n")
        return 1
    with open(file_path, "rb") as f:
        raw_bytes = f.read()
    if raw_bytes.startswith(BOM_UTF8):
        sys.stderr.write(f"{file_path}: unexpected UTF-8 BOM\n")
        return 1
    try:
        text = raw_bytes.decode("utf-8", errors="strict")
        ast, _ = parse_json_ast(text)
    except (UnicodeDecodeError, JsonParseError) as exc:
        sys.stderr.write(f"{file_path}: invalid JSON ({exc})\n")
        return 1

    data = ast_to_python_compute(ast)
    if not is_dict(data) or set(data.keys()) != {"op", "inputs"}:
        sys.stderr.write(f"{file_path}: expected object with keys 'op' and 'inputs'\n")
        return 1
    op_name = data["op"]
    inputs = data["inputs"]
    if not is_str(op_name) or op_name not in OPERATIONS or not is_list(inputs):
        sys.stderr.write(f"{file_path}: invalid 'op' or 'inputs'\n")
        return 1

    op_fn = OPERATIONS[op_name]
    out = []
    for item in inputs:
        if isinstance(item, InvalidSubtree):
            out.append({"invalid_input": True})
            continue
        res = op_fn(item)
        if res is None:
            out.append({"invalid_input": True})
        else:
            out.append(res)
    _write_line(json.dumps(out, ensure_ascii=False))
    return 0


def main(argv):
    if len(argv) == 2 and not argv[1].startswith("--"):
        return run_valid_dir(argv[1])
    if len(argv) == 3 and argv[1] == "--invalid":
        return run_invalid_dir(argv[2])
    if len(argv) == 3 and argv[1] == "--compute":
        return run_compute_file(argv[2])
    sys.stderr.write(
        "Usage:\n"
        "  python3 -I check.py DIR\n"
        "  python3 -I check.py --invalid DIR\n"
        "  python3 -I check.py --compute FILE\n"
    )
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
