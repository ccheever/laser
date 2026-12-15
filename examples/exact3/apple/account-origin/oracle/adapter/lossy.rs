pub fn lossy(bytes: &[u8]) -> String {
    let mut dst = vec![0; bytes.len() * 3];
    let n = crate::k::ao_lossy(bytes, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn header_failure() -> String {
    let mut dst = [0; 96];
    let n = crate::k::ao_header_error(&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
