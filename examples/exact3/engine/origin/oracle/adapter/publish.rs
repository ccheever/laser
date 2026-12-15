        let mut backup=None;
        let mut owed=None;
        let mut phase=0;
        let mut verdict=Verdict::Ended;
        let Some(hook_rc)=self.hook.as_ref().cloned() else {return verdict};
        loop {
            match k::eo_publish(phase,true,verdict==Verdict::Accepted).unwrap() {
                1=>{
                    let writes=hook_rc.borrow_mut().state.begin_publish();
                    backup=Some(writes.clone());
                    owed=Some(writes);
                    phase=1;
                }
                2=>{
                    verdict=self.engine.apply_origin_writes(ticket,owed.take().unwrap(),
                        journal.clone().into_iter().collect(),||{
                            match k::eo_publish(2,true,false).unwrap() {
                                3=>hook_rc.borrow_mut().state.conclude_publish(backup.take().unwrap(),false,mark_refused),
                                _=>unreachable!(),
                            }
                        });
                    phase=3;
                }
                4=>{
                    let _=hook_rc.borrow_mut().state.conclude_publish(backup.take().unwrap(),true,mark_refused);
                    phase=4;
                }
                5=>{self.engine.push_log(what.to_owned()); return verdict},
                6=>{self.engine.push_log(format!("{what} refused")); return verdict},
                _=>unreachable!(),
            }
        }
