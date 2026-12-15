        let (dir,mut bytes)=match self {Self::Given(b)=>(None,b),Self::Store(dir)=>(dir,None)};
        let mut store:Option<SaveStore>=None;
        let mut failure=None;
        let mut op=0;
        loop {
            op=k::aw_kept(op,dir.is_some(),failure.is_none()).unwrap();
            match op {
                1=>match SaveStore::open(dir.as_deref().unwrap(),surface) {
                    Ok(value)=>store=Some(value),
                    Err(why)=>failure=Some(why),
                },
                2=>match store.as_ref().unwrap().load() {
                    Ok(value)=>bytes=value,
                    Err(why)=>failure=Some(why),
                },
                3=>return Ok((store,bytes)),
                4=>return Err(failure.unwrap()),
                _=>unreachable!(),
            }
        }
