//! Primitive wire helpers for the D.3 codec.
use crate::fault::Trap;

pub(super) fn base64(bytes: &[u8]) -> String {
    const ALPH: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let bits = ((c[0] as u32) << 16)
            | ((c.get(1).copied().unwrap_or(0) as u32) << 8)
            | c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            out.push(if i > c.len() {
                '='
            } else {
                ALPH[((bits >> (18 - 6 * i)) & 63) as usize] as char
            });
        }
    }
    out
}
pub(super) fn unbase64(s: &str) -> Result<Vec<u8>, Trap> {
    const ALPH: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    if !s.len().is_multiple_of(4) {
        return Err(Trap::type_error("base64"));
    }
    let mut out = vec![];
    for c in s.as_bytes().chunks(4) {
        let mut bits = 0u32;
        let mut count = 0;
        for b in c {
            bits <<= 6;
            if *b != b'=' {
                bits |= ALPH
                    .iter()
                    .position(|a| a == b)
                    .ok_or_else(|| Trap::type_error("base64"))? as u32;
                count += 1;
            }
        }
        if count < 2 {
            return Err(Trap::type_error("base64"));
        }
        for i in 0..count - 1 {
            out.push((bits >> (16 - i * 8)) as u8);
        }
    }
    if base64(&out) != s {
        return Err(Trap::type_error("canonical base64"));
    }
    Ok(out)
}
