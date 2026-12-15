fn account_kept_path(base: &std::path::Path, key: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let base = base.as_os_str().as_bytes();
        let mut bytes = vec![0; base.len() + 84];
        let n = ad_bindings::ad_kept_path(base, key.as_bytes(), &mut bytes).unwrap();
        bytes.truncate(n as usize);
        (n != 0).then(|| std::ffi::OsString::from_vec(bytes).into())
    }
    #[cfg(not(unix))]
    {
        let dir = AccountDirectory::new(base, key).ok()?;
        Some(dir.path().parent()?.join("kept.exkp"))
    }
}

fn read_account_kept(base: &std::path::Path, key: &str) -> Vec<u8> {
    let Some(path) = account_kept_path(base, key) else {
        return Vec::new();
    };
    let mut job = [0; 2];
    let (mut code, mut size) = (0, 0);
    loop {
        match ad_bindings::ad_kept_io(&mut job, false, cfg!(unix), size, code).unwrap() {
            0 => return Vec::new(),
            12 => match std::fs::metadata(&path) {
                Ok(meta) => size = meta.len(),
                Err(_) => code = 1,
            },
            13 => return std::fs::read(&path).unwrap_or_default(),
            _ => unreachable!(),
        }
    }
}

fn write_account_kept(base: &std::path::Path, key: &str, bytes: &[u8]) {
    use std::{
        fs,
        io::{ErrorKind, Write},
    };
    let Some(path) = account_kept_path(base, key) else {
        return;
    };
    let parent = path.parent().unwrap();
    let mut job = [0; 2];
    let mut nonce = [0; 8];
    let mut tmp = PathBuf::new();
    let mut file = None;
    let mut code = 0;
    loop {
        let op =
            ad_bindings::ad_kept_io(&mut job, true, cfg!(unix), u64::try_from(bytes.len()).unwrap(), code).unwrap();
        code = match op {
            0 => return,
            1 => fs::create_dir_all(parent).is_err() as u32,
            2 => getrandom::fill(&mut nonce).is_err() as u32,
            3 => {
                let mut buf = [0; 48];
                let n = ad_bindings::ad_temporary(
                    std::process::id(),
                    u64::from_le_bytes(nonce),
                    job[1],
                    &mut buf,
                )
                .unwrap();
                tmp = parent.join(std::str::from_utf8(&buf[..n as usize]).unwrap());
                let mut options = fs::OpenOptions::new();
                options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
                }
                match options.open(&tmp) {
                    Ok(f) => {
                        file = Some(f);
                        0
                    }
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => 2,
                    Err(_) => 1,
                }
            }
            4 => file.as_mut().unwrap().write_all(bytes).is_err() as u32,
            5 | 11 => file.as_ref().unwrap().sync_all().is_err() as u32,
            6 | 7 => {
                drop(file.take());
                0
            }
            8 => fs::rename(&tmp, &path).is_err() as u32,
            9 => fs::remove_file(&tmp).is_err() as u32,
            10 => {
                file = fs::File::open(parent).ok();
                file.is_none() as u32
            }
            _ => unreachable!(),
        }
    }
}
