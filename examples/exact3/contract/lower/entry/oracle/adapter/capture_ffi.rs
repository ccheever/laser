pub fn cl_entry_capture(session: &mut capture::host::Session, op: u32, src: &[u8], strict: bool, dst: &mut [u8], info: &mut [u32]) -> Result<u32, capture::host::Error> {
    let out_ret = session.transfer(0, op, src, strict, dst, info)?;
    Ok(out_ret)
}
