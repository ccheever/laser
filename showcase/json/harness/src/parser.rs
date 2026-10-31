//! [inferred] Straightforward scalar two-pass baseline; the stage split is measurable.
// @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — refusals inside, conversion named separately
use crate::{Event, MAX_DEPTH, Workspace};

pub fn space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n')
}
fn operator(c: u8) -> bool {
    matches!(c, b'[' | b']' | b'{' | b'}' | b':' | b',')
}

pub fn index(src: &[u8], w: &mut Workspace) -> bool {
    w.nindex = 0;
    if std::str::from_utf8(src).is_err() {
        return false;
    }
    let (mut inside, mut escaped, mut prev_scalar) = (false, false, false);
    for (i, &c) in src.iter().enumerate() {
        if inside {
            if c < 32 {
                return false;
            }
            if c == b'"' && !escaped {
                inside = false;
            }
        } else {
            if operator(c) || (!space(c) && !prev_scalar) {
                w.indexes[w.nindex] = i as u32;
                w.nindex += 1;
            }
            if c == b'"' && !escaped {
                inside = true;
            }
        }
        // The predecessor is a physical byte, including those inside strings.
        prev_scalar = !space(c) && !operator(c) && !(c == b'"' && !escaped);
        escaped = c == b'\\' && !escaped;
    }
    w.indexes[w.nindex] = src.len() as u32;
    !inside && w.nindex != 0
}

pub fn serial(src: &[u8], w: &mut Workspace, tape: bool) -> bool {
    w.ntape = 0;
    w.nstring = 0;
    let mut p = Parser {
        src,
        i: 0,
        depth: 0,
        tape,
        w,
    };
    p.ws();
    p.value() && {
        p.ws();
        p.i == src.len()
    }
}

struct Parser<'a> {
    src: &'a [u8],
    i: usize,
    depth: usize,
    tape: bool,
    w: &'a mut Workspace,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.src.len() && space(self.src[self.i]) {
            self.i += 1;
        }
    }
    fn byte(&self) -> u8 {
        self.src.get(self.i).copied().unwrap_or(0)
    }
    fn emit(&mut self, kind: usize, a: usize, b: usize) {
        if self.tape {
            self.w.tape[self.w.ntape] = Event { kind, a, b };
            self.w.ntape += 1;
        }
    }
    fn put(&mut self, c: u8) {
        if self.tape {
            self.w.strings[self.w.nstring] = c;
            self.w.nstring += 1;
        }
    }
    fn value(&mut self) -> bool {
        match self.byte() {
            b'[' | b'{' => self.container(),
            b'"' => self.string(),
            b't' => self.literal(b"true", 10),
            b'f' => self.literal(b"false", 11),
            b'n' => self.literal(b"null", 12),
            b'-' | b'0'..=b'9' => self.number(),
            _ => false,
        }
    }
    fn literal(&mut self, text: &[u8], kind: usize) -> bool {
        if !self.src[self.i..].starts_with(text) {
            return false;
        }
        self.i += text.len();
        self.emit(kind, 0, 0);
        true
    }
    fn container(&mut self) -> bool {
        if self.depth == MAX_DEPTH {
            return false;
        }
        self.depth += 1;
        let object = self.byte() == b'{';
        let (open, close, end) = if object { (3, 4, b'}') } else { (1, 2, b']') };
        self.emit(open, 0, 0);
        self.i += 1;
        self.ws();
        if self.byte() != end {
            loop {
                if object {
                    if self.byte() != b'"' || !self.string() {
                        return false;
                    }
                    self.ws();
                    if self.byte() != b':' {
                        return false;
                    }
                    self.i += 1;
                    self.ws();
                }
                if !self.value() {
                    return false;
                }
                self.ws();
                if self.byte() != b',' {
                    break;
                }
                self.i += 1;
                self.ws();
            }
        }
        if self.byte() != end {
            return false;
        }
        self.i += 1;
        self.emit(close, 0, 0);
        self.depth -= 1;
        true
    }
    fn hex4(&mut self) -> Option<u32> {
        if self.src.len() - self.i < 4 {
            return None;
        }
        let mut v = 0;
        for _ in 0..4 {
            let c = self.byte();
            self.i += 1;
            let d = match c {
                b'0'..=b'9' => c - b'0',
                b'a'..=b'f' => c - b'a' + 10,
                b'A'..=b'F' => c - b'A' + 10,
                _ => return None,
            };
            v = v * 16 + u32::from(d);
        }
        Some(v)
    }
    fn string(&mut self) -> bool {
        self.i += 1;
        let start = self.w.nstring;
        while self.i < self.src.len() {
            let c = self.byte();
            self.i += 1;
            match c {
                b'"' => {
                    self.emit(5, start, self.w.nstring - start);
                    return true;
                }
                0..=31 => return false,
                b'\\' => {
                    if self.i == self.src.len() {
                        return false;
                    }
                    let escape = self.byte();
                    self.i += 1;
                    match escape {
                        b'"' | b'\\' | b'/' => self.put(escape),
                        b'b' => self.put(8),
                        b'f' => self.put(12),
                        b'n' => self.put(10),
                        b'r' => self.put(13),
                        b't' => self.put(9),
                        b'u' => {
                            let Some(mut cp) = self.hex4() else {
                                return false;
                            };
                            if (0xd800..=0xdbff).contains(&cp) {
                                if !self.src[self.i..].starts_with(b"\\u") {
                                    return false;
                                }
                                self.i += 2;
                                let Some(low) = self.hex4() else {
                                    return false;
                                };
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return false;
                                }
                                cp = 0x10000 + ((cp - 0xd800) << 10) + low - 0xdc00;
                            }
                            let Some(ch) = char::from_u32(cp) else {
                                return false;
                            };
                            let mut bytes = [0; 4];
                            for &byte in ch.encode_utf8(&mut bytes).as_bytes() {
                                self.put(byte);
                            }
                        }
                        _ => return false,
                    }
                }
                _ => self.put(c),
            }
        }
        false
    }
    fn number(&mut self) -> bool {
        let start = self.i;
        if self.byte() == b'-' {
            self.i += 1;
        }
        if self.byte() == b'0' {
            self.i += 1;
        } else {
            if !(b'1'..=b'9').contains(&self.byte()) {
                return false;
            }
            while self.byte().is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.byte() == b'.' {
            self.i += 1;
            if !self.byte().is_ascii_digit() {
                return false;
            }
            while self.byte().is_ascii_digit() {
                self.i += 1;
            }
        }
        if matches!(self.byte(), b'e' | b'E') {
            self.i += 1;
            if matches!(self.byte(), b'+' | b'-') {
                self.i += 1;
            }
            if !self.byte().is_ascii_digit() {
                return false;
            }
            while self.byte().is_ascii_digit() {
                self.i += 1;
            }
        }
        if !number_fits(&self.src[start..self.i]) {
            return false;
        }
        self.emit(6, start, self.i);
        true
    }
}

