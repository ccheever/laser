    let names=snapshot_symbols(plan.slots.iter().map(|s|plan.str(s.name))
        .chain(slot_overrides.iter().map(|(name,_)|*name)));
    let mut pool=vec![Value::Unit];
    let mut inputs=vec![];
    for (i,s) in plan.slots.iter().enumerate() {
        inputs.extend([names[i],u32::from(s.owner.is_some()),pool.len() as u32]);
        pool.push(eval.slot(i).unwrap().clone());
    }
    let mut patches=vec![];
    for (i,(_,v)) in slot_overrides.iter().enumerate() {
        patches.extend([names[plan.slots.len()+i],pool.len() as u32]);
        pool.push(v.clone());
    }
    let router=plan.router.map_or(0,|s|s.0+1);
    let mut chosen=vec![0;plan.slots.len()];
    assert_eq!(snapshot_abi::snapshot::ce_project_static_snapshot_indexed(
        &inputs,&patches,router,router,0,0,&mut chosen).unwrap(),0);
    for (i,n) in chosen.into_iter().enumerate() {eval.set_slot(i,pool[n as usize].clone())?;}
