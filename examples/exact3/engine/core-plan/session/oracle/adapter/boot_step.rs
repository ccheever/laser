    let (vertices, cut) = if state.route_guards.is_empty() {
        (root_order.into_iter().map(|id| id as u64).collect(), u64::MAX)
    } else {
        let resources = guards::guard_resources_set(&state.route_guards);
        let router = p.router.map(|s| s.0);
        let hold = guards::hold_slot(&state.route_guards).map(|s| s.0);
        let (ordered, cut) = port::boot_order(p, DATA, router, hold, &resources, root_order);
        (ordered, cut as u64)
    };
    let mut cursor = [0u64; 4];
    let mut reply = 0;
    let mut fault = None;
    let mut matched = None;
    loop {
        let request = port::native::ffi::cp_session_boot_step(
            DATA, kept_seed.is_some(), CARRY && carry.is_some(),
            p.derives.len() as u64, cut, &vertices, reply, &mut cursor,
        ).unwrap();
        let index = usize::try_from(cursor[2]).unwrap();
        reply = 1;
        match request {
            1 => fault = guards::enforce_boot::<DATA>(p, &mut state).err(),
            2 => fault = eval_root_derive(
                index, p, core, &mut state, &changes, &questions, &mut journal,
            ).err(),
            3 => {
                fault = data::boot_question::<SELECT>(
                    p, &mut state, &changes, &mut questions, index,
                ).err();
                if matches!(questions.get(&index), Some(exact_core_data::Question::Ask { .. })) {
                    reply = 2;
                }
            }
            4 | 6 => {
                let Some(exact_core_data::Question::Ask { args, .. }) = questions.get(&index)
                    else { unreachable!() };
                matched = match request {
                    4 => kept_seed.unwrap().match_resource(p, index, args),
                    _ => terminal_reload::match_carried_resource(
                        carry.as_ref().unwrap().carry, p, index, args,
                    ).cloned(),
                };
                if matched.is_some() {
                    reply = 2;
                }
            }
            5 | 7 => {
                let cell = exact_core_data::cell(p, index, exact_core_eval::ResourcePart::Value);
                state.graph.slots[cell].value = matched.take().unwrap();
                if request == 7 {
                    carry.as_deref_mut().unwrap().report.carried_resources += 1;
                }
            }
            9 => break,
            10 => return Err(fault.unwrap()),
            code => panic!("invalid root boot request {code}"),
        }
        if fault.is_some() {
            reply = 3;
        }
    }
