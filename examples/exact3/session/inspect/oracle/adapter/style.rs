mod trace;
fn text(trace: &StyleTrace, app: &Path) -> Result<String, String> {
    let src = trace::project(trace, app)?;
    let mut dst = vec![0; 256];
    loop {
        let n = k::ses_style_read(&src, &mut dst).unwrap();
        match n {
            -1 => dst.resize(dst.len() * 2, 0),
            n if n < 0 => return Err(inspect_string(|buf| k::ses_inspect_trace_error(n, buf))),
            n => {
                dst.truncate(n as usize);
                return Ok(String::from_utf8(dst).unwrap());
            }
        }
    }
}
