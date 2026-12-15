fn missing_file_key(p: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    let mut parent = PathBuf::new();
    let mut state = [0; 2];
    let mut yes = false;
    let mut dst = Vec::new();
    loop {
        let path = p.as_os_str().as_bytes();
        let reply = parent.as_os_str().as_bytes();
        dst.resize(path.len() + reply.len() + 1, 0);
        let step = cli_k::cli_missing(path, reply, yes, &mut state, &mut dst).unwrap();
        let target = Path::new(std::ffi::OsStr::from_bytes(&dst[..state[1] as usize]));
        yes = match step {
            0 => return None,
            1 => std::fs::symlink_metadata(target)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
            2 => match target.canonicalize() {
                Ok(value) => {
                    parent = value;
                    true
                }
                Err(_) => false,
            },
            3 => target.is_dir(),
            4 => return Some(target.to_owned()),
            _ => unreachable!(),
        };
    }
}
