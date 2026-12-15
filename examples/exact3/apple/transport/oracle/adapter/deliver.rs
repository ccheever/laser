    let clock=at_transfer(0,0,true).unwrap();
    match clock {1=>s.advance_live_clock(),_=>unreachable!()}
    let transfer=at_transfer(0,clock,true).unwrap();
    let owned=match transfer {2=>*Box::from_raw(reply.cast::<Reply>()),_=>unreachable!()};
    let resolve=at_transfer(0,transfer,true).unwrap();
    let engine=match resolve {3=>s.engine(),_=>unreachable!()};
    let op=at_transfer(0,resolve,engine.is_ok()).unwrap();
    let value=match op {
        4=>{
            let verdict=engine.unwrap().deliver(&(*request.cast::<Request>()).capability,owned);
            let mut bytes=[0;32];
            let n=at_verdict(verdict as u32,&mut bytes).unwrap() as usize;
            assert_eq!(at_transfer(0,op,true).unwrap(),5);
            String::from_utf8(bytes[..n].to_vec()).unwrap()
        },
        5=>engine.err().unwrap(),
        _=>unreachable!()
    };
