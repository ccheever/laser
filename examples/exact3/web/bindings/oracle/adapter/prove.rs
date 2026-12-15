let s=plan.slot(id);
    let flags=delivered.contains(&id) as u32 | ((s.owner.is_some() as u32)<<1)
        | ((s.persist as u32)<<2) | (([plan.router,plan.locale,plan.format].contains(&Some(id)) as u32)<<3);
    let mut facts=Vec::new();
    let mut dst=[0;16];
    let mut rows=stores.iter();
    loop {
        let n=crate::web_k::web_bindings_stop_next(flags,stores.len().try_into().unwrap(),&facts,&mut dst).unwrap();
        match n {
            -10=>facts.push(match super::constants::evaluate(plan,s.init) {
                Some(Value::Number(n))=>n.to_bits(),_=>f64::NAN.to_bits()
            }),
            -11=>match sources.arms(*rows.next().unwrap()) {
                Ok([a,b])=>facts.extend([0,a.to_bits(),b.to_bits()]),
                Err(e)=>facts.extend([1+e as u64,0,0]),
            },
            -7..=-1=>return Err([Refusal::Writer,Refusal::Arms,Refusal::Delivery,Refusal::Persisted,Refusal::Instance,Refusal::Initializer,Refusal::Limit][(-1-n) as usize]),
            1..=16=>return Ok(dst[..n as usize].iter().copied().map(f64::from_bits).collect()),
            _=>panic!("invalid K proof reply {n}"),
        }
    }
