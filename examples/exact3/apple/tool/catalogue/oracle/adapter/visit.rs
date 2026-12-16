fn check_path(path: &Path, build: &Path, covers: &impl Fn(&Path) -> bool) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let mut current = path.to_owned();
    let mut normalized = PathBuf::new();
    let mut handles: Vec<fs::ReadDir> = Vec::new();
    let mut depth = [0];
    let mut phase = 0;
    let mut observed = None::<PathBuf>;
    let mut result = 0;
    let mut error = String::new();
    loop {
        let code = crate::at_bridge::at_audit_walk(
            phase, result, current.as_os_str().as_bytes(), normalized.as_os_str().as_bytes(),
            build.as_os_str().as_bytes(), observed.as_deref()
                .map(|p| p.as_os_str().as_bytes()).unwrap_or_default(), &mut depth,
        ).expect("K audit request");
        phase = code;
        observed = None;
        result = match code {
            1 | 3 => {
                let p = if code == 1 { &current } else { &normalized };
                observed = fs::canonicalize(p).ok();
                u32::from(observed.is_some())
            }
            2 => u32::from(covers(&normalized)),
            4 => u32::from(normalized.is_dir()),
            5 => u32::from(normalized.symlink_metadata().is_ok_and(|m| m.is_symlink())),
            7 => return Ok(()),
            8 => match normalized.read_dir() {
                Ok(entries) => { handles.push(entries); 1 }
                Err(e) => { error = e.to_string(); 0 }
            },
            10 => return Err(at_audit_diagnostic(code, &current, "").into()),
            11 => return Err(at_audit_diagnostic(code, &normalized, "").into()),
            15 | 16 => return Err(at_audit_diagnostic(code, &normalized, &error).into()),
            20 => { normalized = normalize(&current); 1 }
            21 => match handles[depth[0] as usize - 1].next() {
                None => 1,
                Some(Ok(child)) => { current = child.path(); 2 }
                Some(Err(e)) => { error = e.to_string(); 0 }
            },
            22 => { handles.pop().expect("K directory handle"); 1 }
            _ => panic!("invalid K input request {code}"),
        };
    }
}
