use crate::ct;
pub const fn compact<const N: usize>(source: &str, shorten: bool) -> ([u8; N], usize) {
    assert!(source.len() <= u32::MAX as usize && N <= u32::MAX as usize);
    let mut dst = [0; N];
    let len = ct::fx_compact(source.as_bytes(), shorten, &mut dst);
    assert!(len <= N as u64);
    (dst, len as usize)
}
pub const fn text<const N: usize>(packed: &([u8; N], usize)) -> &str {
    assert!(packed.1 <= u32::MAX as usize && N <= u32::MAX as usize);
    assert!(ct::fx_text(&packed.0, packed.1 as u32));
    match std::str::from_utf8(packed.0.split_at(packed.1).0) {
        Ok(s) => s,
        Err(_) => panic!("generated shader is UTF-8"),
    }
}
