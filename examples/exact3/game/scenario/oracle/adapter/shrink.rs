    let mut parent=base.open();
    let mut child=None::<Sim>;
    let times=schedule.iter().map(|s|s.tick.0).collect::<Vec<_>>();
    let mut best=vec![0;times.len()];
    let mut trial=vec![0;times.len()];
    let mut state=[0;13];
    let mut hit=false;
    let mut hash=0;
    let mut life=[0;4];
    let mut error=None::<String>;
    loop {
        let request=scenario_k::sc_minimize(&mut life,&mut state,&times,&mut best,&mut trial,
            parent.tick().0,horizon_ticks,max_evaluations as u64,error.is_none(),hit,hash).unwrap();
        if state[12]!=0 {scenario_overflow();}
        match request {
            0=>return Ok(None),
            1=>{
                match parent.fork(budget){ Ok(c)=>child=Some(c), Err(e)=>error=Some(e.to_string()) }
            }
            2=>{
                let event=&schedule[trial[state[11] as usize] as usize].event;
                error=child.as_mut().unwrap().input(event.clone()).err().map(|e|e.to_string());
            }
            3=>{
                let sim=child.as_mut().unwrap();
                sim.step(1);
                hit=predicate(sim);
            }
            7=>drop(child.take()),
            10=>panic!("attempt to add with overflow"),
            8=>hash=child.as_ref().unwrap().hash(),
            5|6=>{
                let detail=error.unwrap();
                let mut dst=vec![0;detail.len()+32];
                let n=scenario_k::sc_shrink_error(request,detail.as_bytes(),&mut dst).unwrap();
                dst.truncate(n as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            4=>return Ok(Some(ShrinkReport{
                original_ticks:life[2], shrunk_ticks:state[7],
                original_inputs:usize::try_from(life[3]).expect("count exceeds usize"), shrunk_inputs:usize::try_from(state[5]).expect("count exceeds usize"),
                evaluations:usize::try_from(state[1]).expect("count exceeds usize"),budget_exhausted:state[9]!=0,
                reduced_schedule:best[..usize::try_from(state[5]).expect("count exceeds usize")].iter().map(|&i|schedule[i as usize].clone()).collect(),
                failing_hash:state[8],
            })),
            _=>return Err("shrink continuation refused".into()),
        }
    }