// [inferred] Decimal comparison with the binary64 round-to-nearest overflow midpoint.
// The grammar is checked by the caller. No floating-point conversion decides refusal.
pub const OVERFLOW: &[u8] = b"179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";
pub fn number_fits(s: &[u8]) -> bool {
    let negative = s[0] == b'-';
    let s = &s[usize::from(negative)..];
    if !s.iter().any(|c| matches!(c, b'.' | b'e' | b'E')) {
        let bound: &[u8] = if negative {
            b"9223372036854775808"
        } else {
            b"18446744073709551615"
        };
        return s.len() < bound.len() || (s.len() == bound.len() && s <= bound);
    }
    let exp_at = s
        .iter()
        .position(|c| matches!(c, b'e' | b'E'))
        .unwrap_or(s.len());
    let mantissa = &s[..exp_at];
    let mut exponent = 0i64;
    if exp_at < s.len() {
        let e = &s[exp_at + 1..];
        let neg = e[0] == b'-';
        for &c in &e[usize::from(matches!(e[0], b'+' | b'-'))..] {
            exponent = (exponent * 10 + i64::from(c - b'0')).min(1_000_000_000);
        }
        if neg {
            exponent = -exponent;
        }
    }
    let dot = mantissa
        .iter()
        .position(|&c| c == b'.')
        .unwrap_or(mantissa.len());
    let first = mantissa.iter().position(|&c| c != b'0' && c != b'.');
    let Some(first) = first else {
        return true;
    };
    let leading = first - usize::from(first > dot);
    let order = dot as i64 - leading as i64 + exponent;
    if order != 309 {
        return order < 309;
    }
    let mut digits = mantissa[first..].iter().copied().filter(|&c| c != b'.');
    for &threshold in OVERFLOW {
        let d = digits.next().unwrap_or(b'0');
        if d != threshold {
            return d < threshold;
        }
    }
    false
}

pub fn convert_numbers_outside_claim(src: &[u8], w: &mut Workspace) {
    for event in &mut w.tape[..w.ntape] {
        if event.kind != 6 {
            continue;
        }
        *event = convert_number_outside_claim(src, event.a, event.b, &mut w.numeric);
    }
}

