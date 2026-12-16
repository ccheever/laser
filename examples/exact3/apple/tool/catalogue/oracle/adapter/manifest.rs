pub(super) fn root_manifest_input(bytes: &[u8]) -> Result<String> {
    let mut words = vec![0u32; 16 * (bytes.len() + 2)];
    let mut text = vec![0u8; bytes.len() + 512];
    let mut dst = vec![0u8; bytes.len() + 512];
    loop {
        let n = crate::at_bridge::at_catalogue_manifest(bytes, &mut words, &mut text, &mut dst)
            .expect("K manifest projection");
        if n == -4294967297 {
            words.resize(words.len() * 2, 0);
            text.resize(text.len() * 2, 0);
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
