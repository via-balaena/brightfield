import json
import sys

MAX_JSON_INT = 9007199254740991
MAX_VERSION_INT = 4294967295
CURRENT_HASH_SCHEME = 5

SUPPORTED_ARCHS = frozenset({"relu", "topk", "batchtopk", "jumprelu"})
SUPPORTED_HOOKS = frozenset({
    "resid_pre",
    "attn_out",
    "mlp_in",
    "mlp_out",
    "resid_post",
    "synthetic",
})
PLANTED_MODELS = frozenset({"a", "b", "sham"})

FORMAT_FEATURE_KEYS = frozenset({
    "models",
    "layer",
    "hook",
    "arch",
    "width",
    "seed",
    "hash_scheme",
    "hash12",
    "index",
})

_BAD_NUMBER = object()


def invalid_input():
    return {"invalid_input": True}


def is_json_int(v):
    return type(v) is int and -MAX_JSON_INT <= v <= MAX_JSON_INT


def is_ascii_lower(c):
    return "a" <= c <= "z"


def is_ascii_upper(c):
    return "A" <= c <= "Z"


def is_ascii_digit(c):
    return "0" <= c <= "9"


def is_lower_hex_char(c):
    return ("0" <= c <= "9") or ("a" <= c <= "f")


def is_lower_hex(s, length):
    return (
        type(s) is str
        and len(s) == length
        and all(is_lower_hex_char(c) for c in s)
    )


def is_name(s):
    if type(s) is not str or not s:
        return False
    first = s[0]
    if not (is_ascii_lower(first) or is_ascii_digit(first)):
        return False
    for c in s[1:]:
        if not (is_ascii_lower(c) or is_ascii_digit(c) or c == "." or c == "-"):
            return False
    return True


def parse_id_number(s):
    if type(s) is not str or not s:
        return None
    if not all(is_ascii_digit(c) for c in s):
        return None
    if len(s) > 1 and s[0] == "0":
        return None
    if len(s) > 16:
        return None
    val = int(s)
    if val > MAX_JSON_INT:
        return None
    return val


def is_version_string(s):
    if type(s) is not str:
        return False
    parts = s.split(".")
    if len(parts) != 2:
        return False
    for part in parts:
        if not part or not all(is_ascii_digit(c) for c in part):
            return False
        if len(part) > 1 and part[0] == "0":
            return False
        if len(part) > 10:
            return False
        if int(part) > MAX_VERSION_INT:
            return False
    return True


def is_package_ref(s):
    if type(s) is not str:
        return False
    parts = s.split("@")
    if len(parts) != 2:
        return False
    pkg, ver = parts
    return is_name(pkg) and is_version_string(ver)


def default_model_short_from_repo(repo):
    idx = repo.rfind("/")
    repo_name = repo[idx + 1:] if idx >= 0 else repo
    out = []
    for c in repo_name:
        if is_ascii_upper(c):
            out.append(chr(ord(c) + 32))
        elif is_ascii_lower(c) or is_ascii_digit(c) or c == "." or c == "-":
            out.append(c)
        else:
            out.append("-")
    candidate = "".join(out)
    return candidate if is_name(candidate) else None


def is_git_revision(s):
    return (
        type(s) is str
        and (len(s) == 40 or len(s) == 64)
        and all(is_lower_hex_char(c) for c in s)
    )


def format_width(width):
    if width > 0 and width % 1024 == 0:
        return f"{width // 1024}k"
    return str(width)


def parse_width(s):
    if not s:
        return None
    if s.endswith("k"):
        n = parse_id_number(s[:-1])
        if n is None or n < 1:
            return None
        w = n * 1024
        if w > MAX_JSON_INT:
            return None
        return w
    w = parse_id_number(s)
    if w is None or w < 1 or w % 1024 == 0:
        return None
    return w


