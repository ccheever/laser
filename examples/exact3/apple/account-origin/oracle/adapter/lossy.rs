pub fn lossy(mut bytes: &[u8]) -> String {
    let mut dst = Vec::with_capacity(bytes.len());
    loop {
        let chunk = if bytes.len() > 1 << 20 {
            let page = &bytes[..1 << 20];
            &page[..crate::k::ao_text_end(page).unwrap() as usize]
        } else {
            bytes
        };
        let start = dst.len();
        dst.resize(start + 3 * chunk.len(), 0);
        let n = crate::k::ao_lossy(chunk, &mut dst[start..]).unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(start + n as usize);
        bytes = &bytes[chunk.len()..];
        if bytes.is_empty() {
            break;
        }
    }
    String::from_utf8(dst).unwrap()
}
fn header_failure() -> String {
    let mut dst = [0; 96];
    let n = crate::k::ao_header_error(&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
