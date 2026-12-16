fn dependency_record(file: &Path) -> Result<PathBuf> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let raw = file.as_os_str().as_bytes();
    let mut dst = vec![0; raw.len().saturating_add(64).min(u32::MAX as usize)];
    let size = crate::at_bridge::at_audit_record(raw, &mut dst).expect("K record path");
    if size < 0 {
        let n = crate::at_bridge::at_audit_record_error(size, &mut dst).expect("K record diagnostic");
        assert!(n > 0 && n as usize <= dst.len());
        dst.truncate(n as usize);
        return Err(String::from_utf8(dst).expect("diagnostic UTF-8").into());
    }
    assert!((size as usize) <= dst.len());
    dst.truncate(size as usize);
    Ok(PathBuf::from(std::ffi::OsString::from_vec(dst)))
}
