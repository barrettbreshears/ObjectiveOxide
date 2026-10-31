use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use base64::Engine;

const RAW_OVERHEAD: usize = 64 * 1024;
const ENGINE: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::RequireCanonical)
        .with_decode_allow_trailing_bits(false),
);
const UNPADDED: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_padding_mode(DecodePaddingMode::RequireNone)
        .with_decode_allow_trailing_bits(false),
);

fn too_large(limit: usize) -> String {
    format!("media payload too large: maximum {limit} bytes")
}

pub(crate) fn preflight(data: &str, limit: usize) -> Result<usize, String> {
    let encoded = limit
        .checked_add(2)
        .map(|size| size / 3)
        .and_then(|size| size.checked_mul(4))
        .ok_or_else(|| "invalid media byte limit".to_string())?;
    let raw = encoded
        .checked_add(RAW_OVERHEAD)
        .ok_or_else(|| "invalid media byte limit".to_string())?;
    if data.len() > raw {
        return Err(too_large(limit));
    }
    Ok(encoded)
}

pub(crate) fn decode(data: &str, limit: usize) -> Result<Vec<u8>, String> {
    let encoded_limit = preflight(data, limit)?;
    let invalid = || "invalid base64 media data".to_string();
    let payload = if data.starts_with("data:") {
        let (header, payload) = data.split_once(',').ok_or_else(invalid)?;
        if !header.ends_with(";base64") {
            return Err(invalid());
        }
        payload
    } else {
        data
    };
    let symbols = payload
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace())
        .count();
    if symbols > encoded_limit {
        return Err(too_large(limit));
    }
    let mut encoded = Vec::with_capacity(symbols);
    encoded.extend(
        payload
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .map(|byte| match byte {
                b'-' => b'+',
                b'_' => b'/',
                other => other,
            }),
    );
    // The encoded ceiling bounds decoding to one rounded block (at most limit + 2 bytes).
    let engine = if encoded.contains(&b'=') {
        &ENGINE
    } else {
        &UNPADDED
    };
    let decoded = engine.decode(encoded).map_err(|_| invalid())?;
    if decoded.len() > limit {
        return Err(too_large(limit));
    }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_base64_preserves_supported_canonical_forms() {
        for (input, expected) in [
            ("", &b""[..]),
            ("Zg==", &b"f"[..]),
            ("Zg", &b"f"[..]),
            ("Zm8=", &b"fo"[..]),
            ("Zm8", &b"fo"[..]),
            ("Zm9v", &b"foo"[..]),
            (" Z m\t9\rv\n", &b"foo"[..]),
            ("+/8=", &[251, 255][..]),
            ("-_8=", &[251, 255][..]),
            ("+_8=", &[251, 255][..]),
            ("data:text/plain;base64,Zg==", &b"f"[..]),
        ] {
            assert_eq!(decode(input, 256).unwrap(), expected, "{input:?}");
        }
        let bytes = (0..=255u8).collect::<Vec<_>>();
        assert_eq!(decode(&ENGINE.encode(&bytes), bytes.len()).unwrap(), bytes);
    }

    #[test]
    fn media_base64_refuses_malformed_padding_bits_and_trailers() {
        for input in [
            "A",
            "=",
            "====",
            "Zg=",
            "Zg===",
            "Zh==",
            "Zh",
            "Zm9=",
            "Zm9",
            "AA=A",
            "Zg==ignored",
            "Zg==Zg==",
            "Zg==!",
            "garbage,Zg==",
            "data:text/plain,Zg==",
            "data:text/plain;base64",
            "data:text/plain;base64,ignored,Zg==",
            "\u{a0}Zg==",
            "!!!!",
        ] {
            assert_eq!(
                decode(input, 64).unwrap_err(),
                "invalid base64 media data",
                "{input:?}"
            );
        }
    }

    #[test]
    fn media_base64_exact_and_over_limit_across_block_boundaries() {
        for limit in 0..=16 {
            for size in 0..=limit + 2 {
                let bytes = vec![255; size];
                let encoded = ENGINE.encode(&bytes);
                for input in [
                    encoded.clone(),
                    encoded.trim_end_matches('=').to_string(),
                    format!("data:text/plain;base64,{encoded}"),
                ] {
                    let result = decode(&input, limit);
                    if size <= limit {
                        assert_eq!(result.unwrap(), bytes, "limit={limit}, size={size}");
                    } else {
                        assert_eq!(
                            result.unwrap_err(),
                            too_large(limit),
                            "limit={limit}, size={size}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn media_base64_raw_whitespace_and_header_budget_is_bounded() {
        let exact = format!("{}YWJj", " ".repeat(RAW_OVERHEAD));
        assert_eq!(decode(&exact, 3).unwrap(), b"abc");
        assert_eq!(decode(&format!(" {exact}"), 3).unwrap_err(), too_large(3));
        let prefix = "data:text/plain;base64,";
        let exact = format!("{prefix}{}YWJj", " ".repeat(RAW_OVERHEAD - prefix.len()));
        assert_eq!(decode(&exact, 3).unwrap(), b"abc");
        assert_eq!(decode(&format!("{exact} "), 3).unwrap_err(), too_large(3));
        assert_eq!(decode(&" ".repeat(RAW_OVERHEAD), 0).unwrap(), b"");
    }

    #[test]
    fn media_base64_preflight_arithmetic_never_wraps() {
        for limit in [usize::MAX, usize::MAX - 1, usize::MAX / 4 * 3] {
            assert_eq!(decode("", limit).unwrap_err(), "invalid media byte limit");
        }
        for limit in 0usize..=16 {
            let encoded = preflight("", limit).unwrap();
            assert_eq!(encoded, limit.div_ceil(3) * 4);
            assert!(base64::decoded_len_estimate(encoded) <= limit + 2);
        }
    }
}
