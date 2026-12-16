        use exact_core_plan::Due;
        let mut frame=[0u64;13];
        let mut words=Vec::new();
        let mut op=ce_bindings::ce_data_visit_begin(&mut frame,cutoff.to_bits(),DATA,limit_total,live).unwrap();
        let mut sample=None;
        while op!=0 {
            let (a,b,c)=match op {
                1=>match self.session.as_ref().unwrap().due(){
                    None=>(5,0,0),
                    Some((at,due))=>{
                        let id=match due {
                            Due::Then(i)|Due::Queue(i)|Due::Timer(i)|Due::Poll(i)=>i,
                            Due::LiveTime=>0,
                        };
                        (ce_due_tag(due) as u64,id as u64,at.to_bits())
                    }
                },
                2=>{
                    let session=self.session.as_mut().unwrap();
                    let at=f64::from_bits(frame[10]);
                    let due=ce_due_value(frame[8],frame[9]);
                    // RUST_SESSION_TRANSACTION
                    (verdict as u64,index,0)
                }
                3|4=>(self.session.as_mut().unwrap().defer_due_mutation(frame[9] as usize,op==3) as u64,0,0),
                5=>{
                    sample=pre_sampled_live.or_else(||self.read_live_now());
                    if let Some(done)=sample{
                        let session=self.session.as_mut().unwrap();
                        let rem=ce_bindings::ce_data_advance(done,session.now()).unwrap();
                        if rem>0. {let _=session.advance(rem);}
                    }
                    (sample.is_some() as u64,0,0)
                }
                6=>{
                    let done=sample.unwrap();
                    self.session.as_mut().unwrap().reschedule_live_due(
                        ce_due_value(frame[8],frame[9]),f64::from_bits(frame[10]),done,cutoff);
                    let handle=ce_bindings::ce_data_turn_get(&clock_log,&handles,frame[11]).unwrap();
                    if let Some(turn)=handle.checked_sub(1).and_then(|pos|self.log.turns.get_mut(pos as usize)){
                        if let Cause::ClockFired(firing)=&mut turn.cause{
                            if let Some(info)=firing.live.as_mut(){info.samples.push(done);}
                        }
                    }
                    (0,0,0)
                }
                7=>{words.resize(frame[6].try_into().unwrap(),0);(0,0,0)}
                _=>panic!("invalid K visitor operation"),
            };
            op=ce_bindings::ce_data_visit_step(&mut frame,&mut words,op,a,b,c).unwrap();
        }
        let completed=frame[7]!=0;
