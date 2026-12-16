                let scan=self.ended.0.get_mut().locate(0,&dev_info(&capability)).unwrap();
                let visits=(scan>>32) as usize;
                #[cfg(test)] { self.lookup_visits+=visits; }
                let state=scan as u32;
                if state!=2 {
                    let retired=self.ended.0.get_mut().search(0,state==1,capability.ticket).unwrap();
                    let missing=ffi::dev_missing(state==1,retired).unwrap();
                    #[cfg(test)] { self.lookup_visits+=(missing>>1) as usize; }
                    return Ok(Answered::Replied(if missing&1!=0 {Verdict::OwnerGone}else{Verdict::UnknownCapability}));
                }
                let w=&self.work[visits-1];
