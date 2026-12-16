        let mut st=[0;3];
        let mut valid=false;
        let mut refusals=vec![];
        let mut report=None;
        let mut status=Status::Passed;
        let mut seen=String::new();
        let mut line=None;
        let mut lines=PendingLines::default();
        loop{
            let op=scenario_k::sc_execute(&mut st,&scenario.lines.rows,valid,refusals.len().try_into().unwrap(),status as u32).unwrap();
            let position=st[1] as usize+1;
            match op{
                0=>return report.unwrap(),
                1=>(refusals,valid)=self.preflight(scenario),
                2=>self.refresh_picture(),
                3=>refusals.extend(self.camera_refusals(scenario)),
                4=>{
                    let mut r=scenario.open_refused(run_text!(0,refusals.len()));
                    r.refusal_details=std::mem::take(&mut refusals);
                    r.opened_at=self.sim.tick();
                    report=Some(r);
                }
                5=>{
                    let mut r=Report::opened(&scenario.name);
                    r.opened_at=self.sim.tick();
                    report=Some(r);
                }
                6..=8=>{
                    let current=scenario.lines.get(st[1]);
                    (status,seen)=match (op,&current){
                        (6,Line::Step(step))=>self.drive::<G>(step),
                        (7,Line::Expect(expect))=>self.observe::<G>(expect,position,report.as_mut().unwrap()),
                        (8,_)=>(Status::Refused,run_text!(10,st[2])),
                        _=>unreachable!()
                    };
                    line=Some(current);
                }
                9=>lines.append(line.take().unwrap().text(),status,std::mem::take(&mut seen)),
                10=>{
                    let r=report.as_mut().unwrap();
                    std::mem::take(&mut lines).publish(r);
                    r.pins=self.pending_pins.drain(..).map(|p|
                        PinReport::new(p.position,Tick(p.tick),p.world,p.emitted,PinEvidence::here())).collect();
                    r.stopped_at=self.sim.tick();
                    r.stopping_save=self.sim.save();
                    r.journal=std::mem::take(&mut self.journal);
                }
                _=>unreachable!()
            }
        }