pub(crate) fn convert_number_outside_claim(
    src: &[u8],
    start: usize,
    end: usize,
    scratch: &mut [u8],
) -> Event {
    let s = std::str::from_utf8(&src[start..end]).unwrap();
    let mut event = Event::default();
    if s.bytes().any(|c| matches!(c, b'.' | b'e' | b'E')) {
        let value = float_outside_claim(s, scratch);
        assert!(
            value.is_finite(),
            "conversion disagrees with numeric refusal: {s}"
        );
        event.kind = 9;
        event.a = value.to_bits() as usize;
    } else if let Ok(value) = s.parse::<i64>() {
        event.kind = 7;
        event.a = value as usize;
    } else {
        event.kind = 8;
        event.a = s.parse::<u64>().unwrap() as usize;
    }
    event.b = 0;
    event
}

// [observed] Rust's decimal parser stops accumulating large exponents early (RFC §11.1).
// Normalize long-exponent inputs to scientific notation so cancelling long mantissas
// retain their exact decimal value. Scratch is allocated once, outside timing.
pub(crate) fn float_outside_claim(s: &str, scratch: &mut [u8]) -> f64 {
    let bytes = s.as_bytes();
    let Some(e) = bytes.iter().position(|c| matches!(c, b'e' | b'E')) else {
        return s.parse().unwrap();
    };
    if bytes.len() - e < 7 {
        return s.parse().unwrap();
    }
    let negative = bytes[0] == b'-';
    let start = usize::from(negative);
    let dot = bytes[start..e]
        .iter()
        .position(|&c| c == b'.')
        .map_or(e, |i| start + i);
    let first = (start..e).find(|&i| bytes[i] != b'0' && bytes[i] != b'.');
    let Some(first) = first else {
        return if negative { -0.0 } else { 0.0 };
    };
    let mut exponent = 0i64;
    let mut j = e + 1;
    let exp_negative = bytes[j] == b'-';
    if matches!(bytes[j], b'+' | b'-') {
        j += 1;
    }
    while j < bytes.len() {
        exponent = (exponent * 10 + i64::from(bytes[j] - b'0')).min(1_000_000_000);
        j += 1;
    }
    if exp_negative {
        exponent = -exponent;
    }
    let leading = first - start - usize::from(first > dot);
    let order = (dot - start) as i64 - leading as i64 + exponent;
    if order < -400 {
        return if negative { -0.0 } else { 0.0 };
    }
    let mut n = 0;
    if negative {
        scratch[n] = b'-';
        n += 1;
    }
    scratch[n] = bytes[first];
    n += 1;
    scratch[n] = b'.';
    n += 1;
    for &c in &bytes[first + 1..e] {
        if c != b'.' {
            scratch[n] = c;
            n += 1;
        }
    }
    // Keep a digit after the decimal point even for a one-digit significand.
    if scratch[n - 1] == b'.' {
        scratch[n] = b'0';
        n += 1;
    }
    scratch[n] = b'e';
    n += 1;
    let mut power = order - 1;
    if power < 0 {
        scratch[n] = b'-';
        n += 1;
        power = -power;
    }
    let mut digits = [0u8; 12];
    let mut count = 0;
    loop {
        digits[count] = b'0' + (power % 10) as u8;
        count += 1;
        power /= 10;
        if power == 0 {
            break;
        }
    }
    for &c in digits[..count].iter().rev() {
        scratch[n] = c;
        n += 1;
    }
    std::str::from_utf8(&scratch[..n]).unwrap().parse().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn number_refusal_midpoint() {
        assert!(!number_fits(OVERFLOW)); // integer range, independently refused
        let mut midpoint = OVERFLOW.to_vec();
        midpoint.extend(b".0");
        assert!(!number_fits(&midpoint));
        let mut below = OVERFLOW.to_vec();
        *below.last_mut().unwrap() -= 1;
        below.extend(b".0");
        assert!(number_fits(&below));
        for s in [
            "1.7976931348623157e308",
            "-0e999999999999999",
            "1e-999999999999",
        ] {
            assert!(number_fits(s.as_bytes()));
        }
        for s in [
            "1.7976931348623159e308",
            "18446744073709551616",
            "-9223372036854775809",
        ] {
            assert!(!number_fits(s.as_bytes()));
        }
    }
    #[test]
    fn cancelling_long_exponent_conversion() {
        let s = format!("0.{}1e1000000", "0".repeat(999_999));
        let mut scratch = vec![0; s.len() + 64];
        assert!(number_fits(s.as_bytes()));
        assert_eq!(float_outside_claim(&s, &mut scratch), 1.0);
    }
}
