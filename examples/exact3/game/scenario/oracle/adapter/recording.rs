        let mut phase=0;
        let mut size=0;
        let mut capsule=None::<Capsule>;
        let mut observed=None::<Capsule>;
        let mut replay=None::<Replay>;
        let mut replayed=Vec::new();
        let mut mismatch=None;
        loop {
            phase=scenario_k::sc_recording(phase,true,self.recorder.is_some(),mismatch.is_some()).unwrap();
            match phase {
                0=>return Ok(size),
                1=>self.collect()?,
                2=>{
                    let c=self.recorder.take().unwrap().finish().map_err(|e|e.to_string())?;
                    size=c.encode().len();
                    capsule=Some(c);
                }
                3=>{
                    let c=capsule.as_ref().unwrap();
                    observed=Some(replay_recording::<G>(c,c.header().identity).map_err(|e|e.to_string())?);
                }
                4=>{
                    let c=capsule.as_ref().unwrap();
                    mismatch=first_divergence::<G>(c,observed.as_ref().unwrap(),c.header().identity).map_err(|e|e.to_string())?;
                }
                5=>replay=Some(Replay::open::<G>(observed.as_ref().unwrap(),capsule.as_ref().unwrap().header().identity).map_err(|e|e.to_string())?),
                6=>{replay.as_mut().unwrap().step_to(observed.as_ref().unwrap().end_tick()).map_err(|e|e.to_string())?;}
                7=>{
                    let sim=replay.as_mut().unwrap();
                    let mut delivery=Delivery::new(sim.sim().lifetime());
                    replayed=sim.deliver(&mut delivery,Policy::Live).map_err(|e|e.to_string())?
                        .into_iter().map(|v|journal_entry(&self.cue_names,v)).collect();
                }
                8=>{
                    let ticks=|entries:&[JournalEntry]|entries.iter().map(|e|e.tick().0).collect::<Vec<_>>();
                    let equal=replayed.iter().zip(&self.journal).map(|(a,b)|u8::from(a==b)).collect::<Vec<_>>();
                    let mut at=[0];
                    if scenario_k::sc_replay(&ticks(&replayed),&ticks(&self.journal),&equal,&mut at).unwrap()!=0 {
                        return Err(format!("replay messages or cues differ at tick {}; reproduce from the capsule",at[0]));
                    }
                }
                10=>return Err("record/replay was not prepared at the scenario start".to_owned()),
                11=>{
                    let d=mismatch.unwrap();
                    let detail=d.difference.map_or_else(||"recorded input frames differ".to_owned(),|v|v.describe(&self.registration));
                    return Err(format!("replay diverged at tick {}: first difference: {detail}",d.tick.0));
                }
                _=>unreachable!(),
            }
        }
