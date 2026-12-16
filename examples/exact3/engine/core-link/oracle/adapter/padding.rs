    let mut state = [0;3];
    let mut reply = 0;
    let mut pending = None;
    loop {
        match crate::bridge::ffi::cl_padding_step(binding.id.into(), plan.code(binding.expr), reply, &mut state).unwrap() {
            0 => return Some(()),
            1 => {
                let v = Value::str(plan.str(exact_plan::StrId(state[1])));
                let d = parse(plan,binding,&v);
                reply = match &d {
                    Some(Declaration::Set(StyleValue::Math(_))) => 1,
                    Some(Declaration::Set(StyleValue::Inset(_))) => 2,
                    _ => 0,
                };
                pending = d.map(|d| (v,d));
            }
            2 => {
                let (v,d) = pending.take().unwrap();
                reply = u32::from(arm(&v,d).is_some());
            }
            3 => return None,
            _ => panic!("invalid padding cursor"),
        }
    }
