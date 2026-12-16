pub(super) fn normalize(path: &Path) -> PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let raw = path.as_os_str().as_bytes();
    let mut dst = vec![0; raw.len()];
    let n = crate::at_bridge::at_audit_normalize(raw, &mut dst).expect("K normalized path");
    dst.truncate(usize::try_from(n).expect("K path length"));
    PathBuf::from(std::ffi::OsString::from_vec(dst))
}
