pub fn sha256_revision(text:&str) -> String {
    let mut bytes=vec![0;71];
    let n=cli_k::replacements::cli_sha256_revision(text.as_bytes(),&mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
