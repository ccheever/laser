fn ranked<P>(indexed:Vec<(usize,SweepOutcome<P>)>)->Vec<SweepOutcome<P>>{
    let errors=indexed.iter().map(|(_,item)|item.error.to_bits()).collect::<Vec<_>>();
    let indices=indexed.iter().map(|(i,_)|u32::try_from(*i).unwrap()).collect::<Vec<_>>();
    let mut keys=vec![0;indexed.len()];
    let mut order=vec![0;indexed.len()];
    assert!(scenario_k::sc_rank(&errors,&indices,&mut keys,&mut order).unwrap());
    let mut slots=indexed.into_iter().map(|(_,r)|Some(r)).collect::<Vec<_>>();
    order.into_iter().map(|i|slots[i as usize].take().unwrap()).collect()
}

fn worker<P:Clone>(open:impl FnOnce()->Result<Sim,String>,candidates:&[P],first:usize,stride:usize,
    horizon:u64,budget:ForkBudget,target:FeelTarget,mut edit:impl FnMut(&mut World,&P),
    mut probe:impl FnMut(&Read<'_>)->f32)->Result<Vec<(usize,SweepOutcome<P>)>,String>{
    let mut st=[0;4];
    let mut failure=None::<String>;
    let mut rows=Vec::new();
    let mut open=Some(open);
    let mut parent=None::<Sim>;
    let mut child=None::<Sim>;
    let mut trace=None;
    let mut pages=0;
    #[cfg(debug_assertions)]
    let count=|sim:&Sim|sim.counters().pages_copied();
    #[cfg(not(debug_assertions))]
    let count=|_:&Sim|0u64;
    loop {
        let cmd=scenario_k::sc_worker(&mut st,u32::try_from(candidates.len()).map_err(|_|"candidate count exceeds the K index range")?,u32::try_from(first).map_err(|_|"worker index exceeds the K index range")?,u32::try_from(stride).map_err(|_|"worker count exceeds the K index range")?,failure.is_none(),pages).unwrap();
        let i=st[1] as usize;
        match cmd {
            0=>return Ok(rows),
            1=>match open.take().unwrap()(){Ok(sim)=>parent=Some(sim),Err(e)=>failure=Some(e)},
            2=>match parent.as_mut().unwrap().fork(budget){Ok(sim)=>child=Some(sim),Err(e)=>failure=Some(e.to_string())},
            3=>{child.as_mut().unwrap().edit(|w|edit(w,&candidates[i]));}
            4=>pages=count(child.as_ref().unwrap()),
            5=>{
                trace=Some(FeelTrace::capture(child.as_mut().unwrap(),horizon,&mut probe));
                pages=count(child.as_ref().unwrap());
            }
            6=>{
                let trace=trace.take().unwrap();
                rows.push((i,SweepOutcome{param:candidates[i].clone(),error:target.error(&trace),
                    satisfied:target.satisfied(&trace),trace,pages_copied:st[3]}));
            }
            7=>drop(child.take()),
            8|9=>return Err(sc_sweep_message(cmd,0,&failure.unwrap(),"")),
            _=>unreachable!()
        }
    }
}
