pub fn list(n: usize, changed: bool) -> Vec<u8> {
    const WINDOW: usize = 16384;
    let mut dst = Vec::new();
    let mut start = 0;
    loop {
        let count = (n - start).min(WINDOW);
        let offset = dst.len();
        dst.resize(offset + 66 * count + 2, 0);
        let len = if n <= WINDOW {
            crate::k::ec_bodies(count as u32, changed as u32, &mut dst)
        } else {
            crate::k::cc_list_part(
                start as u64,
                n as u64,
                count as u32,
                changed,
                &mut dst[offset..],
            )
        }
        .unwrap();
        assert_ne!(len, u32::MAX);
        dst.truncate(offset + len as usize);
        start += count;
        if start == n {
            return dst;
        }
    }
}
