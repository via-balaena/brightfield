//! "Must not match" checks (docs/plan-spec-fixes.md, L4) for the readings of v0.14's hash rules
//! that the review's scripts computed (`weights_hash.py`, `tokenizer_hash.py` and `local_hash.py`
//! in the review's `scripts/formats/`, outside this repository). Each reading is implemented here
//! and first checked against the values those scripts printed, so it is the review's reading, not
//! a reconstruction of it. Then each test shows what separates it from the rule: a vector it gives
//! another result on, or, for encoders with other keys, that rule `json.hashed-object` refuses
//! them. A reading that the rule now agrees with is named where it is skipped.
//!
//! The scripts' SHA-256: `weights_hash.py` 797a4372…, `tokenizer_hash.py` e022e57b…,
//! `local_hash.py` 4efd96c3….

use std::fs;
use std::path::Path;

use brightfield_formats::dict::{self, HashedTensor};
use brightfield_formats::json as bf_json;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn vector(rel: &str, id: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../formats/testdata")
        .join(rel);
    let doc: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    doc["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["id"] == id)
        .unwrap_or_else(|| panic!("{rel} has no vector {id}"))
        .clone()
}

fn sha_hex(b: &[u8]) -> String {
    dict::hex(&Sha256::digest(b))
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn u64le(n: usize) -> [u8; 8] {
    (n as u64).to_le_bytes()
}

// ---------------------------------------------------------------- Python's json.dumps

/// Python's `repr` of a float, as `json.dumps` writes it.
fn py_float(x: f64) -> String {
    let sci = format!("{x:e}");
    let (mantissa, exp) = sci.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    if (-4..16).contains(&exp) {
        let fixed = format!("{x}");
        if fixed.contains('.') {
            fixed
        } else {
            format!("{fixed}.0")
        }
    } else {
        format!(
            "{mantissa}e{}{:02}",
            if exp < 0 { '-' } else { '+' },
            exp.abs()
        )
    }
}

fn py_string(s: &str, ensure_ascii: bool) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (ensure_ascii && (c as u32) > 0x7e) => {
                let mut units = [0u16; 2];
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{u:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=…)`.
fn py_dumps(v: &Value, ensure_ascii: bool) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) if n.is_f64() => py_float(n.as_f64().unwrap()),
        Value::Number(n) => n.to_string(),
        Value::String(s) => py_string(s, ensure_ascii),
        Value::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(|x| py_dumps(x, ensure_ascii))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort_by(|a, b| a.chars().cmp(b.chars()));
            let members: Vec<String> = keys
                .iter()
                .map(|k| {
                    format!(
                        "{}:{}",
                        py_string(k, ensure_ascii),
                        py_dumps(&o[*k], ensure_ascii)
                    )
                })
                .collect();
            format!("{{{}}}", members.join(","))
        }
    }
}

fn jcs(v: &Value) -> String {
    bf_json::canonicalize(&v.to_string()).unwrap()
}

// ---------------------------------------------------------------- weights_hash.py

fn f32s(xs: &[f32]) -> Vec<u8> {
    xs.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// The tensor part of v0.14's weights hash, which the review found fully determined.
fn tensor_part(tensors: &[(&str, &str, Vec<u64>, Vec<u8>)]) -> Vec<u8> {
    let mut sorted: Vec<_> = tensors.iter().collect();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut out = Vec::new();
    for (name, dtype, shape, data) in sorted {
        out.extend(u64le(name.len()));
        out.extend(name.as_bytes());
        out.extend(u64le(dtype.len()));
        out.extend(dtype.as_bytes());
        out.extend(u64le(shape.len()));
        for d in shape {
            out.extend(d.to_le_bytes());
        }
        out.extend(u64le(data.len()));
        out.extend(data);
    }
    out
}

fn tail(b: &[u8]) -> Vec<u8> {
    let mut out = u64le(b.len()).to_vec();
    out.extend(b);
    out
}

fn h12(parts: &[&[u8]]) -> String {
    sha_hex(&parts.concat())[..12].to_owned()
}

/// The ways `weights_hash.py` read v0.14's JSON tail, given the tensor part, the JSON values
/// and a serializer: one object, an array, two length-prefixed blobs, one prefix over both.
fn wrappings(
    tp: &[u8],
    named: &[(&str, &Value)],
    ser: &dyn Fn(&Value) -> String,
) -> Vec<(String, String)> {
    let object = Value::Object(
        named
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).clone()))
            .collect(),
    );
    let array = Value::Array(named.iter().map(|(_, v)| (*v).clone()).collect());
    let blobs: Vec<u8> = named
        .iter()
        .flat_map(|(_, v)| tail(ser(v).as_bytes()))
        .collect();
    let joined: String = named.iter().map(|(_, v)| ser(v)).collect();
    vec![
        (
            "one object".into(),
            h12(&[tp, &tail(ser(&object).as_bytes())]),
        ),
        ("array".into(), h12(&[tp, &tail(ser(&array).as_bytes())])),
        ("length-prefixed blobs".into(), h12(&[tp, &blobs])),
        (
            "one prefix over the concatenation".into(),
            h12(&[tp, &tail(joined.as_bytes())]),
        ),
    ]
}

#[test]
fn weights_hash_readings_reproduce_the_review_and_fail_the_vectors() {
    // The review's fixture: a BatchTopK dictionary with v0.14's encoder and normalization.
    let review_tensors = vec![
        ("W_enc", "F32", vec![2, 2], f32s(&[1.0, 0.0, 0.0, 1.0])),
        ("b_enc", "F32", vec![2], f32s(&[0.0, 0.0])),
        ("W_dec", "F32", vec![2, 2], f32s(&[1.0, 0.0, 0.0, 1.0])),
        ("b_dec", "F32", vec![2], f32s(&[0.0, 0.0])),
    ];
    let tp = tensor_part(&review_tensors);
    let encoder = json!({"activation": "batchtopk", "k_train": 32, "inference_threshold": 1.0, "note": "\u{3bc}-scaled"});
    let norm = json!({"method": "fixed_norm", "scale": 2.5e-07});
    let named = [("encoder", &encoder), ("input_normalization", &norm)];
    let py = |v: &Value| py_dumps(v, true);
    let got: Vec<String> = wrappings(&tp, &named, &py)
        .into_iter()
        .map(|(_, h)| h)
        .collect();
    assert_eq!(
        got,
        [
            "a7852db39d7e",
            "829d54835601",
            "69ef96ff7755",
            "9bfbd2832502"
        ]
    );
    let object = json!({"encoder": encoder, "input_normalization": norm});
    assert_eq!(
        h12(&[&tp, &tail(py_dumps(&object, false).as_bytes())]),
        "26db3c25ee99"
    );
    assert_eq!(h12(&[&tp, &tail(jcs(&object).as_bytes())]), "30416633bbd0");

    // Against L3's rule (one `encoder`, canonical, length-prefixed), on the vectors.
    let relu = vector("dict/weights-hash.json", "relu");
    let enc = relu["input"]["encoder"].clone();
    let owned: Vec<(String, String, Vec<u64>, Vec<u8>)> = relu["input"]["tensors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_owned(),
                t["dtype"].as_str().unwrap().to_owned(),
                t["shape"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| d.as_u64().unwrap())
                    .collect(),
                hex_bytes(t["data"].as_str().unwrap()),
            )
        })
        .collect();
    let borrowed: Vec<(&str, &str, Vec<u64>, Vec<u8>)> = owned
        .iter()
        .map(|(n, d, s, b)| (n.as_str(), d.as_str(), s.clone(), b.clone()))
        .collect();
    let tp = tensor_part(&borrowed);
    let expected = relu["expected"]["hash12"].as_str().unwrap();
    let jcs_ser = |v: &Value| jcs(v);
    // With one JSON value, an object or an array around it are readings of their own; the two
    // concatenation readings both come down to L3's rule here.
    for (reading, h) in wrappings(&tp, &[("encoder", &enc)], &jcs_ser)
        .into_iter()
        .take(2)
    {
        assert_ne!(
            h, expected,
            "weights hash, reading {reading:?}, vector relu"
        );
    }
    let unprefixed = h12(&[&tp, jcs(&enc).as_bytes()]);
    assert_ne!(
        unprefixed, expected,
        "weights hash, JSON without its length, vector relu"
    );
    // Python's serializer: escapes, and keys in code-point order.
    let esc = vector("dict/weights-hash.json", "encoder-keys-needing-escapes");
    let expected = esc["expected"]["hash12"].as_str().unwrap();
    let tensors: Vec<(String, String, Vec<u64>, Vec<u8>)> = esc["input"]["tensors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_owned(),
                t["dtype"].as_str().unwrap().to_owned(),
                t["shape"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|d| d.as_u64().unwrap())
                    .collect(),
                hex_bytes(t["data"].as_str().unwrap()),
            )
        })
        .collect();
    let hashed: Vec<HashedTensor<'_>> = tensors
        .iter()
        .map(|(name, dtype, shape, data)| HashedTensor {
            name,
            dtype,
            shape,
            data,
        })
        .collect();
    for ensure_ascii in [true, false] {
        let text = py_dumps(&esc["input"]["encoder"], ensure_ascii);
        let h = dict::hex(&dict::weights_hash(&hashed, &text));
        assert_ne!(
            &h[..12],
            expected,
            "weights hash, Python json.dumps ensure_ascii={ensure_ascii}"
        );
    }
}

// ---------------------------------------------------------------- tokenizer_hash.py

const SECTIONS_V014: [&str; 4] = ["model", "normalizer", "pre_tokenizer", "added_tokens"];
const SECTIONS: [&str; 5] = [
    "model",
    "normalizer",
    "pre_tokenizer",
    "added_tokens",
    "post_processor",
];

/// The eight readings `tokenizer_hash.py` computed, over `sections`: one object, an array in
/// listed order, the concatenation, and the concatenation without null sections, each escaped
/// and raw.
#[test]
fn encoder_key_readings_reproduce_the_review_and_are_refused() {
    // `weights_hash.py`'s part (3): v0.14 didn't name the encoder's keys. L3 did, so these
    // encoders are refused before any hash.
    let tensors = vec![
        ("W_enc", "F32", vec![2, 2], f32s(&[1.0, 0.0, 0.0, 1.0])),
        ("b_enc", "F32", vec![2], f32s(&[0.0, 0.0])),
        ("W_dec", "F32", vec![2, 2], f32s(&[1.0, 0.0, 0.0, 1.0])),
        ("b_dec", "F32", vec![2], f32s(&[0.0, 0.0])),
    ];
    let tp = tensor_part(&tensors);
    let encoders = [
        json!({"activation": "topk", "k": 32}),
        json!({"activation_function": "topk", "k": 32}),
        json!({"type": "topk", "k": 32}),
    ];
    let got: Vec<String> = encoders
        .iter()
        .map(|e| {
            let tail_json = py_dumps(&json!({"encoder": e, "input_normalization": null}), true);
            h12(&[&tp, &tail(tail_json.as_bytes())])
        })
        .collect();
    assert_eq!(got, ["e3e4eab29318", "0e57aa3d05dd", "436f3139dad3"]);
    for e in &encoders {
        assert!(
            dict::parse_encoder(&e.to_string(), 32).is_err(),
            "encoder {e} is refused"
        );
    }
}

fn tokenizer_readings(tok: &Value, sections: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for ensure_ascii in [true, false] {
        let ser = |v: &Value| py_dumps(v, ensure_ascii);
        let section = |k: &str| tok.get(k).cloned().unwrap_or(Value::Null);
        let object = Value::Object(
            sections
                .iter()
                .map(|k| ((*k).to_owned(), section(k)))
                .collect(),
        );
        let array = Value::Array(sections.iter().map(|k| section(k)).collect());
        let concat: String = sections.iter().map(|k| ser(&section(k))).collect();
        let skipped: String = sections
            .iter()
            .filter(|k| !section(k).is_null())
            .map(|k| ser(&section(k)))
            .collect();
        let tag = if ensure_ascii { "escaped" } else { "raw UTF-8" };
        out.push((
            format!("one object, {tag}"),
            sha_hex(ser(&object).as_bytes()),
        ));
        out.push((format!("array, {tag}"), sha_hex(ser(&array).as_bytes())));
        out.push((format!("concatenation, {tag}"), sha_hex(concat.as_bytes())));
        out.push((
            format!("concatenation without nulls, {tag}"),
            sha_hex(skipped.as_bytes()),
        ));
    }
    out
}

#[test]
fn tokenizer_hash_readings_reproduce_the_review_and_fail_the_vector() {
    let v = vector("comparability/tokenizer-hash.json", "review-fixture");
    let tok: Value = serde_json::from_str(v["input"]["text"].as_str().unwrap()).unwrap();
    let review: Vec<String> = tokenizer_readings(&tok, &SECTIONS_V014)
        .into_iter()
        .map(|(_, h)| h[..16].to_owned())
        .collect();
    assert_eq!(
        review,
        [
            "8a7d25147cc845ec",
            "d9f055dc1eae1bc8",
            "639fa73bbe2d1c41",
            "27f2549efe57c5f9",
            "305f494d0ea340a0",
            "dc268ec4b3675c60",
            "81c4ac2099a9a65b",
            "50dfeb2b3a06d0bb",
        ]
    );
    let expected = v["expected"]["tokenizer_hash"].as_str().unwrap();
    let mut readings = tokenizer_readings(&tok, &SECTIONS_V014);
    readings.extend(
        tokenizer_readings(&tok, &SECTIONS)
            .into_iter()
            .map(|(r, h)| (format!("{r}, five sections"), h)),
    );
    let four = Value::Object(
        SECTIONS_V014
            .iter()
            .map(|k| ((*k).to_owned(), tok.get(*k).cloned().unwrap_or(Value::Null)))
            .collect(),
    );
    readings.push((
        "canonical JSON of four sections".into(),
        sha_hex(jcs(&four).as_bytes()),
    ));
    assert_eq!(readings.len(), 17);
    for (reading, h) in readings {
        assert_ne!(
            h, expected,
            "tokenizer hash, reading {reading:?}, vector review-fixture"
        );
    }
}

// ---------------------------------------------------------------- local_hash.py

/// v0.14's local weights hash: one SHA-256 over each file's path length, path, byte length and
/// bytes, in order of the paths' UTF-8 bytes.
fn v014_stream(files: &[(&str, &[u8])]) -> String {
    let mut sorted = files.to_vec();
    sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut h = Sha256::new();
    for (p, data) in sorted {
        h.update(u64le(p.len()));
        h.update(p.as_bytes());
        h.update(u64le(data.len()));
        h.update(data);
    }
    dict::hex(&h.finalize())
}

/// The file-set hash with variations: the digest as hex, the path's length in characters, and
/// the sort order.
fn file_set_variant(
    files: &[(String, Vec<u8>)],
    hex_digest: bool,
    len_in_chars: bool,
    order: fn(&str, &str) -> std::cmp::Ordering,
) -> String {
    let mut sorted: Vec<&(String, Vec<u8>)> = files.iter().collect();
    sorted.sort_by(|a, b| order(&a.0, &b.0));
    let mut h = Sha256::new();
    for (p, data) in sorted {
        let len = if len_in_chars {
            p.chars().count()
        } else {
            p.len()
        };
        h.update(u64le(len));
        h.update(p.as_bytes());
        h.update(u64le(data.len()));
        let digest = Sha256::digest(data);
        if hex_digest {
            h.update(dict::hex(&digest).as_bytes());
        } else {
            h.update(digest);
        }
    }
    dict::hex(&h.finalize())
}

fn by_bytes(a: &str, b: &str) -> std::cmp::Ordering {
    a.as_bytes().cmp(b.as_bytes())
}

/// The files of a directory vector, and the identity files under L4's rule.
fn files_of(v: &Value) -> Vec<(String, Vec<u8>, bool)> {
    v["input"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "file")
        .map(|e| {
            (
                e["path"].as_str().unwrap().to_owned(),
                hex_bytes(e["data"].as_str().unwrap()),
                e["link"].as_bool().unwrap(),
            )
        })
        .collect()
}

fn identity(path: &str) -> bool {
    !path.contains('/')
        && (path == "config.json"
            || path == "model.safetensors.index.json"
            || (path.ends_with(".safetensors") && !path.starts_with('.')))
}

#[test]
fn local_hash_readings_reproduce_the_review_and_fail_the_vectors() {
    let v = vector("id/local-weights-hash.json", "review-fixture");
    let expected = v["expected"]["local_weights_hash"].as_str().unwrap();
    let all = files_of(&v);
    let weights_ext = [".safetensors", ".bin", ".pth", ".pt", ".gguf"];
    let base = |p: &str| p.rsplit('/').next().unwrap().to_owned();
    let is_weight = |p: &str| weights_ext.iter().any(|x| base(p).ends_with(x));
    let index_a = |p: &str| {
        weights_ext
            .iter()
            .any(|x| base(p).ends_with(&format!("{x}.index.json")))
    };
    let pick = |f: &dyn Fn(&str) -> bool| -> Vec<(&str, &[u8])> {
        all.iter()
            .filter(|(p, _, _)| f(p))
            .map(|(p, d, _)| (p.as_str(), d.as_slice()))
            .collect()
    };
    let top = |p: &str| !p.contains('/');
    let readings = [
        (
            "top-level weights, no index",
            v014_stream(&pick(&|p| top(p) && is_weight(p))),
        ),
        (
            "top-level weights and their index",
            v014_stream(&pick(&|p| top(p) && (is_weight(p) || index_a(p)))),
        ),
        (
            "recursive weights and index",
            v014_stream(&pick(&|p| is_weight(p) || index_a(p))),
        ),
    ];
    let rev7: Vec<&str> = readings.iter().map(|(_, h)| &h[..7]).collect();
    assert_eq!(
        rev7,
        ["e0526d0", "3feffe6", "9dbff1f"],
        "local_hash.py's printed rev7s"
    );
    for (reading, h) in &readings {
        assert_ne!(
            h, expected,
            "local weights hash, reading {reading:?}, vector review-fixture"
        );
    }
    // L4's file set with v0.14's single stream, and with each digest written as hex.
    let ident: Vec<(String, Vec<u8>)> = all
        .iter()
        .filter(|(p, _, _)| identity(p))
        .map(|(p, d, _)| (p.clone(), d.clone()))
        .collect();
    let as_slices: Vec<(&str, &[u8])> = ident
        .iter()
        .map(|(p, d)| (p.as_str(), d.as_slice()))
        .collect();
    assert_ne!(
        v014_stream(&as_slices),
        expected,
        "L4's files, v0.14's single stream"
    );
    assert_ne!(
        file_set_variant(&ident, true, false, by_bytes),
        expected,
        "digests as hex"
    );
    assert_eq!(
        file_set_variant(&ident, false, false, by_bytes),
        expected,
        "the rule as written"
    );

    // Path length in characters (the review's modèle.safetensors), on name-not-ascii-nfc.
    let nfc = vector("id/local-weights-hash.json", "name-not-ascii-nfc");
    let files: Vec<(String, Vec<u8>)> =
        files_of(&nfc).into_iter().map(|(p, d, _)| (p, d)).collect();
    let expected_nfc = nfc["expected"]["local_weights_hash"].as_str().unwrap();
    assert_ne!(
        file_set_variant(&files, false, true, by_bytes),
        expected_nfc,
        "path length in characters"
    );
    // Unicode normalization: an NFC reading of the NFD vector gives the NFC vector's hash.
    let nfd = vector("id/local-weights-hash.json", "name-not-ascii-nfd");
    assert_ne!(nfd["expected"], nfc["expected"], "names aren't normalized");
    // Sort orders: by UTF-16 code units, and ignoring case.
    let utf16 = |a: &str, b: &str| a.encode_utf16().cmp(b.encode_utf16());
    let caseless = |a: &str, b: &str| a.to_lowercase().cmp(&b.to_lowercase());
    for (id, order, what) in [
        (
            "names-sorted-by-utf8-bytes",
            utf16 as fn(&str, &str) -> std::cmp::Ordering,
            "UTF-16 order",
        ),
        ("uppercase-sorts-first", caseless, "order ignoring case"),
    ] {
        let v = vector("id/local-weights-hash.json", id);
        let files: Vec<(String, Vec<u8>)> =
            files_of(&v).into_iter().map(|(p, d, _)| (p, d)).collect();
        assert_ne!(
            file_set_variant(&files, false, false, order),
            v["expected"]["local_weights_hash"].as_str().unwrap(),
            "{what}, vector {id}"
        );
    }
    // Links skipped: links-to-files would then have no identity file, and be refused.
    let links = vector("id/local-weights-hash.json", "links-to-files");
    assert!(files_of(&links).iter().all(|(_, _, link)| *link));
    assert_eq!(links["expected"]["outcome"], "accept", "links are followed");

    // The generator: local_hash.py's three values, from v0.14's rule over all of generator/.
    let gen_json: &[u8] = br#"{"n_features":8,"d":4,"seed":1}"#;
    let emb = [5u8; 40];
    let ds = b"\x00\x00\x00\x01Bud1";
    let pretty: &[u8] = b"{\n  \"n_features\": 8,\n  \"d\": 4,\n  \"seed\": 1\n}\n";
    let gen_rev7 = [
        v014_stream(&[
            ("generator.json", gen_json),
            ("embedding.safetensors", &emb),
        ]),
        v014_stream(&[
            ("generator.json", gen_json),
            ("embedding.safetensors", &emb),
            (".DS_Store", ds),
        ]),
        v014_stream(&[("generator.json", pretty), ("embedding.safetensors", &emb)]),
    ];
    let gen_rev7: Vec<&str> = gen_rev7.iter().map(|h| &h[..7]).collect();
    assert_eq!(
        gen_rev7,
        ["eb68c59", "925b60d", "d7cf86e"],
        "local_hash.py's generator rev7s"
    );
    // v0.14's raw-bytes reading gives compact and pretty-printed generator.json different hashes;
    // the vectors give them the same one, so that reading fails one of them.
    let compact = vector("id/generator-hash.json", "compact");
    let pretty = vector("id/generator-hash.json", "pretty-printed");
    assert_eq!(compact["expected"], pretty["expected"]);
    assert_ne!(
        sha_hex(compact["input"]["text"].as_str().unwrap().as_bytes()),
        sha_hex(pretty["input"]["text"].as_str().unwrap().as_bytes())
    );
}
