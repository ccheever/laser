pub fn compile_layout_plan(
    v1: &[u8],
    table: &OpcodeTable,
    nodes: &[LayoutDescriptor<'_>],
) -> Result<Vec<u8>, CoreFault> {
    PlanLoader::load(v1, table)?;
    let kinds = nodes.iter().map(|n| n.kind as u32).collect::<Vec<_>>();
    let mut dst = Vec::new();
    let prefix = v1.len().checked_add(4).ok_or(CoreFault::OutOfBounds)?;
    dst.try_reserve_exact(prefix)?;
    dst.resize(prefix, 0);
    let status = core_k::core_vm_extend(v1, &kinds, &mut dst).unwrap();
    if status != 0 {
        return Err(super::k_fault(status));
    }
    let version = (dst[prefix - 1] - b'0') as u32;
    for (i, node) in nodes.iter().enumerate() {
        let style = node.style.encode()?;
        let n = u32::try_from(style.len())
            .ok()
            .and_then(|n| n.checked_add(88))
            .ok_or(CoreFault::OutOfBounds)?;
        dst.try_reserve(n as usize + 4)?;
        dst.extend_from_slice(&n.to_le_bytes());
        let at = dst.len();
        dst.resize(at + n as usize, 0);
        let status = core_k::core_vm_record(
            &kinds,
            i as u32,
            node.parent.unwrap_or(u32::MAX),
            version,
            node.space.width,
            node.space.height,
            &style,
            &mut dst[at..],
        )
        .unwrap();
        if status != 0 {
            return Err(super::k_fault(status));
        }
    }
    Ok(dst)
}
pub fn compile_text_layout(
    texts: &[&str],
    constants: &[usize],
    nodes: &[LayoutDescriptor<'_>],
) -> Result<Vec<u8>, CoreFault> {
    if constants.len() != nodes.len() {
        return Err(CoreFault::InvalidPlan);
    }
    let mut text = Vec::new();
    let mut lengths = Vec::new();
    for t in texts {
        lengths.push(u32::try_from(t.len()).map_err(|_| CoreFault::OutOfBounds)?);
        text.try_reserve(t.len())?;
        text.extend_from_slice(t.as_bytes());
    }
    let indices = constants.iter().map(|&i| i as u64).collect::<Vec<_>>();
    let total = u32::try_from(20 + text.len() + lengths.len() * 5 + indices.len() * 11)
        .map_err(|_| CoreFault::OutOfBounds)?;
    let mut v1 = Vec::new();
    v1.try_reserve_exact(total as usize)?;
    v1.resize(total as usize, 0);
    let status = core_k::core_vm_text(&text, &lengths, &indices, &mut v1).unwrap();
    if status != 0 {
        return Err(super::k_fault(status));
    }
    compile_layout_plan(&v1, &super::text_opcode_table(), nodes)
}
