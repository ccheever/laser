    let mut c=Cursor::default();
    c.plan(r,Self::ID,Self::FIELDS)?;
    let (mut receipt,mut binding,mut motion,mut slots)=(None,None,None,None);
    let mut phase=0;
    loop {
        phase=k::ps_field(phase,true).unwrap();
        let result=match phase {
            1=>c.field(r).map(|v|receipt=Some(v)),
            2=>c.field(r).map(|v|binding=Some(v)),
            3=>c.field(r).map(|v|motion=Some(v)),
            4=>c.field(r).map(|v|slots=Some(v)),
            5=>break,
            _=>unreachable!()
        };
        if let Err(e)=result {
            assert_eq!(k::ps_field(phase,false).unwrap(),0);
            return Err(e);
        }
    }
    c.finish(r);
    Ok(Self{receipt:receipt.unwrap(),binding:binding.unwrap(),motion:motion.unwrap(),slots:slots.unwrap()})
