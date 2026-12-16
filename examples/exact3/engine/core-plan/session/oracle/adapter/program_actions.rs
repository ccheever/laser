    let mut action_cursor=[0u64;3];
    let mut body_error=None;
    let first=state.step_callbacks.len();
    loop {
        let request=port::native::ffi::cp_session_program_step(
            true, SELECT, &[], p.route_guards.len() as u64, p.actions.len() as u64,
            body_error.is_some(), &mut action_cursor,
        ).unwrap();
        let i=action_cursor[1] as usize;
        body_error=match request {
            0=>break,
            4=>session.port.declarations(p),
            5=>session.port.bodies(1,p.actions.len()),
            6=>lower(p.code(p.actions[i].body)).and_then(|steps|
                session.port.body(1,i,&steps,&mut state.step_callbacks,first)),
            7=>timers::init::<DATA>(p,lower,&mut state,&questions),
            8=>return Err(body_error.unwrap()),
            _=>panic!("invalid action request {request}"),
        }.err();
    }
