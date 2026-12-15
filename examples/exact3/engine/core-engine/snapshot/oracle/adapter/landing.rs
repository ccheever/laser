        use snapshot_abi::harness as k;
        let now=self.now_ms();
        let mut batch=[0;10];
        let mut handles=vec![];
        let mut pool=vec![];
        let mut verdict=Verdict::Accepted;
        let origin=self.window.webpage_origin.clone();
        loop {
            let due=self.session.as_ref().and_then(Session::due);
            let (at,tag,head)=match due {
                Some((at,exact_core_plan::Due::Then(i)))=>(at,0,i as u32),
                Some((at,exact_core_plan::Due::Queue(i)))=>(at,1,i as u32),
                _=>(now,2,0)
            };
            match k::ce_land_due_now(&mut batch,due.is_some(),tag,head,at,now).unwrap() {
                0=>break,
                3=>(),
                _=>unreachable!()
            }
            let attempt=batch[1];
            let session=self.session.as_mut().unwrap();
            let index=self.log.forgotten+self.log.turns.len() as u64;
            let (slots,mut error)=match session.run_due_at(false,now) {
                Ok(slots)=>(slots,None),
                Err(e)=>(vec![],Some(e)),
            };
            let effects=k::ce_snapshot_due_effects(tag,error.is_none(),ROUTES,
                self.plan.router.is_some_and(|s|slots.contains(&s))).unwrap();
            let routed=effects&1!=0;
            let mut writes=vec![];
            let mut action=None;
            let mut reset=false;
            let mut ids=vec![];
            let mut cursor=[0;2];
            let mut op=0;
            loop {
                op=k::ce_snapshot_due_next(&mut cursor,effects,op).unwrap();
                match op {
                    0=>break,
                    1=>{ routing::reproject::<DATA,ROUTES,SELECT>(&self.plan,session,
                        self.window.split_geometry(),&mut self.url,&mut self.view.entries,&self.view.covered); }
                    2=>{
                        let (did_reset,opened)=Self::collect_window_commit(session,origin.as_deref());
                        reset=did_reset;
                        for item in opened {
                            ids.push(pool.len() as u32);
                            pool.push(Some(item));
                        }
                    }
                    3=>self.view.status.changed(routed),
                    4=>writes=slots.iter().map(|&id|journal::write(&self.plan,id,
                        session.slot(id).expect("committed slot"))).collect(),
                    5=>action=self.plan.mutations[head as usize].then,
                    6=>{
                        let (reason,v)=refusal::Reason::delivery(action,error.take().unwrap());
                        self.log.refused.push((index,reason));
                        verdict=v;
                    }
                    7=>journal::record_with_arrival(&mut self.log.turns,index,&self.url,
                        Cause::Event(Event::Clock{by_ms:Some(0.)}),verdict,std::mem::take(&mut writes),
                        session.take_work_events(),None),
                    _=>unreachable!()
                }
            }
            handles.resize(pool.len(),0);
            let outcome=k::ce_snapshot_landed(&mut batch,attempt,u32::from(verdict!=Verdict::Accepted),
                routed,reset,&ids,&mut handles).unwrap();
            assert!(matches!(outcome,0|5));
        }
        let opened=handles.into_iter().map(|i|pool[i as usize].take().unwrap()).collect();
        self.apply_window_commit(batch[2]!=0,batch[3]!=0,opened);
        (verdict,(batch[5]!=0).then_some(batch[6] as usize))
