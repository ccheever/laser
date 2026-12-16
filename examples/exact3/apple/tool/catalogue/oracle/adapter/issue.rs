fn at_audit_diagnostic(code: u32, path: &Path, error: &str) -> String {
    let display = path.display().to_string();
    let mut dst = vec![0; display.len() + error.len() + 128];
    let n = crate::at_bridge::at_audit_issue(code, display.as_bytes(), error.as_bytes(), &mut dst)
        .expect("K audit diagnostic");
    assert!(n > 0 && n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).expect("K audit diagnostic UTF-8")
}
