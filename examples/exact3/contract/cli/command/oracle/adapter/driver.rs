fn driver() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    use std::ffi::OsStr;
    let env=["EXACT_TS_TOOLS_DIR","XDG_CACHE_HOME","HOME","USERPROFILE"].map(std::env::var_os);
    let [tools,xdg,home,profile]=env.each_ref().map(|s|s.as_deref().unwrap_or_default().as_bytes());
    let mut dst=vec![0;256];
    loop {
        let n=crate::k_ts_path::cli_command_ts_path(tools,xdg,home,profile,
            env[1].is_some(),env[2].is_some(),env[3].is_some(),&mut dst).unwrap();
        if n==-2 {return None;}
        if n>=0 {
            let path=Path::new(OsStr::from_bytes(&dst[..n as usize])).canonicalize().ok()?;
            return path.is_file().then_some(path);
        }
        let next=dst.len().saturating_mul(2).min(u32::MAX as usize);
        if next==dst.len() {return None;}
        dst.resize(next,0);
    }
}
