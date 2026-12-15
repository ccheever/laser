fn lo_workspace_resolution(p: &Path, kind: usize) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind};
    match kind {
        0 => Err(Error::from(ErrorKind::NotFound)),
        1 => Err(Error::new(ErrorKind::PermissionDenied, "access denied")),
        2 => Ok(PathBuf::from("/outside/a")),
        3 => {
            let mut alias = p.as_os_str().to_os_string();
            alias.push("x");
            Ok(alias.into())
        }
        4 => {
            let mut alias = p.to_path_buf();
            alias.set_file_name("cargo.toml");
            Ok(alias)
        }
        5 => Err(Error::new(ErrorKind::Other, "interrupted: time")),
        6 => Err(Error::new(ErrorKind::Other, "hidden 🦀")),
        _ => Ok(p.to_path_buf()),
    }
}

fn lo_workspace_load(kind: usize) -> Result<(), String> {
    match kind {
        7 => Err("".into()),
        8 => Err("stopped".into()),
        9 => Err("machine-limit:".into()),
        10 => Err("machine-limit".into()),
        11 => Err("interrupted".into()),
        12 => Err("budget-exceeded: child".into()),
        13 => Err("cargo metadata output: é".into()),
        14 => Err("x".repeat(256)),
        15 => Err("xinterrupted".into()),
        16 => Err("budget-exceeded".into()),
        _ => Ok(()),
    }
}
