                let wanted=dev_info(&capability);
                let mut state=0;
                let work=self.work.iter().find(|w|{
                    #[cfg(test)] { self.lookup_visits+=1; }
                    state=ffi::dev_candidate(state,&wanted,&dev_info(&w.capability.info())).unwrap();
                    state==2
                });
                let Some(w)=work else {
                    let scan=self.ended.0.get_mut().search(0,state==1,capability.ticket).unwrap();
                    let missing=ffi::dev_missing(state==1,scan).unwrap();
                    #[cfg(test)] { self.lookup_visits+=(missing>>1) as usize; }
                    return Ok(Answered::Replied(if missing&1!=0 {Verdict::OwnerGone}else{Verdict::UnknownCapability}));
                };
