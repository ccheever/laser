pub(super) fn root_manifest_input(bytes: &[u8]) -> Result<String> {
    let limit = u32::MAX as usize;
    let mut words = vec![0u32; bytes.len().saturating_add(32).min(limit)];
    let mut text = vec![0u8; bytes.len().saturating_add(512).min(limit)];
    let mut dst = vec![0u8; bytes.len().saturating_add(512).min(limit)];
    loop {
        let n = crate::at_bridge::at_catalogue_manifest(bytes, &mut words, &mut text, &mut dst)
            .expect("K manifest projection");
        if n == -4294967297 {
            let count = words.len().saturating_mul(2).min(limit);
            let capacity = text.len().saturating_mul(2).min(limit);
            if count == words.len() && capacity == text.len() {
                return Err("manifest exceeds TOML tape capacity".into());
            }
            words.resize(count, 0);
            text.resize(capacity, 0);
            continue;
        }
        let size = usize::try_from(n.unsigned_abs()).expect("K manifest length");
        if size > dst.len() {
            dst.resize(size, 0);
            continue;
        }
        dst.truncate(size);
        let s = String::from_utf8(dst).expect("K manifest UTF-8");
        return if n < 0 { Err(s.into()) } else { Ok(s) };
    }
}
