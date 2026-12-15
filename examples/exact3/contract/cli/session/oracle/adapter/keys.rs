use session_bindings::ffi as k;

pub(crate) fn contract_key(path: &Path) -> PathBuf {
    let canonical = path.canonicalize();
    let error = match &canonical {
        Ok(_) => 0,
        Err(e) if e.kind() == io::ErrorKind::NotFound => 1,
        Err(_) => 2,
    };
    let joined = if error == 1 {
        missing_file_key(path)
    } else {
        None
    };
    let key = if joined.is_some() { 2 } else { u32::MAX };
    let id = k::cli_contract_key(0, 1, error, key, joined.is_some(), joined.is_some()).unwrap();
    match id {
        0 => path.to_owned(),
        1 => canonical.unwrap(),
        2 => joined.unwrap(),
        _ => unreachable!(),
    }
}

pub(crate) fn missing_file_key(path: &Path) -> Option<PathBuf> {
    let absent = fs::symlink_metadata(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound);
    let mut directory = false;
    let mut joined = None;
    if absent {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if let Some((dir, name)) = parent.canonicalize().ok().zip(path.file_name()) {
            directory = dir.is_dir();
            joined = Some(dir.join(name));
        }
    }
    let id = k::cli_missing_file_key(
        absent,
        directory,
        if joined.is_some() { 0 } else { u32::MAX },
    )
    .unwrap();
    if id == 0 { joined } else { None }
}

pub(crate) fn design_key(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().ok();
    let joined = if canonical.is_none() {
        path.parent()
            .zip(path.file_name())
            .and_then(|(p, n)| p.canonicalize().ok().map(|p| p.join(n)))
    } else {
        None
    };
    let id = k::cli_design_key(
        0,
        if canonical.is_some() { 1 } else { u32::MAX },
        if joined.is_some() { 2 } else { u32::MAX },
    )
    .unwrap();
    match id {
        0 => path.to_owned(),
        1 => canonical.unwrap(),
        2 => joined.unwrap(),
        _ => unreachable!(),
    }
}