def op_model_ref(inp):
    if type(inp) is not dict or "kind" not in inp:
        return invalid_input()
    kind = inp["kind"]

    if kind == "hub":
        if set(inp.keys()) != {"kind", "repo", "revision", "alias"}:
            return invalid_input()
        repo = inp["repo"]
        revision = inp["revision"]
        alias = inp["alias"]
        if type(repo) is not str or type(revision) is not str:
            return invalid_input()
        if alias is not None and type(alias) is not str:
            return invalid_input()
        if alias is not None:
            if not is_name(alias):
                return {"outcome": "reject"}
            model_short = alias
        else:
            model_short = default_model_short_from_repo(repo)
            if model_short is None:
                return {"outcome": "reject"}
        if not is_git_revision(revision):
            return {"outcome": "reject"}
        rev7 = revision[:7]
        return {
            "outcome": "accept",
            "model_ref": f"{model_short}@{rev7}",
            "model_short": model_short,
            "rev7": rev7,
            "model_repo": repo,
            "model_revision": revision,
        }

    if kind == "local":
        if set(inp.keys()) != {"kind", "name", "local_weights_hash"}:
            return invalid_input()
        name = inp["name"]
        lwh = inp["local_weights_hash"]
        if type(name) is not str or not is_lower_hex(lwh, 64):
            return invalid_input()
        if not is_name(name):
            return {"outcome": "reject"}
        rev7 = lwh[:7]
        return {
            "outcome": "accept",
            "model_ref": f"{name}@{rev7}",
            "model_short": name,
            "rev7": rev7,
            "model_repo": f"local:{name}",
            "model_revision": lwh,
        }

    if kind == "planted":
        if set(inp.keys()) != {"kind", "package", "case_id", "model", "local_weights_hash"}:
            return invalid_input()
        package = inp["package"]
        case_id = inp["case_id"]
        model = inp["model"]
        lwh = inp["local_weights_hash"]
        if (
            type(package) is not str
            or type(case_id) is not str
            or type(model) is not str
            or not is_lower_hex(lwh, 64)
        ):
            return invalid_input()
        if (
            not is_package_ref(package)
            or not is_name(case_id)
            or model not in PLANTED_MODELS
        ):
            return {"outcome": "reject"}
        model_short = f"{case_id}-{model}"
        rev7 = lwh[:7]
        return {
            "outcome": "accept",
            "model_ref": f"{model_short}@{rev7}",
            "model_short": model_short,
            "rev7": rev7,
            "model_repo": f"bench:{package}/{case_id}/{model}",
            "model_revision": lwh,
        }

    if kind == "synthetic":
        if set(inp.keys()) != {"kind", "package", "case_id", "generator_hash"}:
            return invalid_input()
        package = inp["package"]
        case_id = inp["case_id"]
        gh = inp["generator_hash"]
        if type(package) is not str or type(case_id) is not str or not is_lower_hex(gh, 64):
            return invalid_input()
        if not is_package_ref(package) or not is_name(case_id):
            return {"outcome": "reject"}
        rev7 = gh[:7]
        return {
            "outcome": "accept",
            "model_ref": f"{case_id}@{rev7}",
            "model_short": case_id,
            "rev7": rev7,
            "model_repo": f"bench:{package}/{case_id}",
            "model_revision": gh,
        }

    return invalid_input()


def op_dict_id(inp):
    if type(inp) is not dict or set(inp.keys()) != {"arch", "width", "seed", "weights_hash"}:
        return invalid_input()
    arch = inp["arch"]
    width = inp["width"]
    seed = inp["seed"]
    wh = inp["weights_hash"]
    if type(arch) is not str or arch not in SUPPORTED_ARCHS:
        return invalid_input()
    if not is_json_int(width) or width < 1:
        return invalid_input()
    if not is_json_int(seed) or seed < 0:
        return invalid_input()
    if not is_lower_hex(wh, 64):
        return invalid_input()
    width_str = format_width(width)
    hash12 = wh[:12]
    return {
        "outcome": "accept",
        "dict_id": f"{arch}-{width_str}-s{seed}-h{CURRENT_HASH_SCHEME}-{hash12}",
    }


def op_check_collisions(inp):
    if type(inp) is not dict or set(inp.keys()) != {"dictionaries"}:
        return invalid_input()
    dicts = inp["dictionaries"]
    if type(dicts) is not list:
        return invalid_input()
    for item in dicts:
        if type(item) is not dict or set(item.keys()) != {"dict_id", "weights_hash"}:
            return invalid_input()
        if type(item["dict_id"]) is not str or not is_lower_hex(item["weights_hash"], 64):
            return invalid_input()
    seen = {}
    for item in dicts:
        did = item["dict_id"]
        wh = item["weights_hash"]
        prev = seen.get(did)
        if prev is not None and prev != wh:
            return {"outcome": "reject"}
        seen[did] = wh
    return {"outcome": "accept"}


