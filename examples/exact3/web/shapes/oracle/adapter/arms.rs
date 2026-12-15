    let start=census.view_functions.bodies.len();
    let joined=scope.uses_route_frames(plan);
    let code=match kind {RegionKind::When=>1,RegionKind::Match=>2,RegionKind::Each=>3};
    let mut key_value=String::new();
    let request=[code,arms.len() as u32,census.data_regions as u32,joined as u32,scope.instances as u32,lazy.is_some() as u32];
    let mut failed=false;
    let visit=RegionsId(id as u32);
    let (mut tab,mut route,mut gate)=(None,None,None);
    // OBSERVE
    for event in events.bytes() {
        match event {
            b'N'=>(),
            // KEY
            b'T'=>tab=crate::route_scroll::entry_tabs(plan,visit).flatten(),
            b'R'=>route=crate::regions::route_test(plan,id),
            b'G'=>gate=crate::regions::data_split::tab_panel_active_expr(plan,visit,scope,joined),
            _=>unreachable!()
        }
    }
    let env=environment(plan,scope);
    let names=|i:usize| arms.get(i).map(|(_,s)|environment(plan,s)).unwrap_or_default();
    let left=names(0);
    let right=names(1);
    let expression=|i:usize|arms.get(i).and_then(|(x,_)|x.as_deref());
    let inherited=|owner:Option<ArmsId>| owner.is_some_and(|arm|scope.in_region_scope(plan.arm(arm).region));
    let mut args=vec![code,arms.len() as u32,id as u32,joined as u32,index.is_some() as u32,
        expression(0).is_some() as u32,expression(1).is_some() as u32,
        scope.qualified_keys as u32,plan.facts.tx_split as u32,
        lazy.is_some() as u32,lazy.map_or(0,|w|w.row_root as u32),lazy.map_or(0,|w|w.item_only_key as u32),
        gate.is_some() as u32,scope.instances as u32,start as u32,env.len() as u32,left.len() as u32,right.len() as u32,
        route.is_some() as u32,tab.is_some_and(|t|scope.only_item_frame(t)) as u32,
        tab.is_some_and(|t|plan.facts.outer_item_reads.borrow().contains(&(t,visit))) as u32,
        failed as u32,plan.facts.release_single_session as u32 | (((start as u64 >> 32) as u32) << 1)];
    if tab.is_some(){
        args.extend(plan.slots.iter().map(|s|inherited(s.owner) as u32));
        args.extend(plan.derives.iter().map(|s|inherited(s.owner) as u32));
    }
    let mut fields=vec![subject,item,index.unwrap_or(""),expression(0).unwrap_or(""),expression(1).unwrap_or(""),&key_value,gate.as_deref().unwrap_or("")];
    fields.extend(env.iter().chain(&left).chain(&right).map(String::as_str));
    // RESULT
