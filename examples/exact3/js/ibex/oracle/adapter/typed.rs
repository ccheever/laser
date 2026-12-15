fn validate_plan_args_bytes() {
    let mut cursor = [0u32; 203];
    let mut row = [0u32; 5];
    let mut name = &[][..];
    loop {
        let code =
            crate::k::ibx_typed(bytes, params.len() as u32, &mut cursor, &row, name).unwrap();
        let index = cursor[4] as usize;
        let ty = match code {
            0 => return Ok(()),
            1 => {
                return Err(RuntimeFault::BadArguments {
                    detail: format!("pass one plan list with {} arguments", params.len()),
                });
            }
            2 => {
                return Err(RuntimeFault::BadArguments {
                    detail: format!("argument {} must match its declared plan type", cursor[2]),
                });
            }
            3 => params[index],
            4 => TypesId(index as u32),
            5 => plan.fields[index].ty,
            6 => {
                name = plan.str(plan.fields[index].name).as_bytes();
                continue;
            }
            _ => unreachable!(),
        };
        let data = plan.type_(ty);
        row = [
            data.kind as u32,
            data.elem.map_or(u32::MAX, |id| id.0),
            data.fields.start,
            data.fields.len,
            plan.list_maximum(ty).map_or(0, |v| v.get()),
        ];
    }
}
