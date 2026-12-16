fn read_record(record: &Path, build: &Path) -> Result<String> {
    use std::os::unix::ffi::OsStrExt;
    let canonical = record.canonicalize().ok();
    let path = canonical.as_deref().map(|p| p.as_os_str().as_bytes()).unwrap_or_default();
    let code = crate::at_bridge::at_audit_visit(
        6, record.as_os_str().as_bytes(), &[], build.as_os_str().as_bytes(), path, canonical.is_some(),
    ).expect("K record request");
    match code {
        9 => fs::read_to_string(record).map_err(|e| at_audit_diagnostic(14, record, &e.to_string()).into()),
        12 => Err(at_audit_diagnostic(code, record, "").into()),
        _ => panic!("invalid K record request {code}"),
    }
}
