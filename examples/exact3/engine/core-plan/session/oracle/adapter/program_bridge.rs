    let mut body_cursor=[0u64;3];
    let mut body_error=None;
    let unsettled=p.derives.iter().map(|row|u8::from(row.unsettled)).collect::<Vec<_>>();
    loop {
        let request=port::native::ffi::cp_session_program_step(
            false, SELECT, &unsettled, p.route_guards.len() as u64, p.actions.len() as u64,
            body_error.is_some(), &mut body_cursor,
        ).unwrap();
        let i=body_cursor[1] as usize;
        body_error=match request {
            0=>break,
            1=>session.port.bodies(0,body_cursor[2] as usize),
            2=>lower(p.code(p.derives[i].body)).and_then(|steps|
                session.port.body(0,i,&steps,&mut state.step_callbacks,0)),
            3=>{
                let g=&p.route_guards[i];
                lower(p.code(g.predicate)).map(|steps| {
                    let resources=p.route_guard_resources(g).into_iter().map(|r|r as usize).collect();
                    state.route_guards.push(guards::RouteGuardSpec{
                        route:g.route.0 as usize,steps,redirect_to:g.redirect_to.0 as usize,
                        resources,hold_slot:g.hold_slot,
                    });
                })
            }
            8=>return Err(body_error.unwrap()),
            _=>panic!("invalid derive request {request}"),
        }.err();
    }
    drop(unsettled);
