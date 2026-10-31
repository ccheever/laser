//! [inferred] Converters operate only on ASCII spans already accepted by the grammar.
//! Conversion stays a separate host pass. The original option is the round-1 control.
use crate::{Event, parser};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Converter {
    Original,
    Rust,
    #[default]
    Simdjson,
}
impl Converter {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "original" => Ok(Self::Original),
            "rust" => Ok(Self::Rust),
            "simdjson" => Ok(Self::Simdjson),
            _ => Err(format!("unknown converter {s}")),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Rust => "rust",
            Self::Simdjson => "simdjson",
        }
    }
}
unsafe extern "C" {
    fn json_simd_decimal(src: *const u8, n: usize) -> f64;
}
// [inferred] Safety of unchecked UTF-8: this private entry receives only a span
// whose complete spelling was accepted by json_number, or the baseline grammar.
pub(crate) fn convert(
    src: &[u8],
    start: usize,
    end: usize,
    scratch: &mut [u8],
    mode: Converter,
) -> Event {
    if mode == Converter::Original {
        return parser::convert_number_outside_claim(src, start, end, scratch);
    }
    let bytes = &src[start..end];
    let negative = bytes[0] == b'-';
    let mut magnitude = 0u64;
    for &c in &bytes[usize::from(negative)..] {
        if !c.is_ascii_digit() {
            // The shared rare path preserves million-digit exponent cancellation.
            let text = unsafe { std::str::from_utf8_unchecked(bytes) };
            let value = if mode == Converter::Rust {
                if bytes.len() <= 128 {
                    // A six-digit exponent cannot cancel a <=128-byte mantissa.
                    // Keep normalization for unbounded spellings, including the
                    // million-digit regression; short exponents parse directly.
                    text.parse::<f64>().unwrap()
                } else {
                    parser::float_outside_claim(text, scratch)
                }
            } else {
                // Bounded fast_float in the linked 5.0.4 archive handles long exponents.
                unsafe { json_simd_decimal(bytes.as_ptr(), bytes.len()) }
            };
            assert!(value.is_finite(), "accepted span converted to infinity");
            return Event {
                kind: 9,
                a: value.to_bits() as usize,
                b: 0,
            };
        }
        // Grammar has already established the signed/unsigned integer range.
        // Float spellings can have arbitrarily many digits before the dot; their
        // provisional magnitude is discarded when that dot/exponent is reached.
        magnitude = magnitude.wrapping_mul(10).wrapping_add(u64::from(c - b'0'));
    }
    if negative {
        Event {
            kind: 7,
            a: magnitude.wrapping_neg() as usize,
            b: 0,
        }
    } else {
        Event {
            kind: if magnitude <= i64::MAX as u64 { 7 } else { 8 },
            a: magnitude as usize,
            b: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converters_preserve_numeric_bits() {
        let mut cases: Vec<Vec<u8>> = [
            "0",
            "-0",
            "-0.0",
            "-0e0",
            "-0e99999999999999999999999999",
            "9223372036854775807",
            "9223372036854775808",
            "18446744073709551615",
            "-9223372036854775808",
            "1.25",
            "1.7976931348623157e308",
            "4.9406564584124654e-324",
            "2.4703282292062327e-324",
            "-1e-99999999999999999999",
            "1e00000000000000000000001",
            "0e99999999999999999999",
        ]
        .iter()
        .map(|s| s.as_bytes().to_vec())
        .collect();
        let mut below = parser::OVERFLOW.to_vec();
        *below.last_mut().unwrap() -= 1;
        below.extend(b".0");
        cases.push(below);
        cases.push(format!("0.{}1e1000000", "0".repeat(999_999)).into_bytes());
        cases.push(format!("1{}e-1000000", "0".repeat(1_000_000)).into_bytes());
        for bytes in cases {
            assert!(parser::number_fits(&bytes));
            let mut scratch = vec![0; bytes.len() + 64];
            let original = convert(&bytes, 0, bytes.len(), &mut scratch, Converter::Original);
            let src = crate::padded(&bytes, u64::MAX, 17);
            let mut r3 = crate::Engine::new(crate::Arm::Stage2R3, 3, bytes.len());
            assert!(r3.run(&src[17..], bytes.len(), 0));
            let mut expected = vec![original.kind as u8];
            expected.extend((original.a as u64).to_le_bytes());
            assert_eq!(r3.projection(), expected, "R3, {}-byte span", bytes.len());
            for mode in [Converter::Rust, Converter::Simdjson] {
                assert_eq!(
                    convert(&bytes, 0, bytes.len(), &mut scratch, mode),
                    original,
                    "{mode:?}, {}-byte span",
                    bytes.len()
                );
            }
        }
    }
}