def parse_feature_str(text):
    segments = text.split("/")
    if len(segments) != 3:
        return {"outcome": "reject", "reason": "malformed"}
    models_seg, site_seg, tail_seg = segments

    model_strs = models_seg.split("~")
    if len(model_strs) not in (1, 2):
        return {"outcome": "reject", "reason": "malformed"}
    models = []
    for m_str in model_strs:
        m_parts = m_str.split("@")
        if len(m_parts) != 2:
            return {"outcome": "reject", "reason": "malformed"}
        m_short, m_rev7 = m_parts
        if not is_name(m_short) or not is_lower_hex(m_rev7, 7):
            return {"outcome": "reject", "reason": "malformed"}
        models.append({"model_short": m_short, "rev7": m_rev7})

    if not site_seg:
        return {"outcome": "reject", "reason": "malformed"}
    site_unsupported = False
    layer = None
    hook = None

    dot_idx = site_seg.find(".")
    is_layer_hook_form = False
    if dot_idx > 0:
        left = site_seg[:dot_idx]
        right = site_seg[dot_idx + 1:]
        if (
            all(is_ascii_digit(c) for c in left)
            and len(right) >= 1
            and is_ascii_lower(right[0])
            and all(is_ascii_lower(c) or is_ascii_digit(c) or c == "_" for c in right[1:])
        ):
            is_layer_hook_form = True

    if is_layer_hook_form:
        left = site_seg[:dot_idx]
        right = site_seg[dot_idx + 1:]
        layer = parse_id_number(left)
        if layer is None:
            return {"outcome": "reject", "reason": "malformed"}
        hook = right
        if hook == "synthetic":
            if layer != 0:
                return {"outcome": "reject", "reason": "malformed"}
        elif hook not in SUPPORTED_HOOKS:
            site_unsupported = True
    else:
        if all(
            is_ascii_lower(c) or is_ascii_digit(c) or c in (".", "_", "-")
            for c in site_seg
        ):
            site_unsupported = True
        else:
            return {"outcome": "reject", "reason": "malformed"}

    colon_parts = tail_seg.split(":")
    if len(colon_parts) == 1:
        dict_seg = colon_parts[0]
        index_str = None
    elif len(colon_parts) == 2:
        dict_seg, index_str = colon_parts
    else:
        return {"outcome": "reject", "reason": "malformed"}

    dict_parts = dict_seg.split("-")
    if len(dict_parts) != 5:
        return {"outcome": "reject", "reason": "malformed"}
    arch_str, width_str, seed_part, scheme_part, hash12_str = dict_parts

    if (
        not arch_str
        or not is_ascii_lower(arch_str[0])
        or not all(is_ascii_lower(c) or is_ascii_digit(c) for c in arch_str[1:])
    ):
        return {"outcome": "reject", "reason": "malformed"}
    arch_unsupported = arch_str not in SUPPORTED_ARCHS

    width = parse_width(width_str)
    if width is None:
        return {"outcome": "reject", "reason": "malformed"}

    if not seed_part.startswith("s"):
        return {"outcome": "reject", "reason": "malformed"}
    seed = parse_id_number(seed_part[1:])
    if seed is None:
        return {"outcome": "reject", "reason": "malformed"}

    if not scheme_part.startswith("h"):
        return {"outcome": "reject", "reason": "malformed"}
    hash_scheme = parse_id_number(scheme_part[1:])
    if hash_scheme is None:
        return {"outcome": "reject", "reason": "malformed"}

    if not is_lower_hex(hash12_str, 12):
        return {"outcome": "reject", "reason": "malformed"}

    if index_str is not None:
        index = parse_id_number(index_str)
        if index is None or index >= width:
            return {"outcome": "reject", "reason": "malformed"}
    else:
        index = None

    if site_unsupported or arch_unsupported:
        return {"outcome": "reject", "reason": "unsupported"}

    return {
        "outcome": "accept",
        "models": models,
        "layer": layer,
        "hook": hook,
        "arch": arch_str,
        "width": width,
        "seed": seed,
        "hash_scheme": hash_scheme,
        "hash12": hash12_str,
        "index": index,
    }


def op_parse_feature(inp):
    if type(inp) is not dict or set(inp.keys()) != {"text"}:
        return invalid_input()
    text = inp["text"]
    if type(text) is not str:
        return invalid_input()
    return parse_feature_str(text)


def op_format_feature(inp):
    if type(inp) is not dict or set(inp.keys()) != FORMAT_FEATURE_KEYS:
        return invalid_input()
    models = inp["models"]
    if type(models) is not list:
        return invalid_input()
    for m in models:
        if type(m) is not dict or set(m.keys()) != {"model_short", "rev7"}:
            return invalid_input()
        if type(m["model_short"]) is not str or type(m["rev7"]) is not str:
            return invalid_input()
    for str_key in ("hook", "arch", "hash12"):
        if type(inp[str_key]) is not str:
            return invalid_input()
    for int_key in ("layer", "width", "seed", "hash_scheme"):
        v = inp[int_key]
        if not is_json_int(v) or v < 0:
            return invalid_input()
    idx = inp["index"]
    if idx is not None and (not is_json_int(idx) or idx < 0):
        return invalid_input()

    models_text = "~".join(f"{m['model_short']}@{m['rev7']}" for m in models)
    width_text = format_width(inp["width"])
    dict_text = (
        f"{inp['arch']}-{width_text}-s{inp['seed']}-h{inp['hash_scheme']}-{inp['hash12']}"
    )
    text = f"{models_text}/{inp['layer']}.{inp['hook']}/{dict_text}"
    if idx is not None:
        text = f"{text}:{idx}"

    parsed = parse_feature_str(text)
    if parsed["outcome"] == "reject":
        return parsed
    expected_parts = {k: inp[k] for k in FORMAT_FEATURE_KEYS}
    actual_parts = {k: parsed[k] for k in FORMAT_FEATURE_KEYS}
    if actual_parts == expected_parts:
        return {"outcome": "accept", "text": text}
    return {"outcome": "reject", "reason": "malformed"}


