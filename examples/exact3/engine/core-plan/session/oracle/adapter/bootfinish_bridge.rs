        let columns=links.selected_columns::<SELECT>();
        let mut questions=Some(questions);
        let mut live_times=None;
        let mut work=None;
        let mut phase=0;
        let mut failure=None;
        loop {
            phase=port::native::ffi::cp_session_bootfinish_step(
                SELECT,DATA,false,columns.is_some(),!p.route_splits.is_empty(),
                state.live_times.is_some(),state.data.is_some(),phase,failure.is_some(),
            ).unwrap();
            match phase {
                0=>break,
                1=>(columns.unwrap().store.lines)(turn,&mut journal),
                2=>failure=splits::apply_column_styles(p,&mut state,router.as_ref(),turn,split_geom).err(),
                3=>{
                    let lt=state.live_times.as_deref().unwrap();
                    match lt.stage(turn,&mut mounted.names,state.now_ms,&lt.context) {
                        Ok((next,_))=>live_times=Some(Box::new(next)),
                        Err(e)=>failure=Some(e),
                    }
                }
                4=>match state.data.as_mut().unwrap().prepare(
                    p,turn,questions.take().unwrap(),None,&|i|data::root_reads(&state.graph,None,i),
                ) {
                    Ok(next)=>work=Some(next),
                    Err(e)=>failure=Some(e),
                },
                8=>return Err(failure.unwrap()),
                _=>panic!("invalid mount completion {phase}"),
            }
        }
