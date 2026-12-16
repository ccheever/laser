fn at_public_path(role: u32, base: &Path, value: &Path, pid: &[u8]) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let left = base.as_os_str().as_encoded_bytes();
    let right = value.as_os_str().as_encoded_bytes();
    let mut buf = vec![0; left.len() + right.len() + pid.len() + 96];
    let n = crate::at_bridge::at_publish_path(role, left, right, pid, &mut buf).unwrap();
    if n == -2 { return Err("prefix not found".into()); }
    assert!(n >= 0 && n as usize <= buf.len());
    buf.truncate(n as usize);
    Ok(std::ffi::OsString::from_vec(buf).into())
}

fn at_public_part(role: u32, base: &Path) -> PathBuf {
    at_public_path(role, base, Path::new(""), &[]).unwrap()
}

fn at_public_join(base: &Path, value: &Path) -> PathBuf {
    at_public_path(4, base, value, &[]).unwrap()
}

fn at_public_stamp(local: bool, key: &str) -> Vec<u8> {
    let mut buf = vec![0; key.len() + 8];
    let size = crate::at_bridge::at_publish_stamp(local, key.as_bytes(), &mut buf).unwrap();
    assert!(size >= 0 && size as usize <= buf.len());
    buf.truncate(size as usize);
    buf
}
