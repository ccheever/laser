pub fn encode_symbol(source: &str) -> Option<String> {
    let mut size = 512;
    loop {
        let mut view = vec![0; size];
        let mut d = vec![0; size];
        let mut rows = vec![0; size * 2];
        let mut commands = vec![0; size * 2];
        let mut dst = vec![0; size * 2];
        let n = crate::ah_k::ah_symbols_encode_symbol(
            source.as_bytes(),
            &mut view,
            &mut d,
            &mut rows,
            &mut commands,
            &mut dst,
        )
        .unwrap();
        if n == 0 {
            return None;
        }
        if n == u32::MAX - 1 {
            size *= 2;
            continue;
        }
        dst.truncate(n as usize);
        return Some(String::from_utf8(dst).unwrap());
    }
}
