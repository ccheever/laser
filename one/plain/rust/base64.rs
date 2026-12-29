use crate::fault::Fault;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64(bytes: &[u8], out: &mut [u8]) -> Result<usize, Fault> {
    if (bytes.len() + 2) / 3 * 4 > out.len() {
        return Err(Fault::Full);
    }
    let mut i = 0;
    let mut at = 0;
    while bytes.len() - i >= 3 {
        let b = (bytes[i] as u32) << 16 | (bytes[i + 1] as u32) << 8 | bytes[i + 2] as u32;
        out[at] = ALPHABET[(b >> 18) as usize];
        out[at + 1] = ALPHABET[(b >> 12 & 63) as usize];
        out[at + 2] = ALPHABET[(b >> 6 & 63) as usize];
        out[at + 3] = ALPHABET[(b & 63) as usize];
        i += 3;
        at += 4;
    }
    let left = bytes.len() - i;
    if left == 0 {
        return Ok(at);
    }
    let mut b = (bytes[i] as u32) << 16;
    if left == 2 {
        b |= (bytes[i + 1] as u32) << 8;
    }
    out[at] = ALPHABET[(b >> 18) as usize];
    out[at + 1] = ALPHABET[(b >> 12 & 63) as usize];
    out[at + 2] = if left == 2 { ALPHABET[(b >> 6 & 63) as usize] } else { b'=' };
    out[at + 3] = b'=';
    Ok(at + 4)
}
