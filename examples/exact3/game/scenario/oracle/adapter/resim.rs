        let mut kept=Some(kept);
        let mut left=Vec::new();
        let mut restored=Vec::new();
        let mut second=Vec::new();
        let mut state=[0;4];
        let mut failed=None;
        let mut empty=true;
        let mut same=true;
        let mut actual=(0,0);
        let mut want=(0,0);
        #[cfg(debug_assertions)]
        let skip=self.fault==Some(ScenarioFault::SkipRollbackInput);
        #[cfg(not(debug_assertions))]
        let skip=false;
        loop {
            let cmd=scenario_k::sc_resim(&mut state,ticks,&offsets,failed.is_none(),empty,actual.0,actual.1,want.0,want.1,same,skip).unwrap();
            let index=state[1] as usize;
            let result:Result<(),String>=(||{
                match cmd {
                    1|6=>{
                        let input=&inputs[state[2] as usize];
                        let event=InputEvent{at:Tick(start.0.wrapping_add(state[1])),player:input.player,kind:input.kind.clone()};
                        self.sim.input(event.clone()).map_err(|e|e.to_string())?;
                        if cmd==1 {
                            uninterrupted.input(event).map_err(|e|e.to_string())?;
                        }else if let Some(reference)=&mut self.reference {
                            reference.input(event).map_err(|e|e.to_string())?;
                        }
                    }
                    2=>{self.advance_one(false,false)?;}
                    3=>empty=self.sim.deliver(&mut speculative_delivery,Policy::Live).map_err(|e|e.to_string())?.is_empty(),
                    4=>{
                        uninterrupted.step(1);
                        uninterrupted.confirm(Tick(uninterrupted.tick().0-1)).map_err(|e|e.to_string())?;
                        left.extend(uninterrupted.deliver(&mut uninterrupted_delivery,Policy::Live).map_err(|e|e.to_string())?);
                        expected.push((self.sim.tick(),self.sim.hash(),self.sim.emitted_digest(),self.sim.save()));
                    }
                    5=>{
                        self.sim.restore(&checkpoint).map_err(|e|e.to_string())?;
                        for (view,item) in self.views.iter_mut().zip(kept.take().unwrap()) {
                            #[cfg(debug_assertions)]
                            if self.fault==Some(ScenarioFault::DropKeptView) {continue}
                            view.put_back(&self.sim,item).map_err(str::to_owned)?;
                        }
                        self.refresh_picture();
                        self.samples.clear();
                    }
                    7=>{
                        self.advance_one(true,true)?;
                        actual=(self.sim.hash(),self.sim.emitted_digest());
                        want=(expected[index].1,expected[index].2);
                    }
                    8=>restored.extend(self.sim.deliver(&mut self.delivery,Policy::Live).map_err(|e|e.to_string())?),
                    9=>{
                        #[cfg(debug_assertions)]
                        if self.fault==Some(ScenarioFault::DoubleFirstCueDropSecond) {
                            let cues:Vec<_>=restored.iter().enumerate().filter_map(|(i,v)|matches!(v,Outbound::Cue(_)).then_some(i)).collect();
                            if cues.len()>=2 {restored[cues[1]]=restored[cues[0]].clone();}
                        }
                        same=restored==left;
                    }
                    10=>{
                        second=self.sim.deliver(&mut self.delivery,Policy::Live).map_err(|e|e.to_string())?;
                        empty=second.is_empty();
                    }
                    _=>{}
                }
                Ok(())
            })();
            if let Err(error)=result {
                if cmd==5 {return Err(error)}
                failed=Some(error);
            }
            match cmd {
                1..=10=>continue,
                11=>{
                    self.journal.extend(restored.into_iter().map(|v|journal_entry(&self.cue_names,v)));
                    return Ok(());
                }
                12=>return Err(failed.unwrap()),
                13=>return Err("speculative rollback output left before confirmation".into()),
                14=>{
                    let (tick,_,_,save)=&expected[index];
                    let difference=first_difference(save,&self.sim.save()).map_err(|e|e.to_string())?
                        .map(|d|d.describe(&self.registration)).unwrap_or_else(||"emitted output differs".to_owned());
                    return Err(format!("rollback diverged at tick {}: first difference: {difference}",tick.0))
                }
                15=>return Err(format!("rollback delivery differs from uninterrupted output: expected {left:?}; saw {restored:?}")),
                16=>return Err(format!("rollback delivered output twice: second delivery {second:?}")),
                _=>unreachable!(),
            }
        }
