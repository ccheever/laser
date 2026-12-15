fn ranked<P>(indexed:Vec<(usize,SweepOutcome<P>)>)->Vec<SweepOutcome<P>>{
    let mut st=[0u64;8];
    let mut values=[0u64;4];
    let mut from=(0..indexed.len()).collect::<Vec<_>>();
    let mut to=vec![0;indexed.len()];
    loop {
        match scenario_k::sc_merge_rank(&mut st,indexed.len() as u64,&values).unwrap() {
            0=>break,
            1=>{
                let a=&indexed[from[usize::try_from(st[3]).unwrap()]];
                let b=&indexed[from[usize::try_from(st[4]).unwrap()]];
                values=[u64::from(a.1.error.to_bits()),a.0 as u64,u64::from(b.1.error.to_bits()),b.0 as u64];
            }
            2=>to[usize::try_from(st[6]).unwrap()]=from[usize::try_from(st[7]).unwrap()],
            3=>std::mem::swap(&mut from,&mut to),
            _=>unreachable!(),
        }
    }
    let mut slots=indexed.into_iter().map(|(_,r)|Some(r)).collect::<Vec<_>>();
    from.into_iter().map(|i|slots[i].take().unwrap()).collect()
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
        let cmd=scenario_k::sc_worker(&mut st,candidates.len() as u64,first as u64,stride as u64,failure.is_none(),pages).unwrap();
        let i=||usize::try_from(st[1]).expect("K admitted index");
        match cmd {
            0=>return Ok(rows),
            1=>match open.take().unwrap()(){Ok(sim)=>parent=Some(sim),Err(e)=>failure=Some(e)},
            2=>match parent.as_mut().unwrap().fork(budget){Ok(sim)=>child=Some(sim),Err(e)=>failure=Some(e.to_string())},
            3=>{child.as_mut().unwrap().edit(|w|edit(w,&candidates[i()]));}
            4=>pages=count(child.as_ref().unwrap()),
            5=>{
                trace=Some(FeelTrace::capture(child.as_mut().unwrap(),horizon,&mut probe));
                pages=count(child.as_ref().unwrap());
            }
            6=>{
                let trace=trace.take().unwrap();
                rows.push((i(),SweepOutcome{param:candidates[i()].clone(),error:target.error(&trace),
                    satisfied:target.satisfied(&trace),trace,pages_copied:st[3]}));
            }
            7=>drop(child.take()),
            8|9=>return Err(sc_sweep_message(cmd,0,&failure.unwrap(),"")),
            _=>unreachable!()
        }
    }
}
