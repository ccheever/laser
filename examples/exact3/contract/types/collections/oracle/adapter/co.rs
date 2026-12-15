pub(crate) use collections_ffi::ffi as k;
type Query = fn(&[u32], &[u8], &[u8], &[u8], &[u8], &mut [u8]) -> Result<u64, k::LaserError>;
pub(crate) fn ask(f: Query, p: &[u32], a: &str, b: &str, c: &str, d: &str) -> (u32, String) {
    let mut dst = vec![0; 256];
    loop {
        let word = f(
            p,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            d.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(word as u32 as usize);
        return ((word >> 32) as u32, String::from_utf8(dst).unwrap());
    }
}
type Plan =
    fn(&[u32], &[u8], &[u8], &[u8], &[u8], &mut [u32], &mut [u8]) -> Result<u64, k::LaserError>;
pub(crate) fn plan(f: Plan, p: &[u32], a: &str) -> (u32, Vec<u8>) {
    let mut h = vec![0; p.len()];
    let mut dst = vec![0; 256];
    loop {
        let word = f(p, a.as_bytes(), &[], &[], &[], &mut h, &mut dst).unwrap();
        if word == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            h.resize(h.len() * 2, 0);
            continue;
        }
        dst.truncate(word as u32 as usize);
        return ((word >> 32) as u32, dst);
    }
}
