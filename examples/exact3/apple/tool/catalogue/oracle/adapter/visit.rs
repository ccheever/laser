fn check_path(path: &Path, build: &Path, covers: &impl Fn(&Path) -> bool) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let normalized = normalize(path);
    let bytes = |p: &Path| p.as_os_str().as_bytes().to_vec();
    let mut phase = 0;
    let mut observed = None;
    let mut ok = false;
    loop {
        let code = crate::at_bridge::at_audit_visit(
            phase, path.as_os_str().as_bytes(), normalized.as_os_str().as_bytes(),
            build.as_os_str().as_bytes(), observed.as_deref().unwrap_or_default(), ok,
        ).expect("K audit request");
        phase = code;
        observed = None;
        ok = match code {
            1 | 3 => {
                let p = if code == 1 { path } else { &normalized };
                observed = fs::canonicalize(p).ok().map(|p| bytes(&p));
                observed.is_some()
            }
            2 => covers(&normalized),
            4 => normalized.is_dir(),
            5 => normalized.symlink_metadata().is_ok_and(|m| m.is_symlink()),
            7 => return Ok(()),
            8 => {
                let entries = normalized.read_dir().map_err(|e| at_audit_diagnostic(15, path, &e.to_string()))?;
                for entry in entries {
                    let entry = entry.map_err(|e| at_audit_diagnostic(16, path, &e.to_string()))?;
                    check_path(&entry.path(), build, covers)?;
                }
                return Ok(());
            }
            10 => return Err(at_audit_diagnostic(code, path, "").into()),
            11 => return Err(at_audit_diagnostic(code, &normalized, "").into()),
            _ => panic!("invalid K input request {code}"),
        };
    }
}
