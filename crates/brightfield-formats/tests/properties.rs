//! Property tests over the hashed objects of SPEC.md Appendix B (docs/plan-spec-fixes.md, L3).
//! Expected values are written from the rules' text, not computed by the crate.

use brightfield_formats::dict::{self, EncoderError, HashedTensor};
use brightfield_formats::id::Arch;
use brightfield_formats::synth::{self, ConfigError};
use proptest::prelude::*;

const ARCHS: [&str; 4] = ["relu", "topk", "batchtopk", "jumprelu"];

/// JSON whitespace (RFC 8259): space, tab, line feed, carriage return.
fn whitespace() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![Just(' '), Just('\t'), Just('\n'), Just('\r')],
        0..3,
    )
    .prop_map(|c| c.into_iter().collect())
}

/// Members written in a shuffled order, with whitespace around each token.
fn object_text(members: Vec<(String, String)>) -> impl Strategy<Value = String> {
    let n = members.len();
    (
        Just(members).prop_shuffle(),
        proptest::collection::vec(whitespace(), 3 * n + 2),
    )
        .prop_map(move |(members, ws)| {
            let mut out = format!("{}{{", ws[0]);
            for (i, (k, v)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!(
                    "{}\"{k}\"{}:{}{v}",
                    ws[3 * i + 1],
                    ws[3 * i + 2],
                    ws[3 * i + 3]
                ));
            }
            out.push_str(&format!("}}{}", ws[3 * n + 1]));
            out
        })
}

