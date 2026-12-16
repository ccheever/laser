pub(super) fn check_build_environment(data: &str) -> Result<()> {
    let mut dst = Vec::new();
    loop {
        let n = crate::at_bridge::at_audit_environment(data.as_bytes(), &mut dst)
            .expect("K build environment");
        if n == 0 { return Ok(()); }
        if n < 0 {
            dst.resize(usize::try_from(-n).expect("K diagnostic length"), 0);
            continue;
        }
        dst.truncate(n as usize);
        return Err(String::from_utf8(dst).expect("K diagnostic UTF-8").into());
    }
}
