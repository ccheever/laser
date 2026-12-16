        let row=&p.derives[index];
        let ordered=state.order_members;
        let next=|phase,reply| port::native::ffi::cp_session_rootderive_step(
            SELECT,DATA,row.unsettled,ordered,index as u32,p.slots.len() as u32,phase,reply,
            if phase==1 {p.code(row.body)}else{&[]},
        ).unwrap();
        let mut call=next(0,0);
        let mut failure=None;
        let (slot,alias)=loop {
            match call as u32 {
                0=>return Ok(()),
                1=>call=next(1,0),
                2=>{
                    let page=exact_plan::bytecode::page_derive(p,index);
                    call=next(2,page.map_or(0,|r|r.resource as u64+1));
                }
                3=>{
                    let slot=SlotsId((call>>32) as u32);
                    failure=lower(p.code(row.body)).err();
                    call=next(3,u64::from(failure.is_some()));
                    if call==4 {
                        let cell=state.graph.slots[slot.0 as usize].cell;
                        call=next(4,u64::from(cell.is_some()));
                        if call==5 {
                            let derived=core.derive(Expr::Read(cell.unwrap()));
                            call=next(5,u64::from(derived.is_err()));
                            if call==13 {break (slot,Some(derived.unwrap()));}
                            failure=derived.err().map(|e|format!("{e:?}"));
                        }
                    }
                }
                6=>{
                    let deriving=(call>>32) as u32;
                    let steps=lower(p.code(row.body));
                    call=next(6,u64::from(steps.is_err()));
                    if call==14 {failure=steps.err();continue;}
                    let mut body=steps.unwrap();
                    let mut image=Image::<DATA>::new(state,changes);
                    image.questions=Some(questions);
                    image.deriving=deriving;
                    if call==7 {
                        append::lengths(p,p.code(row.body),&mut body,deriving);
                        call=next(7,0);
                    }
                    assert_eq!(call,8);
                    let result=evaluator(&body,p,&mut image);
                    call=next(8,u64::from(result.is_err()));
                    if call==14 {
                        failure=result.err().map(|e|format!("derive {}: {e:?}",p.str(row.name)));
                        continue;
                    }
                    let value=result.unwrap();
                    assert_eq!(call,9);
                    call=next(9,checker.check(p,2,row.ty,&value).into());
                    if call!=10 {continue;}
                    journal.append(&mut image.journal);
                    let reads=image.reads.finish();
                    assert_eq!(next(10,0),11);
                    let source=state.graph.source(core,value);
                    call=next(11,u64::from(source.is_err()));
                    if call==14 {failure=source.err().map(|e|format!("{e:?}"));continue;}
                    assert_eq!(call,12);
                    let slot=SlotsId(source.unwrap());
                    state.graph.subscribe(Binding{
                        target:Destination::Derive(slot,row.ty,DerivesId(index as u32)),body,reads,
                    });
                    assert_eq!(next(12,0),13);
                    break (slot,None);
                }
                14=>return Err(failure.unwrap()),
                15=>return Err(format!("derive {} violates its declared type",p.str(row.name))),
                16=>return Err(format!("derive `{}` holds a number that is not finite",p.str(row.name))),
                17=>return Err("root derive reads an owned slot".into()),
                _=>panic!("invalid derive callback {call}"),
            }
        };