/// A valid encoder for `width` features, its text with keys shuffled, and its canonical JSON.
fn encoder() -> impl Strategy<Value = (u64, String, String)> {
    (0..4usize, any::<bool>(), 1..=(1u64 << 53) - 1)
        .prop_flat_map(|(a, sub, width)| (Just(a), Just(sub), Just(width), 1..=width))
        .prop_flat_map(|(a, sub, width, k)| {
            let arch = ARCHS[a];
            let mut members = vec![
                ("arch".to_owned(), format!("\"{arch}\"")),
                ("subtract_b_dec".to_owned(), sub.to_string()),
            ];
            let canonical = if arch == "topk" {
                members.push(("k".to_owned(), k.to_string()));
                format!(r#"{{"arch":"topk","k":{k},"subtract_b_dec":{sub}}}"#)
            } else {
                format!(r#"{{"arch":"{arch}","subtract_b_dec":{sub}}}"#)
            };
            (Just(width), object_text(members), Just(canonical))
        })
}

proptest! {
    /// Rule `dict.encoder`, with `json.canonical`: the order of keys and the whitespace don't
    /// change an encoder's canonical form, which is what the weights hash reads.
    #[test]
    fn encoder_canonical_ignores_order_and_whitespace((width, text, canonical) in encoder()) {
        let (_, got) = dict::parse_encoder(&text, width).expect("a valid encoder");
        prop_assert_eq!(got, canonical);
    }

    /// Rule `json.hashed-object`: a key the rules don't define is rejected as unsupported.
    #[test]
    fn encoder_unknown_key_is_unsupported(
        (width, text, _) in encoder(),
        key in "[a-z_]{1,12}",
    ) {
        prop_assume!(!["arch", "subtract_b_dec", "k"].contains(&key.as_str()));
        let with_key = format!("{{\"{key}\":null,{}", text.trim_start().strip_prefix('{').unwrap());
        prop_assert!(matches!(
            dict::parse_encoder(&with_key, width),
            Err(EncoderError::Unsupported(_))
        ));
    }

    /// Rule `json.hashed-object`: with `arch` or `subtract_b_dec` removed, the encoder is
    /// malformed.
    #[test]
    fn encoder_missing_key_is_malformed(width in 1u64..1000, sub: bool, which in 0..2usize) {
        let text = if which == 0 {
            format!(r#"{{"subtract_b_dec":{sub}}}"#)
        } else {
            r#"{"arch":"relu"}"#.to_owned()
        };
        prop_assert!(matches!(
            dict::parse_encoder(&text, width),
            Err(EncoderError::Malformed(_))
        ));
    }
}

/// Tensors with distinct names and random contents.
fn tensors() -> impl Strategy<Value = Vec<(String, String, Vec<u64>, Vec<u8>)>> {
    proptest::collection::btree_set("[A-Za-z_.]{1,8}", 1..6).prop_flat_map(|names| {
        names
            .into_iter()
            .map(|name| {
                (
                    Just(name),
                    prop_oneof![Just(("F32", 4usize)), Just(("BF16", 2usize))],
                    proptest::collection::vec(0u64..4, 0..3),
                )
                    .prop_flat_map(|(name, (dtype, size), shape)| {
                        let n = shape.iter().product::<u64>() as usize * size;
                        (
                            Just(name),
                            Just(dtype.to_owned()),
                            Just(shape),
                            proptest::collection::vec(any::<u8>(), n),
                        )
                    })
            })
            .collect::<Vec<_>>()
    })
}

fn hash(t: &[(String, String, Vec<u64>, Vec<u8>)], encoder: &str) -> [u8; 32] {
    let views: Vec<HashedTensor<'_>> = t
        .iter()
        .map(|(name, dtype, shape, data)| HashedTensor {
            name,
            dtype,
            shape,
            data,
        })
        .collect();
    dict::weights_hash(&views, encoder)
}

const RELU: &str = r#"{"arch":"relu","subtract_b_dec":false}"#;

proptest! {
    /// Rule `dict.weights-hash`: the order the tensors are stored in doesn't change the hash.
    #[test]
    fn weights_hash_ignores_tensor_order(t in tensors().prop_flat_map(|t| {
        let s = Just(t.clone()).prop_shuffle();
        (Just(t), s)
    })) {
        prop_assert_eq!(hash(&t.0, RELU), hash(&t.1, RELU));
    }

    /// Rule `dict.weights-hash`: changing one byte of data, a dtype name, the shape (by appending
    /// a dimension), or the encoder changes the hash.
    #[test]
    fn weights_hash_sees_every_part(t in tensors(), pick: prop::sample::Index, what in 0..4usize) {
        let before = hash(&t, RELU);
        let mut changed = t.clone();
        let i = pick.index(changed.len());
        let encoder = match what {
            0 if !changed[i].3.is_empty() => {
                let j = pick.index(changed[i].3.len());
                changed[i].3[j] ^= 1;
                RELU
            }
            1 => {
                changed[i].1 = if changed[i].1 == "F32" { "BF16" } else { "F32" }.to_owned();
                RELU
            }
            2 => {
                changed[i].2.push(1);
                RELU
            }
            _ => r#"{"arch":"relu","subtract_b_dec":true}"#,
        };
        prop_assert_ne!(before, hash(&changed, encoder));
    }

    /// Rule `dict.encode-topk`: at most `k` features are nonzero, and with `k` equal to the
    /// width it computes what `relu` does.
    #[test]
    fn topk_keeps_at_most_k(
        (w, b, x, k) in (1usize..=16, 1usize..=16).prop_flat_map(|(d_in, width)| (
            proptest::collection::vec(proptest::collection::vec(-64i64..=64, width), d_in),
            proptest::collection::vec(-64i64..=64, width),
            proptest::collection::vec(-64i64..=64, d_in),
            1..=width as u64,
        ))
    ) {
        let topk = dict::Encoder { arch: Arch::TopK, subtract_b_dec: false, k: Some(k) };
        let a = dict::encode(&topk, &w, &b, &[0; 16][..x.len()], &[], &x);
        prop_assert!(a.iter().filter(|&&v| v != 0).count() as u64 <= k);
        let all = dict::Encoder { k: Some(b.len() as u64), ..topk };
        let relu = dict::Encoder { arch: Arch::Relu, k: None, ..topk };
        prop_assert_eq!(
            dict::encode(&all, &w, &b, &[0; 16][..x.len()], &[], &x),
            dict::encode(&relu, &w, &b, &[0; 16][..x.len()], &[], &x)
        );
    }

    /// Rule `synth.config`: a valid `generator.json` is accepted with its keys in any order.
    #[test]
    fn generator_keys_in_any_order(((n, d, seed), text) in generator()) {
        let config = synth::parse_config(&text);
        prop_assert!(config.is_ok(), "{:?} on {}", config, text);
        let config = config.unwrap();
        prop_assert_eq!((config.n_features, config.d, config.seed), (n, d, seed));
    }
}

/// A valid `generator.json`, keys shuffled, with its `n_features`, `d` and `seed`.
fn generator() -> impl Strategy<Value = ((u64, u64, u64), String)> {
    (
        1u64..1000,
        1u64..1000,
        1u64..1000,
        1u64..100,
        0u64..=(1u64 << 53) - 1,
        any::<bool>(),
    )
        .prop_flat_map(|(n, d, s, per, seed, uniform)| {
            let magnitude = if uniform {
                r#"{"kind":"uniform","low":0.5,"high":1.5}"#
            } else {
                r#"{"kind":"exponential","mean":2}"#
            };
            let members = vec![
                ("n_features".to_owned(), n.to_string()),
                ("d".to_owned(), d.to_string()),
                ("n_samples".to_owned(), s.to_string()),
                ("samples_per_document".to_owned(), per.to_string()),
                ("seed".to_owned(), seed.to_string()),
                ("noise_std".to_owned(), "0.01".to_owned()),
                ("magnitude".to_owned(), magnitude.to_owned()),
            ];
            (Just((n, d, seed)), object_text(members))
        })
}

#[test]
fn empty_generator_is_malformed() {
    assert!(matches!(
        synth::parse_config("{}"),
        Err(ConfigError::Malformed(_))
    ));
}

/// `tensors_ok` is public, so a `d_in` whose double overflows a u64 is rejected, not a panic.
/// A plain `d_in * 2` panics where overflow checks are on, and wraps to 0 where they are off:
/// the first tensor set is what a wrapping double wants, the second what a saturating one
/// (`u64::MAX`) wants.
#[test]
fn crosscode_d_in_too_large_to_double() {
    use brightfield_formats::dict::{Objective, TensorInfo, tensors_ok};
    use brightfield_formats::id::Arch;
    let t = |name: &str, shape: &[u64]| TensorInfo {
        name: name.to_string(),
        dtype: "F32".to_string(),
        shape: shape.to_vec(),
    };
    for w_enc_rows in [0, u64::MAX] {
        let tensors = [
            t("W_enc", &[w_enc_rows, 1]),
            t("b_enc", &[1]),
            t("W_dec.A", &[1, 1]),
            t("W_dec.B", &[1, 1]),
            t("b_dec.A", &[1]),
            t("b_dec.B", &[1]),
        ];
        assert!(
            !tensors_ok(Arch::Relu, Objective::Crosscode, 1, 1 << 63, 1, &tensors),
            "W_enc rows {w_enc_rows}"
        );
    }
}
