    let s = &mut *raw.cast::<Session>();
    let mut state = at_poll(0,false).unwrap();
    assert_eq!(state,1);
    s.advance_live_clock();
    let e = s.engine().expect("transport session did not boot; recreate it with a valid plan");
    state=at_poll(state,false).unwrap();
    let mut cancelled=Vec::new().into_iter();
    let mut work=Vec::new().into_iter();
    loop {
        match state {
            0=>break,
            2=>cancelled=e.take_cancelled().into_iter().collect::<Vec<_>>().into_iter(),
            3=>abort(context,cancelled.next().unwrap()),
            4=>work=e.take_work().into_iter().collect::<Vec<_>>().into_iter(),
            5=>start(context,Box::into_raw(Box::new(work.next().unwrap())).cast()),
            _=>unreachable!(),
        }
        state=at_poll(state,cancelled.len()!=0 || work.len()!=0).unwrap();
    }
