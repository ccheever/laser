    let mut live_times=live_times;
    let mut work=work;
    let mut phase=0;
    loop {
        phase=port::native::ffi::cp_session_bootfinish_step(
            SELECT,DATA,true,false,false,live_times.is_some(),work.is_some(),phase,false,
        ).unwrap();
        match phase {
            0=>break,
            5=>state.live_times=live_times.take(),
            6=>state.data.as_mut().unwrap().install(work.take().unwrap(),state.now_ms),
            7=>delivered::named(&mut state,p,links.property_mask),
            _=>panic!("invalid mount installation {phase}"),
        }
    }
