fn longhands(row: &Attr) -> Result<Vec<(String, Expr)>, LowerError> {
    let mut parts = vec![];
    let mut label = vec![0; row.name.len().max(32)];
    let mut count = u32::MAX;
    let mut sides = Vec::new();
    loop {
        let slot = parts.len();
        let reply =
            cl_ffi::cl_styles_state_part(row.name.as_bytes(), slot as u32, count, &mut label)
                .unwrap();
        crate::tags::record("state_part");
        let value = match reply >> 32 {
            0 => return Ok(parts),
            1 => row.value.clone(),
            2 => {
                sides = shorthands::sides(&row.name, &row.value)?.unwrap_or_default();
                count = u32::try_from(sides.len()).unwrap();
                continue;
            }
            3 => shorthands::component(&row.value, &row.name, slot)?,
            4 => sides[slot].clone(),
            _ => panic!("invalid state row command"),
        };
        let name = std::str::from_utf8(&label[..reply as u32 as usize]).unwrap();
        parts.push((name.to_owned(), value));
    }
}

fn base_of(base: &[Attr], key: &str) -> Result<Option<(Expr, usize)>, LowerError> {
    let mut plan = vec![0; 3 * base.len()];
    let used = cl_ffi::cl_styles_state_base(
        &crate::lower_select_k::names(base),
        key.as_bytes(),
        &mut plan,
    )
    .unwrap();
    crate::tags::record("state_base");
    assert_ne!(used, u32::MAX);
    let mut selected = None;
    for step in plan[..used as usize].chunks_exact(3) {
        let index = step[0] as usize;
        let row = &base[index];
        let part = step[2] as usize;
        let value = match step[1] {
            1 => row.value.clone(),
            2 => shorthands::sides(&row.name, &row.value)?
                .map_or_else(|| row.value.clone(), |v| v[part].clone()),
            3 => shorthands::component(&row.value, &row.name, part)?,
            _ => panic!("invalid base row command"),
        };
        selected = Some((value, index));
    }
    Ok(selected)
}
