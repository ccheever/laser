pub(crate) use driver_ffi::ffi as k;
type Query =
    fn(&[u32], &[u8], &[u8], &[u8], &[u8], &mut [u32], &mut [u8]) -> Result<u64, k::LaserError>;
pub(crate) fn ask(f: Query, p: &[u32], a: &[u8], b: &str, c: &str, d: &[u8]) -> (u32, Vec<u8>) {
    let mut dst = vec![0; 256];
    let mut h = vec![0; 64];
    loop {
        let r = f(p, a, b.as_bytes(), c.as_bytes(), d, &mut h, &mut dst).unwrap();
        if r == u64::MAX {
            h.resize(h.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert!(r as u32 as usize <= dst.len());
        dst.truncate(r as u32 as usize);
        return ((r >> 32) as u32, dst);
    }
}

pub(crate) fn text(f: Query, p: &[u32], a: &str, b: &str, c: &str, d: &str) -> (u32, String) {
    let (code, bytes) = ask(f, p, a.as_bytes(), b, c, d.as_bytes());
    (code, String::from_utf8(bytes).unwrap())
}

pub(crate) fn word(f: Query, p: &[u32], s: &str) -> u32 {
    let r = f(p, s.as_bytes(), &[], &[], &[], &mut [], &mut []).unwrap();
    assert_eq!(r as u32, 0);
    (r >> 32) as u32
}
pub(crate) fn stack(p: &[u32]) -> u32 {
    word(k::ct_driver_stack, p, "")
}
pub(crate) fn cells(data: &[u8]) -> impl Iterator<Item = u32> + '_ {
    data.chunks_exact(4)
        .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
}
