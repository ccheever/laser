pub fn canonical_path(path: &str) -> Result<String, Refusal> {
    let mut buf = vec![0; path.len()];
    let n = st_k::st_canonical_path(path.as_bytes(), &mut buf).unwrap();
    if n == -1 {
        return Err(refusal(path, Unwritable::Path));
    }
    buf.truncate(usize::try_from(n).unwrap());
    Ok(String::from_utf8(buf).unwrap())
}
