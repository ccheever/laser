        let mut state=[0;2];
        for (item,current) in self.lines.drive_items() {
            let line=current.as_ref();
            let (tag,ticks)=(item.op,item.ticks);
            let inputs=match line {
                Some(Line::Step(Step::Rollback{inputs,..}))=>inputs.as_slice(),
                _=>&[][..],
            };
            assert_eq!(inputs.len() as u64,item.inputs);
            // A rollback can contain more than one K output loan. Only the
            // last chunk advances the base tick. Each index is local to its loan.
            let mut rest=inputs;
            loop {
            let (inputs,tail)=rest.split_at(rest.len().min(16384));
            let ticks=if tail.is_empty(){ticks}else{0};
            let offsets=inputs.iter().map(|e|e.after).collect::<Vec<_>>();
            let mut rows=vec![0;3*inputs.len().max(2)];
            let n=scenario_k::sc_plan(&mut state,tag,ticks,&offsets,&mut rows).unwrap();
            if n==u32::MAX-1 {return Err(sc_drive_message(3,0,"",""))}
            assert_ne!(n,u32::MAX,"invalid drive plan loan or step tag");
            for row in rows[..n as usize*3].chunks_exact(3) {
                let tick=Tick(row[1]);
                match (row[0],line) {
                    (1|2,Some(Line::Step(Step::Press{player,action}|Step::Release{player,action}|Step::Hold{player,action,..})))=>{
                        drive.push(tick,*player,if row[0]==1 {InputKind::Pressed(action.clone())}else{InputKind::Released(action.clone())});
                    }
                    (5,Some(Line::Step(Step::Pointer{player,view,phase,point})))=>{
                        let ids=start.views.iter().map(|v|v.id).collect::<Vec<_>>();
                        let index=scenario_k::sc_view_index(&ids,*view).unwrap();
                        let spec=start.views.get(index as usize).ok_or_else(||sc_drive_message(4,*view as u64,"",""))?;
                        drive.push(tick,*player,InputKind::Pointer(spec.pointer(*phase,*point)));
                    }
                    (6,Some(Line::Step(Step::Message{player,topic,payload})))=>drive.push(tick,*player,InputKind::Message(Inbound{topic:topic.clone(),payload:payload.clone()})),
                    (7,Some(Line::Step(Step::Axis{player,name,value})))=>drive.push(tick,*player,InputKind::Axis(name.clone(),*value)),
                    (12,_)=>{let e=&inputs[row[2] as usize];drive.push(tick,e.player,e.kind.clone());}
                    (13,_)=>drive.pins.push(DrivePin{tick,input_cursor:row[2]}),
                    _=>unreachable!(),
                }
            }
            if tail.is_empty(){break}
            rest=tail;
            }
        }
