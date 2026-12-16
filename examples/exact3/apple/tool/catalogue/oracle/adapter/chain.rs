fn at_chain_os(mut buf: Vec<u8>, size: i64) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    assert!(size >= 0 && size as usize <= buf.len());
    buf.truncate(size as usize);
    std::ffi::OsString::from_vec(buf).into()
}

impl ReadFiles {
    fn watch_config_chain(&self, path: &Path) -> std::io::Result<()> {
        use crate::at_bridge::{at_chain_step, at_chain_path, at_chain_target, at_chain_limit};
        let mut current = path.to_owned();
        let mut prefix = PathBuf::new();
        let mut state = [0u32; 2];
        let mut phase = 0;
        let mut kind = 0;
        loop {
            let raw = current.as_os_str().as_encoded_bytes();
            let action = at_chain_step(phase, kind, raw, &mut state).expect("K chain step");
            kind = 0;
            match action {
                1 => {
                    let cwd = std::env::current_dir()?;
                    let base = cwd.as_os_str().as_encoded_bytes();
                    let mut buf = vec![0; raw.len() + base.len() + 1];
                    let n = at_chain_path(1, raw, base, &mut buf).unwrap();
                    current = at_chain_os(buf, n);
                }
                2 => {
                    let part = &raw[..state[0] as usize];
                    let mut buf = vec![0; part.len()];
                    let n = at_chain_path(2, part, &[], &mut buf).unwrap();
                    prefix = at_chain_os(buf, n);
                    let meta = fs::symlink_metadata(&prefix)?.file_type();
                    kind = if meta.is_symlink() { 3 } else if meta.is_dir() { 2 } else { 1 };
                }
                3 => self.watch(&prefix)?,
                4 => self.dirs.borrow_mut().watch(&prefix)?,
                5 => self.dirs.borrow_mut().watch_symlink(&prefix)?,
                6 => {
                    let link = fs::read_link(&prefix)?;
                    let target = link.as_os_str().as_encoded_bytes();
                    let name = prefix.as_os_str().as_encoded_bytes();
                    let rest = &raw[state[0] as usize..];
                    let mut buf = vec![0; name.len() + target.len() + rest.len() + 1];
                    let n = at_chain_target(name, target, rest, &mut buf).unwrap();
                    current = at_chain_os(buf, n);
                }
                7 => return Ok(()),
                8 => {
                    let display = path.display().to_string();
                    let mut buf = vec![0; display.len() + 64];
                    let n = at_chain_limit(display.as_bytes(), &mut buf).unwrap();
                    assert!(n > 0 && n as usize <= buf.len());
                    buf.truncate(n as usize);
                    return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, String::from_utf8(buf).unwrap()));
                }
                _ => unreachable!("invalid chain request"),
            }
            phase = action;
        }
    }
}
