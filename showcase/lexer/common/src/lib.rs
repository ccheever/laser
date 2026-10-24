//! [inferred] Shared span records, projection, harness, and integer helpers.

use std::cmp::Ordering;

mod goldens;
mod harness;
mod project;
pub use goldens::check_goldens;
pub use harness::harness_main;
pub use project::project;

// @ref LLP 0002.003#114-decided-without-asking — shared C-compatible records
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Token {
    pub start: u32,
    pub end: u32,
    pub line: u32,
    pub col_kind: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Refusal {
    pub id: u32,
    pub line: u32,
    pub col: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LexOut {
    pub ntok: usize,
    pub nref: usize,
    pub consumed: usize,
}
/// [inferred] Safety: obey CONTRACT.md's UTF-8, size, padding, alignment,
/// disjointness and capacity preconditions. All counts exclude padding.
pub type LexFn = unsafe fn(
    src: *const u8,
    n: usize,
    toks: *mut Token,
    tok_cap: usize,
    refs: *mut Refusal,
) -> LexOut;

pub const MAX_INPUT: usize = 16_777_214;

/// [inferred] Own the input and readable newline padding, outside timed lexing.
pub struct Padded {
    bytes: Vec<u8>,
    len: usize,
}
impl Padded {
    pub fn new(bytes: &[u8]) -> Self {
        assert!(bytes.len() <= MAX_INPUT, "input exceeds contract limit");
        assert!(
            std::str::from_utf8(bytes).is_ok(),
            "contract input is UTF-8"
        );
        let mut padded = Vec::with_capacity(bytes.len() + 64);
        padded.extend_from_slice(bytes);
        padded.resize(bytes.len() + 64, b'\n');
        Self {
            bytes: padded,
            len: bytes.len(),
        }
    }
    pub fn as_ptr(&self) -> *const u8 {
        self.bytes.as_ptr()
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

// [inferred] The exact integer (2^54 - 1) * 2^970, independently rebuilt in tests.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact number refusals stay inside lex
const THRESHOLD: &[u8; 309] = b"179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";

/// [inferred] Whether the literal's decimal value, with its exponent read as Rust's
/// `f64` parser reads it (see below), is >= 2^1024 - 2^970.
/// Input must match `[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?`.
/// Uses O(text.len()) time, constant memory, and no floating-point operations.
/// The caller applies the lexer's exponent-present rule separately.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no rounding or finite-prefix approximation
pub fn number_overflows(text: &[u8]) -> bool {
    let mut integer_digits = 0usize;
    let mut leading_zeros = 0usize;
    let mut significant_digits = 0usize;
    let mut fraction = false;
    let mut comparison = Ordering::Equal;
    let mut pos = 0;
    while pos < text.len() && !matches!(text[pos], b'e' | b'E') {
        let digit = text[pos];
        pos += 1;
        if digit == b'.' {
            fraction = true;
            continue;
        }
        integer_digits += usize::from(!fraction);
        if significant_digits == 0 && digit == b'0' {
            leading_zeros += 1;
            continue;
        }
        if comparison == Ordering::Equal {
            comparison = digit.cmp(THRESHOLD.get(significant_digits).unwrap_or(&b'0'));
        }
        significant_digits += 1;
    }
    if significant_digits == 0 {
        return false;
    }
    // [observed] The incumbent parses with Rust's `str::parse::<f64>`, whose
    // decimal parser (core `dec2flt`) stops accumulating exponent digits once
    // the value reaches 0x10000 and ignores the rest: `0.` + 65,227 zeros +
    // `1e655360` parses to 1e308 although its exact value is 10^590132 (review:
    // Grok, 2026-10-24). The refusal follows the incumbent, so the exponent is
    // read the same way; the value compared with the threshold is the mantissa
    // times ten to that exponent. The accumulator stays below 655,360.
    let mut exponent = 0i128;
    if pos < text.len() {
        pos += 1;
        let negative = text[pos] == b'-';
        if matches!(text[pos], b'+' | b'-') {
            pos += 1;
        }
        while pos < text.len() {
            if exponent < 0x10000 {
                exponent = exponent * 10 + i128::from(text[pos] - b'0');
            }
            pos += 1;
        }
        if negative {
            exponent = -exponent;
        }
    }
    let order = integer_digits as i128 - leading_zeros as i128 + exponent;
    if order != THRESHOLD.len() as i128 {
        return order > THRESHOLD.len() as i128;
    }
    if comparison == Ordering::Equal && significant_digits < THRESHOLD.len() {
        // [inferred] Missing significant digits are zeros, including after a short mantissa.
        if THRESHOLD[significant_digits..].iter().any(|&b| b != b'0') {
            comparison = Ordering::Less;
        }
    }
    comparison != Ordering::Less
}

/// [inferred] Token capacity, including all structural tokens and eof.
/// Exact for the contract's n <= 16_777_214; saturates for larger usize inputs.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — caller-sized output; argument in CONTRACT.md
pub fn token_bound(n: usize) -> usize {
    n.saturating_mul(2).saturating_add(1)
}

#[cfg(test)]
mod tests;
