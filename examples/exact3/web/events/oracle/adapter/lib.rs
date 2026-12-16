include!(env!("BINDINGS"));

// A binding length is a u32. A final resize may be shorter than a
// doubling, even on a host with wider pointers.
pub fn grow_len(len: usize) -> usize {
    len.saturating_mul(2).min(u32::MAX as usize)
}

pub fn bytes(mut build: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> Result<Vec<u8>, i64> {
    let mut dst = vec![0; 128];
    loop {
        match build(&mut dst).expect("K trap") {
            -1 => {
                let n = grow_len(dst.len());
                if n == dst.len() {
                    return Err(-1);
                }
                dst.resize(n, 0);
            }
            code if code < 0 => return Err(code),
            n => {
                assert!(n as usize <= dst.len());
                dst.truncate(n as usize);
                return Ok(dst);
            }
        }
    }
}
pub fn text(build: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> String {
    String::from_utf8(bytes(build).unwrap()).unwrap()
}
pub fn flags(bits: &[bool]) -> u32 {
    bits.iter()
        .enumerate()
        .fold(0, |v, (i, x)| v | ((*x as u32) << i))
}
