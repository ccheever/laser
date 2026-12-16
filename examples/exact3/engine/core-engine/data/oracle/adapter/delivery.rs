    pub(super) fn deliver_reply(&mut self, cap:&Capability, reply:Reply)->Verdict{
        let live=ce_bindings::ce_data_sample_reply(self.view.scene.session(),cap.info.session,self.session.as_ref().map_or(TicketState::Unknown,|s|s.work_state(cap.record)) as u32).unwrap();
        let mut d=[0;7];
        let op=ce_bindings::ce_data_path_deliver_reply(&mut d,cap.record.ticket(),live).unwrap();
        self.ce_drive_delivery(cap,reply,None,true,d,op)
    }

    pub(super) fn replay_deliver_reply(&mut self,cap:&Capability,reply:Reply,arrival:Option<Arrival>)->Verdict{
        let target=ce_bindings::ce_replay_delivered(
            arrival.map_or(0,|a|a.ms().to_bits()),
            arrival.and_then(|a|a.observed_ms()).map_or(0,f64::to_bits),
            arrival.is_some(),arrival.is_some_and(|a|a.observed_ms().is_some())).unwrap();
        let mut d=[0;7];
        let op=ce_bindings::ce_data_path_replay_delivered(&mut d,cap.ticket(),target,arrival.map_or(0,|a|!a.ms().to_bits())).unwrap();
        self.ce_drive_delivery(cap,reply,arrival,true,d,op)
    }

    #[cfg(feature="ssr")]
    pub(super) fn deliver_reply_with_land(&mut self,cap:&Capability,reply:Reply,auto_land:bool)->Verdict{
        let mut d=[0;7];
        let op=ce_bindings::ce_data_path_deliver_reply_unlanded(&mut d,cap.ticket()).unwrap();
        self.ce_drive_delivery(cap,reply,None,auto_land,d,op)
    }

    fn ce_drive_delivery(&mut self,cap:&Capability,reply:Reply,mut arrival:Option<Arrival>,auto_land:bool,mut d:[u64;7],mut op:u32)->Verdict{
        let mut payload=Some(reply);
        let mut writes=None;
        #[cfg(feature="development")]
        let mut old_slots=None;
        loop {
            let time=(d[4]!=0).then(||f64::from_bits(!d[4]));
            let verdict=Verdict::ALL[d[6] as usize];
            let result=match op{
                0=>return verdict,
                1=>{
                    let now=self.read_live_now();
                    arrival=now.and_then(|t|Arrival::try_from(t).ok().and_then(|a|a.with_observation(t).ok()));
                    now.map_or(0,|t|!t.to_bits())
                }
                2|8=>self.session.as_ref().and_then(Session::due).is_some_and(|(at,due)|ce_bindings::ce_data_due_around_reply(at,time.unwrap(),ce_due_tag(due)).unwrap()) as u64,
                3|9=>{
                    if let Some(arm)=self.internal_arm(){
                        let _=self.drive_due_with_live(time.unwrap(),Some((&arm,arrival)),time);
                        self.timing.arm.retire();
                    }
                    0
                }
                4=>{
                    if let Some(session)=self.session.as_mut(){
                        if let Some(t)=time{
                            let by=ce_bindings::ce_data_advance(t,session.now()).unwrap();
                            if by>0.{let _=session.advance(by);}
                        }
                        session.set_change_key((d[5]!=0).then(||f64::from_bits(!d[5])));
                    }
                    0
                }
                5=>{
                    #[cfg(feature="development")]
                    if d[3]!=2{old_slots=self.dev_snapshot_slots();}
                    let (v,w)=self.land_reply_mode(cap,payload.take().unwrap(),time,auto_land);
                    writes=Some(w);
                    v as u64
                }
                6=>{
                    if let Some(session)=self.session.as_mut(){session.set_change_key(None);}
                    #[cfg(test)]
                    if d[3]==0{
                        // ORIGINAL_TEST_SEEDS
                    }
                    0
                }
                7=>{
                    self.record_with_arrival(Cause::Deliver(d[0]),verdict,writes.take().unwrap(),arrival);
                    #[cfg(feature="development")]
                    if let Some(old)=old_slots.take(){self.patch_dev_detail(self.recorded()-1,None,None,old,false);}
                    0
                }
                10=>{self.record(Cause::Deliver(d[0]),verdict,writes.take().unwrap());0}
                _=>panic!("invalid delivery request")
            };
            let serial=d[2];
            op=ce_bindings::ce_data_delivery_step(&mut d,cap.ticket(),serial,op,result).unwrap();
        }
    }
