// Project the named IDs without resolving command membership on the host.
pub(super) fn associate(units:&Units, commands:&[Command], tier:Tier, subset:bool)
    -> (Vec<u8>,Vec<u32>) {
    let mut text=Vec::new();
    let mut catalog=Vec::new();
    for u in &units.units {
        catalog.push(put(&mut text,&u.id));
        catalog.push(u.quiet as u64 | (u.awaited.is_some() as u64)<<1 |
                     (u.daily as u64)<<2 | (u.gate() as u64)<<3);
    }
    let mut names=Vec::new();
    let mut ranges=Vec::new();
    for row in commands {
        ranges.push((u32::try_from(names.len()).unwrap() as u64)<<32 | row.units.len() as u64);
        for name in &row.units { names.push(put(&mut text,name)); }
    }
    let mut mask=vec![0;units.units.len()];
    let mut tags=vec![0;commands.len()*3];
    assert!(lo_dispatch_associate(&text,&catalog,&names,&ranges,tier as u32,subset,&mut mask,&mut tags).unwrap());
    hit("associate");
    (mask,tags)
}

pub(super) fn totals(commands:&[Command],tags:&[u32],interrupted:bool,subset:bool)
    -> ([u64;12],Vec<u32>,Vec<u32>,Vec<u32>) {
    let mut text=vec![];
    let mut rows=vec![];
    for c in commands {
        rows.extend([put(&mut text,&c.status),c.refused_by.as_deref().map_or(u64::MAX,|s|put(&mut text,s)),
                     c.seconds.to_bits(),c.processor_seconds.to_bits(),c.timeout.is_some() as u64]);
    }
    let mut out=[0;12];
    let mut pending=vec![0;commands.len()];
    let mut reds=vec![0;commands.len()];
    let mut publishers=vec![0;2*commands.len()];
    assert!(lo_dispatch_record(&text,&rows,tags,interrupted,subset,&mut out,&mut pending,&mut reds,&mut publishers).unwrap());
    hit("record");
    pending.truncate(out[6] as usize);
    reds.truncate(out[7] as usize);
    publishers.truncate(2*out[8] as usize);
    (out,pending,reds,publishers)
}

#[cfg(debug_assertions)]
pub(super) fn charges(commands:&[Command])->DispatchWork {
    let mut rows=Vec::new();
    for c in commands {
        let w=&c.dispatch_work;
        rows.extend([w.artifact_runs,w.build_requests,w.source_inventories,w.shared_builds,
                     w.denied_builds,w.undeclared_builds,w.artifact_write_overlaps,w.scheduler_visits]);
    }
    let mut out=[0;8];
    let status=lo_dispatch_charges(&rows,true,&mut out).unwrap();
    if status==2 {
        // Let the crate's actual overflow setting decide whether to panic.
        // K reruns the unpublished fold in wrapping mode if this returns.
        let _=std::hint::black_box(u64::MAX)+std::hint::black_box(1u64);
        assert_eq!(lo_dispatch_charges(&rows,false,&mut out).unwrap(),0);
    } else {
        assert_eq!(status,0);
    }
    hit("charges");
    DispatchWork {artifact_runs:out[0],build_requests:out[1],source_inventories:out[2],shared_builds:out[3],
        denied_builds:out[4],undeclared_builds:out[5],artifact_write_overlaps:out[6],scheduler_visits:out[7]}
}
