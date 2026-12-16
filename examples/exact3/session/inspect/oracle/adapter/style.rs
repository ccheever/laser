mod trace;
fn check_link(source: &str, start: u32, end: u32) -> Result<(), String> {
    let n = k::ses_inspect_link_status(source.as_bytes(), start, end).unwrap();
    if n < 0 {
        return Err(inspect_string(|buf| k::ses_inspect_trace_error(n, buf)));
    }
    Ok(())
}
fn text(trace: &StyleTrace, app: &Path) -> Result<String, String> {
    let src = trace::project(trace, app, Some(check_link))?;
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
