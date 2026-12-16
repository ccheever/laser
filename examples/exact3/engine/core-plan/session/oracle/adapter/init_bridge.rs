    for (i, row) in p.slots.iter().enumerate() {
        let kind=port::initializer(p,i,SECOND);
        let seed=carry.is_some();
        let mut phase=0;
        let mut reply=0;
        let mut value=None;
        let mut fault=None;
        let mut steps=None;
        let mut notes=Vec::new();
        loop {
            phase=port::native::ffi::cp_session_init_step(kind,SECOND,CARRY,seed,phase,reply).unwrap();
            reply=0;
            match phase {
                0=>break,
                1=>carry.as_deref_mut().unwrap().boot_inits.push(None),
                2=>state.graph.slots.push(Source {cell:None,value:Value::Unit}),
                3|11=>{
                    let source=if phase==3 {Value::Unit} else {value.take().unwrap()};
                    if let Err(e)=state.graph.source(core,source) {
                        fault=Some(format!("{e:?}"));
                        reply=1;
                    }
                }
                4=>{
                    value=router.clone();
                    reply=u32::from(value.is_some());
                }
                5=>{
                    value=restored_setting(p,&state,i);
                    reply=u32::from(value.is_some());
                }
                6=>match lower(p.code(row.init)) {
                    Ok(body)=>steps=Some(body),
                    Err(e)=>{fault=Some(e);reply=1;}
                }
                7=>{
                    let mut scope=Image::<DATA>::new(&state,&changes);
                    QUESTIONS
                    match evaluator(steps.as_ref().unwrap(),p,&mut scope) {
                        Ok(v)=>{value=Some(v);notes=scope.journal;}
                        Err(e)=>{fault=Some(format!("slot {i}: {e:?}"));reply=1;}
                    }
                }
                8=>journal.append(&mut notes),
                9=>reply=checker.check(p,2,row.ty,value.as_ref().unwrap()),
                10=>{
                    let init_value=value.take().unwrap();
                    CARRY_BODY
                    value=Some(carried);
                }
                12=>state.graph.slots[i].value=value.take().unwrap(),
                13=>return Err("missing route table".into()),
                14=>return Err(fault.unwrap()),
                16=>return Err(format!("slot {i} initializer violates its declared type")),
                17=>return Err(format!("slot `{}` initialized with a number that is not finite",p.str(row.name))),
                _=>panic!("invalid initializer request {phase}"),
            }
        }
    }
