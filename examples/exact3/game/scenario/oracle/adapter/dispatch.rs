        let mut requests=scenario_k::sc_step(step_tag(step)).unwrap();
        let result=(||->Result<(),String>{
            while requests!=0 {
                match (requests&255,step) {
                    (1|2,step)=>{
                        let (player,action)=step.action().unwrap();
                        self.action(player,action,requests&255==1)?;
                    }
                    (3,_)=>{self.ticks(1,true)?;}
                    (4,Step::Advance(ticks)|Step::Hold{ticks,..})=>{self.ticks(*ticks,true)?;}
                    (5,Step::Pointer{player,view,phase,point})=>self.pointer(*player,*view,*phase,*point)?,
                    (6,Step::Message{player,topic,payload})=>self.input(*player,InputKind::Message(
                        Inbound{topic:topic.clone(),payload:payload.clone()}))?,
                    (7,Step::Axis{player,name,value})=>self.input(*player,InputKind::Axis(name.clone(),*value))?,
                    (9,Step::CheckpointRestore{ticks})=>self.rollback(*ticks,&[])?,
                    (9,Step::Rollback{ticks,inputs})=>self.rollback(*ticks,inputs)?,
                    _=>unreachable!(),
                }
                requests>>=8;
            }
            Ok(())
        })();