def op_resolve_short(inp):
    if type(inp) is not dict or set(inp.keys()) != {"binding", "text"}:
        return invalid_input()
    binding = inp["binding"]
    text = inp["text"]
    if type(text) is not str:
        return invalid_input()
    if binding is not None:
        if type(binding) is not str:
            return invalid_input()
        parsed_binding = parse_feature_str(binding)
        if parsed_binding["outcome"] != "accept" or parsed_binding["index"] is not None:
            return invalid_input()
    else:
        parsed_binding = None

    if parsed_binding is None:
        return {"outcome": "reject"}
    if not text.startswith(":"):
        return {"outcome": "reject"}
    idx = parse_id_number(text[1:])
    if idx is None or idx >= parsed_binding["width"]:
        return {"outcome": "reject"}
    return {"outcome": "accept", "feature": f"{binding}:{idx}"}


OPERATIONS = {
    "id.model-ref": op_model_ref,
    "id.dict-id": op_dict_id,
    "id.check-collisions": op_check_collisions,
    "id.parse-feature": op_parse_feature,
    "id.format-feature": op_format_feature,
    "id.resolve-short": op_resolve_short,
}


def _has_surrogate(s):
    return any(0xD800 <= ord(c) <= 0xDFFF for c in s)


def _check_no_surrogates(root):
    stack = [root]
    while stack:
        val = stack.pop()
        if type(val) is str:
            if _has_surrogate(val):
                raise ValueError("Unpaired surrogate in JSON string")
        elif type(val) is list:
            stack.extend(val)
        elif type(val) is dict:
            for k, v in val.items():
                if _has_surrogate(k):
                    raise ValueError("Unpaired surrogate in JSON key")
                stack.append(v)


def _object_pairs_no_dups(pairs):
    obj = {}
    for k, v in pairs:
        if k in obj:
            raise ValueError(f"Duplicate JSON key: {k}")
        obj[k] = v
    return obj


def _parse_int_token(token):
    if token == "-0" or len(token) > 20:
        return _BAD_NUMBER
    val = int(token)
    if val < -MAX_JSON_INT or val > MAX_JSON_INT:
        return _BAD_NUMBER
    return val


def _parse_float_token(_token):
    return _BAD_NUMBER


def load_compute_file(path):
    with open(path, "rb") as f:
        raw = f.read()
    if raw.startswith(bytes([0xEF, 0xBB, 0xBF])):
        raise ValueError("UTF-8 byte-order mark is not allowed")
    text = raw.decode("utf-8")
    data = json.loads(
        text,
        object_pairs_hook=_object_pairs_no_dups,
        parse_int=_parse_int_token,
        parse_float=_parse_float_token,
    )
    _check_no_surrogates(data)
    return data


def main(argv):
    path = None
    if len(argv) == 3 and argv[1] == "--compute":
        path = argv[2]
    elif len(argv) == 2 and argv[1].startswith("--compute="):
        path = argv[1][len("--compute="):]
    else:
        sys.stderr.write("Usage: python3 -I l5.py --compute FILE" + chr(10))
        return 2

    try:
        doc = load_compute_file(path)
    except Exception as exc:
        sys.stderr.write(f"Invalid compute file: {exc}" + chr(10))
        return 1

    if (
        type(doc) is not dict
        or "op" not in doc
        or "inputs" not in doc
        or not (set(doc.keys()) <= {"op", "inputs", "expected"})
    ):
        sys.stderr.write("Compute file must be an object with keys 'op' and 'inputs'" + chr(10))
        return 1
    if "expected" in doc and type(doc["expected"]) is not list:
        sys.stderr.write("'expected' in compute file must be an array" + chr(10))
        return 1

    op_name = doc["op"]
    inputs = doc["inputs"]
    if type(op_name) is not str or op_name not in OPERATIONS or type(inputs) is not list:
        sys.stderr.write("Invalid 'op' or 'inputs' in compute file" + chr(10))
        return 1

    handler = OPERATIONS[op_name]
    results = [handler(item) for item in inputs]
    sys.stdout.write(json.dumps(results, ensure_ascii=True) + chr(10))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
