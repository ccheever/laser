pub fn cl_entry_memo(session: &mut memo::host::Session, domain: u32, key: &[u8], write: bool, value: u64, result: &mut [u64]) -> Result<u32, memo::host::Error> {
    let out_ret = session.access(0, domain, key, write, value, result)?;
    Ok(out_ret)
}
