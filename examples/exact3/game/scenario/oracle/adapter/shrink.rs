    let mut parent=base.open();
    let mut child=None::<Sim>;
    let times=schedule.iter().map(|s|s.tick.0).collect::<Vec<_>>();
    let mut best=vec![0;times.len()];
    let mut trial=vec![0;times.len()];
    let mut state=[0;12];
    let mut hit=false;
    let mut hash=0;
    loop {
        let request=scenario_k::sc_shrink(&mut state,&times,&mut best,&mut trial,
            parent.tick().0,horizon_ticks,max_evaluations as u64,hit,hash).unwrap();
        match request {
            0=>return Ok(None),
            1=>{
                drop(child.take());
                child=Some(parent.fork(budget).map_err(|e|format!("shrink fork refused: {e}"))?);
            }
            2=>{
                let event=&schedule[trial[state[11] as usize] as usize].event;
                child.as_mut().unwrap().input(event.clone()).map_err(|e|format!("shrink input refused: {e}"))?;
            }
            3=>{
                let sim=child.as_mut().unwrap();
                sim.step(1);
                hit=predicate(sim);
                if hit {hash=sim.hash();}
            }
            4=>return Ok(Some(ShrinkReport{
                original_ticks:horizon_ticks, shrunk_ticks:state[7],
                original_inputs:times.len(), shrunk_inputs:state[5] as usize,
                evaluations:state[1] as usize,budget_exhausted:state[9]!=0,
                reduced_schedule:best[..state[5] as usize].iter().map(|&i|schedule[i as usize].clone()).collect(),
                failing_hash:state[8],
            })),
            _=>return Err("shrink continuation refused".into()),
        }
    }
