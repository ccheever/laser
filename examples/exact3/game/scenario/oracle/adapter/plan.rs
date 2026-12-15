        let mut state=[0;2];
        for line in &self.lines {
            let (tag,ticks,inputs)=match line {
                Line::Expect(Expect::Pin(_))=>(13,0,&[][..]),
                Line::Expect(_)=>(14,0,&[][..]),
                Line::Step(step)=>{
                    let (ticks,inputs)=match step {
                        Step::Advance(t)|Step::Hold{ticks:t,..}|Step::CheckpointRestore{ticks:t}=>(*t,&[][..]),
                        Step::Rollback{ticks,inputs}=>(*ticks,inputs.as_slice()),
                        _=>(0,&[][..]),
                    };
                    (crate::run::step_tag(step),ticks,inputs)
                }
            };
            let offsets=inputs.iter().map(|e|e.after).collect::<Vec<_>>();
            let mut rows=vec![0;3*inputs.len().max(2)];
            let n=scenario_k::sc_plan(&mut state,tag,ticks,&offsets,&mut rows).unwrap();
            if n==u32::MAX {return Err("portable drive cannot wait; use a fixed tick count".into())}
            for row in rows[..n as usize*3].chunks_exact(3) {
                let tick=Tick(row[1]);
                match (row[0],line) {
                    (1|2,Line::Step(Step::Press{player,action}|Step::Release{player,action}|Step::Hold{player,action,..}))=>{
                        drive.push(tick,*player,if row[0]==1 {InputKind::Pressed(action.clone())}else{InputKind::Released(action.clone())});
                    }
                    (5,Line::Step(Step::Pointer{player,view,phase,point}))=>{
                        let spec=start.views.iter().find(|v|v.id==*view).ok_or_else(||format!("view {view} is absent"))?;
                        drive.push(tick,*player,InputKind::Pointer(spec.pointer(*phase,*point)));
                    }
                    (6,Line::Step(Step::Message{player,topic,payload}))=>drive.push(tick,*player,InputKind::Message(Inbound{topic:topic.clone(),payload:payload.clone()})),
                    (7,Line::Step(Step::Axis{player,name,value}))=>drive.push(tick,*player,InputKind::Axis(name.clone(),*value)),
                    (12,_)=>{let e=&inputs[row[2] as usize];drive.push(tick,e.player,e.kind.clone());}
                    (13,_)=>drive.pins.push(DrivePin{tick,input_cursor:row[2]}),
                    _=>unreachable!(),
                }
            }
        }
