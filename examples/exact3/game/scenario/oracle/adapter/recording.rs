        let mut phase=0;
        let mut size=0;
        let mut capsule=None::<Capsule>;
        let mut observed=None::<Capsule>;
        let mut replay=None::<Replay>;
        let mut replayed=Vec::new();
        let mut mismatch=None;
        let mut failure=None::<String>;
        let mut at=[0];
        let mut different=false;
        loop {
            phase=scenario_k::sc_recording(phase,failure.is_none(),self.recorder.is_some(),different).unwrap();
            match phase {
                0=>return Ok(size),
                9=>return Err(sc_replay_message(9,0,&failure.unwrap(),"")),
                10=>return Err(sc_replay_message(10,0,"","")),
                11=>{
                    let d:exact_game_replay::Divergence=mismatch.unwrap();
                    let detail=d.difference.map(|v|v.describe(&self.registration));
                    return Err(sc_replay_message(if detail.is_some(){11}else{13},d.tick.0,detail.as_deref().unwrap_or(""),""))
                }
                12=>return Err(sc_replay_message(12,at[0],"","")),
                _=>{}
            }
            failure=(||->Result<(),String>{
            match phase {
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
                    different=mismatch.is_some();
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
                    different=scenario_k::sc_replay(&ticks(&replayed),&ticks(&self.journal),&equal,&mut at).unwrap()!=0;
                }
                _=>unreachable!(),
            }
            Ok(())
            })().err();
        }
