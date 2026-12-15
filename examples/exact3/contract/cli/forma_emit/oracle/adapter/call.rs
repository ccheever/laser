include!("emit.rs");

pub fn call(f: fn(&[u8], &mut [u8]) -> Result<i64, ffi::LaserError>, input: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0; input.len().max(256)];
    loop {
        match f(input, &mut bytes).unwrap() {
            -1 => bytes.resize(bytes.len().checked_mul(2).unwrap(), 0),
            n if n >= 0 => {
                bytes.truncate(n as usize);
                return bytes;
            }
            n => panic!("Forma rejected adapter input ({n})"),
        }
    }
}

pub fn text(f: fn(&[u8], &mut [u8]) -> Result<i64, ffi::LaserError>, input: &[u8]) -> String {
    String::from_utf8(call(f, input)).unwrap()
}
