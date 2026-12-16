        ..State::default()
    };
    let mut readers=Some(failure_readers);
    let mut facts=host_facts;
    let has_facts=facts.is_some();
    let mut phase=0;
    let mut failure=None;
    #[cfg(exact_core_no_std)]
    let accounts=false;
    #[cfg(not(exact_core_no_std))]
    let accounts=links.data.is_some_and(|d|d.accounts);
    loop {
        phase=port::native::ffi::cp_session_seed_step(
            DATA,CARRY,carry.is_some(),links.data.is_some(),has_facts,accounts,
            kept_seed.map_or(0,|s|s.entries.len() as u64),source_flags,phase,failure.is_some(),
        ).unwrap();
        match phase {
            0=>break,
            1=>{
                let provider=links.data.unwrap();
                match (provider.lower)(
                    p,lower,links.fetches,readers.take().unwrap(),&dependent_joins,
                    provider.viewport.map(|p|(p,viewport_sample)),provider.terminal_surface,provider.host_facts,
                ) {
                    Ok(book)=>state.data=Some(book),
                    Err(e)=>failure=Some(e),
                }
            }
            2|3=>{
                let mut lt=crate::live_time::LiveTimes::default();
                if phase==3 {
                    lt.context=crate::live_time::TimeContext::from_host_facts(facts.as_ref().unwrap());
                }
                state.live_times=Some(Box::new(lt));
            }
            4=>state.kept_seed=Some(Box::new(kept_seed.unwrap().clone())),
            5=>{state.data.as_mut().unwrap().replace_host_facts(facts.take().unwrap());}
            6=>{
                let seed=carry.as_deref_mut().unwrap();
                seed.boot_inits.reserve(p.slots.len());
                for id in terminal_reload::filter_open_modals(p,&seed.carry.open_modals) {
                    session.port.modal(&id,true,&mut state.open_modals);
                }
            }
            7=>{exact_core_data::terminal_reload::set_initial_terminal_surface(
                state.data.as_deref_mut().unwrap(),carry.as_deref().unwrap().carry.surface.clone(),
            );}
            #[cfg(not(exact_core_no_std))]
            8=>{let _=state.data.as_mut().unwrap().enable_accounts();}
            10=>return Err("link the declared sources".into()),
            11=>return Err(failure.unwrap()),
            _=>panic!("invalid source setup {phase}"),
        }
    }
