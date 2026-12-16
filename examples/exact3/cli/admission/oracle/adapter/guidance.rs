pub(super) fn platform_guidance(key: &str, preview: bool) -> Option<String> {
    let mut bytes = vec![0; 256];
    loop {
        match k::xcli_platform_guidance(preview, key.as_bytes(), &mut bytes).unwrap() {
            -1 => bytes.resize(bytes.len() * 2, 0),
            0 => return None,
            n => {
                bytes.truncate(usize::try_from(n).unwrap());
                return Some(String::from_utf8(bytes).unwrap());
            }
        }
    }
}
