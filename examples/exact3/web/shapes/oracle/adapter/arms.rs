    let start=census.view_functions.bodies.len();
    let joined=scope.uses_route_frames(plan);
    let code=match kind {RegionKind::When=>1,RegionKind::Match=>2,RegionKind::Each=>3};
    let mut key_value=String::new();
    // OBSERVE
    let env=environment(plan,scope);
    let names=|i:usize| arms.get(i).map(|(_,s)|environment(plan,s)).unwrap_or_default();
    let left=names(0);
    let right=names(1);
    let expression=|i:usize|arms.get(i).and_then(|(x,_)|x.as_deref());
    let visit=RegionsId(id as u32);
    let tab=if code==3 && joined && scope.instances {crate::route_scroll::entry_tabs(plan,visit).flatten()} else { None };
    let inherited=|owner:Option<ArmsId>| owner.is_some_and(|arm|scope.in_region_scope(plan.arm(arm).region));
    let route=if code==1 && census.data_regions {crate::regions::route_test(plan,id)} else {None};
    let gate=if code==3 && census.data_regions && lazy.is_none() {crate::regions::data_split::tab_panel_active_expr(plan,visit,scope,joined)} else {None};
    let args=[code,arms.len() as u32,id as u32,joined as u32,index.is_some() as u32,
        expression(0).is_some() as u32,expression(1).is_some() as u32,
        scope.qualified_keys as u32,(plan.facts.tx_split||plan.facts.release_single_session) as u32,
        lazy.is_some() as u32,lazy.map_or(0,|w|w.row_root as u32),lazy.map_or(0,|w|w.item_only_key as u32),
        gate.is_some() as u32,scope.instances as u32,start as u32,env.len() as u32,left.len() as u32,right.len() as u32,
        route.is_some() as u32,tab.is_some_and(|t|scope.only_item_frame(t)) as u32,
        tab.is_some_and(|t|plan.facts.outer_item_reads.borrow().contains(&(t,visit))) as u32,
        (tab.is_some()&&plan.slots.iter().any(|slot|inherited(slot.owner))) as u32,
        (tab.is_some()&&plan.derives.iter().any(|d|inherited(d.owner))) as u32];
    let mut fields=vec![subject,item,index.unwrap_or(""),expression(0).unwrap_or(""),expression(1).unwrap_or(""),&key_value,gate.as_deref().unwrap_or("")];
    fields.extend(env.iter().chain(&left).chain(&right).map(String::as_str));
    // RESULT
