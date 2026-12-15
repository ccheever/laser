fn selected_emit(p: &Plan, tag: u32) -> Result<String, String> {
    let bits = bridge::ffi::cl_emit_profile(tag, exact_core_plan::IMAGE_NODES).unwrap();
    let (links, data) = emit_for(
        p,
        bits & 4 != 0,
        bits & 1 != 0,
        bits & 2 != 0,
        None,
        false,
        false,
    )?;
    if bits & 8 == 0 {
        return Ok(links);
    }
    let mut dst = vec![0; links.len() + 1024];
    loop {
        let n = bridge::ffi::cl_terminal_module(links.as_bytes(), data, &mut dst).unwrap();
        if n == u32::MAX {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(n as usize);
        return Ok(String::from_utf8(dst).unwrap());
    }
}
