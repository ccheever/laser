pub fn exports(source: &str) -> Result<String, String> {
    let limit = || "image export resource limit".to_owned();
    if !crate::k::aim_span(source.len() as u64).unwrap() {
        return Err(limit());
    }
    let initial = (source.len() * 2 + 128).min(u32::MAX as usize);
    let mut dst = Vec::new();
    dst.try_reserve_exact(initial).map_err(|_| limit())?;
    dst.resize(initial, 0);
    loop {
        let code = crate::k::aim_exports(source.as_bytes(), &mut dst).unwrap();
        if code >> 32 > 1 {
            return Err(limit());
        }
        let size = usize::try_from(code & u64::from(u32::MAX)).map_err(|_| limit())?;
        if size > dst.len() {
            dst.try_reserve_exact(size - dst.len())
                .map_err(|_| limit())?;
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let s = String::from_utf8(dst).unwrap();
        return if code >> 32 == 0 { Ok(s) } else { Err(s) };
    }
}
