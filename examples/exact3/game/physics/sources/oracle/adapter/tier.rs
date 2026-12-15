    let start = k::ps_tick(0,true,false).unwrap();
    let attempt = match start {
        1 => Attempt::<R>::revise(w,inputs,*budget,super::SOURCE_PLANAR,|w,b,m|{
            check_binding(w,b,m,super::SOURCE_PLANAR,|e|w.get::<super::authored::Rigid>(e).map(|r|r.motion_kind))
        }),
        _ => unreachable!()
    };
    let solve=k::ps_tick(start,attempt.is_ok(),false).unwrap();
    let mut attempt = match solve {
        2=>attempt.unwrap(),
        5=>return Err(attempt.err().unwrap()),
        _=>unreachable!()
    };
    let mut terrain=super::contact_world::Terrain::new(&mut attempt);
    let result=super::source_geometry::run(w,&mut terrain);
    let publish=k::ps_tick(solve,result.is_ok(),terrain.error.is_some()).unwrap();
    match publish {
        3=>attempt.commit(w,inputs,budget),
        6=>return Err(terrain.error.unwrap()),
        7=>return Err(result.err().unwrap().into()),
        _=>unreachable!()
    }
    match k::ps_tick(publish,true,false).unwrap(){
        4=>Ok(result.unwrap()),
        _=>unreachable!()
    }
