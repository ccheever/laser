use crate::fault::Fault;

// a byte below 128: that many bytes and one more follow, and go out as they are
// any other: its low 7 bits and 3 more is a length, and two bytes follow that say how far back
pub fn lz(bytes: &[u8], out: &mut [u8]) -> Result<usize, Fault> {
    let mut i = 0;
    let mut at = 0;
    while i < bytes.len() {
        let head = bytes[i];
        i += 1;
        if head < 128 {
            let n = head as usize + 1;
            if bytes.len() - i < n {
                return Err(Fault::Cut);
            }
            if out.len() - at < n {
                return Err(Fault::Full);
            }
            out[at..at + n].copy_from_slice(&bytes[i..i + n]);
            i += n;
            at += n;
        } else {
            let n = (head & 127) as usize + 3;
            if bytes.len() - i < 2 {
                return Err(Fault::Cut);
            }
            let back = bytes[i] as usize | (bytes[i + 1] as usize) << 8;
            i += 2;
            if back == 0 || back > at {
                return Err(Fault::BadOffset);
            }
            if out.len() - at < n {
                return Err(Fault::Full);
            }
            for k in 0..n {
                out[at + k] = out[at + k - back];
            }
            at += n;
        }
    }
    Ok(at)
}
