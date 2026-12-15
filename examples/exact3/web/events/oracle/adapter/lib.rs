include!(env!("BINDINGS"));

pub fn bytes(mut build: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> Result<Vec<u8>, i64> {
    let mut dst = vec![0; 128];
    loop {
        match build(&mut dst).expect("K trap") {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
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
