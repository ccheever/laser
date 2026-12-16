fn sha(data: &[u8]) -> String {
    let mut dst = [0; 64];
    assert!(crate::ffi::t262_digest(data, &mut dst).unwrap());
    String::from_utf8(dst.to_vec()).unwrap()
}
pub fn digest(listing: &[Entry]) -> String {
    let mut bytes = Vec::new();
    for (path, size, hash) in listing {
        let start = bytes.len();
        bytes.resize(start + path.len() + hash.len() + 23, 0);
        let n =
            crate::ffi::t262_entry(path.as_bytes(), *size, hash.as_bytes(), &mut bytes[start..])
                .unwrap();
        assert_ne!(n, u32::MAX);
        bytes.truncate(start + n as usize);
    }
    sha(&bytes)
}
