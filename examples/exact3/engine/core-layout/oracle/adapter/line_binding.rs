#[allow(unused_mut)]
pub fn cl_lines(owner: &mut lines::host::Session, op: u32, txn: bool, slot: u32, gen: u32, id: u32) -> Result<u64, LaserError> {
    let mut out_ret = owner.step(0, op, txn, slot, gen, id).map_err(|_| LaserError::ContractViolation)?;
    Ok(out_ret)
}
