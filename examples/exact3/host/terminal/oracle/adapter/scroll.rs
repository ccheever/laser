fn append_row(bytes: &mut Vec<u8>, ends: &mut Vec<u32>, text: &str, missed: u32) {
    bytes.resize(bytes.len() + text.len() + 40, 0);
    ends.push(0);
    let n = crate::k::term_vt_store(text.as_bytes(), missed, bytes, ends).unwrap();
    assert_ne!(n, u32::MAX);
    bytes.truncate(n as usize);
}
