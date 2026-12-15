pub(crate) use web_pages_k::ffi as k;

pub(crate) fn text(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = f(&mut bytes).unwrap();
        if n == -1 {
            bytes.resize(bytes.len().checked_mul(2).unwrap(), 0);
        } else {
            let len = usize::try_from(n).unwrap();
            assert!(len <= bytes.len());
            bytes.truncate(len);
            return String::from_utf8(bytes).unwrap();
        }
    }
}

pub(crate) fn pack<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    let mut ends = vec![0];
    for s in items {
        bytes.extend_from_slice(s.as_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    (bytes, ends)
}
