pub(super) fn joined_path(dir:&Path,name:&std::ffi::OsStr)->PathBuf{
    use std::os::unix::ffi::{OsStrExt,OsStringExt};
    let (prefix,leaf)=(dir.as_os_str().as_bytes(),name.as_bytes());
    let mut raw=vec![0;prefix.len()+leaf.len()+1];
    let n=cli_k::manifest::cli_path_join(prefix,leaf,&mut raw).unwrap();
    raw.truncate(n as usize);
    std::ffi::OsString::from_vec(raw).into()
}
