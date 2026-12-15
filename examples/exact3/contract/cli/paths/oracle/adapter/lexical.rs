pub(crate) fn lexical(path: &Path) -> PathBuf {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let raw = path.as_os_str().as_bytes();
    let mut dst = vec![0; raw.len()];
    let n = cli_k::cli_lexical(raw, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    std::ffi::OsString::from_vec(dst).into()
}
