// A final, non-power-of-two capacity stays inside the ABI on 64-bit
// hosts. A saturated writer must never retry the same capacity.
fn next_region_capacity(current:usize)->Option<usize>{
    let limit=(u32::MAX as usize).min(isize::MAX as usize);
    (current<limit).then(||current.saturating_mul(2).min(limit))
}

fn write_k(mut f: impl FnMut(&mut [u8])->Result<i64,regions_k::LaserError>) -> Result<String,String> {
    let mut dst=vec![0;512];
    loop {
        let len=f(&mut dst).map_err(|e| format!("{e:?}"))?;
        match len {
            -1=>{
                let next=next_region_capacity(dst.len()).ok_or("Region output exceeds ABI extent")?;
                dst.try_reserve_exact(next-dst.len()).map_err(|e|e.to_string())?;
                dst.resize(next,0);
            },
            n if n<0=>return Err(format!("K region error {n}")),
            n=>return Ok(String::from_utf8(dst[..n as usize].to_vec()).unwrap()),
        }
    }
}

fn wire(ops:&[exact_plan::bytecode::Instruction])->Vec<u32> {
    ops.iter().flat_map(|i|[i.op as u32,i.args[0] as u32,i.pc as u32]).collect()
}
fn router_id(plan:&Plan)->u32 {
    plan.router.map_or(u32::MAX,|r|r.0)
}
fn region_flags(plan:&Plan)->i32 {
    let slots=plan.slots.iter().map(|s| {
        let literal=exact_plan::bytecode::is_literal(plan,plan.code(s.init));
        (s.owner.is_some() as u8) | (s.persist as u8)<<1 | (literal as u8)<<2 | (plan.type_(s.ty).kind as u8)<<3
    }).collect::<Vec<_>>();
    let routes=plan.routes.iter().map(|r| r.render as u8 | (r.notfound as u8)<<7).collect::<Vec<_>>();
    regions_k::web_regions_read(router_id(plan),&slots,&routes,!plan.resources.is_empty(),!plan.mutations.is_empty(),
        crate::commands::browser(plan),crate::window_mode::enabled(plan),false,false,false,false).unwrap()
}

fn string_pairs<K:AsRef<str>,V:AsRef<str>>(pairs:impl IntoIterator<Item=(K,V)>)->(Vec<u8>,Vec<u32>) {
    let mut store=vec![];
    let mut rows=vec![];
    for (key,value) in pairs {
        for field in [key.as_ref(),value.as_ref()] {
            rows.extend([u32::try_from(store.len()).unwrap(),u32::try_from(field.len()).unwrap()]);
            store.extend_from_slice(field.as_bytes());
        }
    }
    (store,rows)
}

fn region_ancestry(plan:&Plan,guarded:bool)->(Vec<u32>,Vec<u32>){
    let nodes=plan.nodes.iter().flat_map(|n|[n.parent.map_or(0,|p|p.0+1),n.arm.map_or(0,|a|a.0+1)]).collect();
    let mut arms=vec![];
    for (i,a) in plan.arms.iter().enumerate(){
        let id=exact_plan::ArmsId(i as u32);
        let region=plan.region(a.region);
        let matches=if guarded {
            !regions_k::web_regions_guard_test(&name_guards(plan).tags,a.region.0,2).unwrap()
        } else {
            plan.route_arm(a.region.0).is_none_or(|index|region.arms.iter().nth(index)==Some(id))
        };
        arms.extend([region.arm.map_or(0,|s|s.0+1),plan.baked_arm(id) as u32,matches as u32]);
    }
    (nodes,arms)
}
