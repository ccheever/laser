        let mut control = [0;6];
        let prefix=plan.overflow.as_ref().map_or(0,|x|u32::try_from(x.0).unwrap());
        let mut command=k::col_reclaim_begin(plan.complete,self.reclaim_steps.into(),plan.deletes.len().try_into().unwrap(),&mut control).unwrap();
        let mut batch=None;
        let mut built=0;
        let mut failure=None;
        loop {
            let result=match command {
                1=>{
                    let action=k::col_reclaim_batch(&control,built,plan.overflow.is_some()).unwrap();
                    match action {
                        1..=4=>{
                            let progress=match action {
                                2=>Some(Operation::Put(next.key(id,generation),next.encode()?)),
                                4=>{next.cursor=plan.overflow.as_ref().unwrap().1.clone();None}
                                _=>None
                            };
                            batch=Some(deletions(&plan.deletes[..control[4] as usize],progress)?);
                            built=control[3]+1;
                            continue
                        }
                        5=>self.commit(batch.as_ref().unwrap(),durability(control[1]!=0)),
                        _=>unreachable!()
                    }
                }
                2=>self.drain_store(),
                3=>break,
                4=>return Err(failure.unwrap()),
                _=>unreachable!()
            };
            let reply=match result {Ok(())=>0,Err(Refusal::Busy)=>1,Err(Refusal::Full)=>2,Err(_)=>3};
            failure=result.err();
            if command==2 {
                command=k::col_reclaim_drain(control[3]!=0,reply).unwrap();
                if command!=0 {continue}
            }
            command=k::col_reclaim_reply(&mut control,reply,next.pressured,plan.overflow.is_some(),prefix).unwrap();
        }
        next.pressured=control[3]!=0;
        self.accept_reclaim(id,generation,next,control[0]!=0,control[5].try_into().unwrap());
