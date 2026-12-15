    use exact_js_value::PlanShapes;
    let invalid = || EventError::ControlPayload("invalid typed view event".into());
    let mut names = Vec::new();
    let mut descriptors = Vec::new();
    let handlers = p.node(site).handlers;
    for id in handlers.iter() {
        let h = p.handler(id);
        let offset = u32::try_from(names.len()).map_err(|_| invalid())?;
        if let Some(name) = p.view_event_name(h) {
            names.extend_from_slice(name.as_bytes());
            descriptors.extend([offset, u32::try_from(name.len()).map_err(|_| invalid())?, p.action(h.action).params.len]);
        } else {
            descriptors.extend([offset, u32::MAX, 0]);
        }
    }
    crate::count32(text.len()).map_err(|_| invalid())?;
    let mut spans = vec![0; text.len()];
    let selected =
        regions_k::ffi::cr_named_event(text.as_bytes(), &names, &descriptors, &mut spans).unwrap();
    if selected == -2 {
        return Err(EventError::MissingHandler(EventKind::Message));
    }
    let row = u32::try_from(selected).map_err(|_| invalid())?;
    let h = p.handler(exact_plan::HandlersId(handlers.start + row));
    let mut shapes = PlanShapes::new(p);
    let mut types = Vec::new();
    let mut fields = Vec::new();
    let mut keys = Vec::new();
    use exact_plan::TypeKind::*;
    for t in p.types.iter() {
        let code = match t.kind {
            Number => 1,
            Bool => 2,
            String => 3,
            Unit => 4,
            Option => 5,
            List => 6,
            Record => 7,
        };
        types.extend([
            code,
            t.elem.map_or(u32::MAX, |e| e.0),
            t.fields.start,
            t.fields.len,
        ]);
    }
    for f in p.fields.iter() {
        let name = p.strings.get(f.name.0 as usize).unwrap_or("");
        fields.extend([f.ty.0, u32::try_from(keys.len()).map_err(|_| invalid())?, u32::try_from(name.len()).map_err(|_| invalid())?]);
        keys.extend_from_slice(name.as_bytes());
    }
    let mut values = Vec::new();
    let params = p.action(h.action).params;
    loop {
        let i = values.len();
        let next = regions_k::ffi::cr_program(params.start, params.len, u32::try_from(i).map_err(|_| invalid())?, true).unwrap();
        if next == 0 {
            return Ok((h.action, values));
        }
        let ty = p.params[(next - 1) as usize].ty;
        // PlanShapes checks the type DAG, including unreachable option
        // children. K reads the corresponding projected plan rows.
        shapes.shape(ty).map_err(|_| invalid())?;
        let arg = &text.as_bytes()[spans[2 * i] as usize..spans[2 * i + 1] as usize];
        let mut stack = [0; 261];
        let mut number = [0; 1];
        let mut bytes = vec![0; arg.len()];
        let mut json = vec![0; crate::extent(arg.len(), 8, 32).map_err(|_| invalid())? as usize];
        let mut tape = vec![0; arg.len()];
        let size = regions_k::ffi::cr_prepare(arg, ty.0, &mut tape, &mut json, &mut stack).unwrap();
        json.truncate(usize::try_from(size).map_err(|_| invalid())?);
        let mut staged = Vec::new();
        loop {
            let op = regions_k::ffi::cr_argument(
                &json,
                &types,
                &fields,
                &keys,
                &mut stack,
                &mut number,
                &mut bytes,
            )
            .unwrap();
            let n = number[0] as usize;
            let value = match op {
                1 => Value::Number(f64::from_bits(number[0])),
                2 => Value::Bool(n != 0),
                3 => Value::str(core::str::from_utf8(&bytes[..n]).unwrap()),
                4 => Value::Unit,
                5 => Value::Option(None),
                6 => Value::Option(Some(alloc::rc::Rc::new(staged.pop().unwrap()))),
                7 => Value::list(staged.split_off(staged.len() - n)),
                8 => Value::record(staged.split_off(staged.len() - n)),
                9 => {
                    values.push(staged.pop().unwrap());
                    break;
                }
                _ => return Err(invalid()),
            };
            staged.push(value);
        }
    }
}
