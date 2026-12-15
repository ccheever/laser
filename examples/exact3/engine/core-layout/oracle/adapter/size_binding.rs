#[allow(unused_mut)]
pub fn cl_sizes(owner: &mut sizes::host::Session, op: u32, txn: bool, slot: u32, gen: u32, node: u32, kind: u32, present: bool, w: u32, h: u32) -> Result<u64, LaserError> {
    let mut out_ret = owner.step(0, op, txn, slot, gen, node, kind, present, w, h).map_err(|_| LaserError::ContractViolation)?;
    Ok(out_ret)
}
