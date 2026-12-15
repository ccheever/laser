fn validate_plan_args_bytes() {
    let framing = || RuntimeFault::BadArguments {
        detail: format!("pass one plan list with {} arguments", params.len()),
    };
    let arity = u32::try_from(params.len()).map_err(|_| framing())?;
    let mut cursor = [0u32; 203];
    let mut row = [0u32; 5];
    let mut name = &[][..];
    loop {
        if u32::try_from(bytes.len()).is_err() || u32::try_from(name.len()).is_err() {
            return Err(framing());
        }
        let code = crate::k::ibx_typed(bytes, arity, &mut cursor, &row, name)
            .expect("K typed frame trap");
        let index = cursor[4] as usize;
        let ty = match code {
            0 => return Ok(()),
            1 => return Err(framing()),
            2 => {
                return Err(RuntimeFault::BadArguments {
                    detail: format!("argument {} must match its declared plan type", cursor[2]),
                });
            }
            3 => params[index],
            4 => TypesId(cursor[4]),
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
