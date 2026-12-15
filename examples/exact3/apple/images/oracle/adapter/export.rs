pub fn exports(source: &str) -> Result<String, String> {
    let mut dst = vec![0; source.len().saturating_mul(2).saturating_add(128)];
    loop {
        let code = crate::k::aim_exports(source.as_bytes(), &mut dst).unwrap();
        assert!(code >> 32 <= 1, "image export resource limit");
        let size = code as u32 as usize;
        if size > dst.len() {
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let s = String::from_utf8(dst).unwrap();
        return if code >> 32 == 0 { Ok(s) } else { Err(s) };
    }
}
