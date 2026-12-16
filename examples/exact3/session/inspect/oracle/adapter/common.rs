use inspect_k::ffi as k;

fn inspect_string(mut render: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = render(&mut dst).expect("inspection trap");
        if n == -1 {
            inspect_grow(&mut dst);
            continue;
        }
        assert!(n >= 0 && n as usize <= dst.len());
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}

fn inspect_grow(buf: &mut Vec<u8>) {
    let next = buf.len().saturating_mul(2).min(u32::MAX as usize);
    assert!(next > buf.len(), "inspection result exceeds one ABI slice");
    buf.resize(next, 0);
}
