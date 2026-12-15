    let initial=writers.into_iter().collect::<Vec<_>>();
    let mut timers=vec![];
    let mut edges=vec![];
    for (i,reads) in waiting {
        let known=reads.is_some();
        let start=edges.len();
        edges.extend(reads.unwrap_or_default());
        let middle=edges.len();
        edges.extend(active::access(plan,plan.action(plan.timers[i].action).body,Opcode::StoreSlot));
        timers.extend([known as usize,start,middle-start,middle,edges.len()-middle].map(|v|u32::try_from(v).unwrap()));
    }
    let mut result=vec![0;timers.len()/5];
    let n=regions_k::web_regions_timers(plan.slots.len() as u32,&initial,&edges,&timers,&mut result).unwrap();
    result[..usize::try_from(n).unwrap()].iter().map(|&i|i as usize).collect()
