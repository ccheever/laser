pub fn why(site: &Path, element: &str) -> Result<Range, String> {
    let leaf = crate::diagnostic::bytes(|dst| k::web_records_source_message(0, b"", 0, dst));
    let path = site.join(std::ffi::OsStr::from_bytes(&leaf));
    let (ok, data) = crate::diagnostic::Effects::new(2).read(&path);
    let mut status = [0];
    let mut dst = vec![0; data.len() + element.len() + 256];
    let n = k::web_why(&data, element.as_bytes(), ok, &mut status, &mut dst).unwrap();
    if n == -3 {
        return Err("Invalid provenance schema".into());
    }
    dst.truncate(usize::try_from(n).unwrap());
    if status[0] != 0 {
        return Err(String::from_utf8(dst).unwrap());
    }
    Ok(crate::diagnostic::range(&dst))
}
