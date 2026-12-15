    let actual=arenas.profile(arena_id).map_or(0,|p|p as u32+1);
    match k::sh_arena(actual,profile as u32+1,false,true).unwrap(){
        17=>arenas.register(arena_id,profile,quota).map_err(|_|WireError::BudgetExceeded)?,
        rc=>error(rc)?
    }
    let mut data=vec![];
    let mut cur=vec![];
    for n in &nodes {pack_node(n,&mut data,&mut cur)?;}
    let mut previous=vec![];
    if let Some(sc)=prev {for n in &sc.nodes {pack_node(n,&mut data,&mut previous)?;}}
    let old:Vec<_>=old_slots.keys().map(|i|*i as u64).collect();
    let slots:Vec<_>=old_slots.values().copied().collect();
    let mut map=vec![0;65536];
    let mut ops=vec![0;old.len()+1+7*nodes.len()];
    let mut values=vec![0;nodes.len()*3];
    let n=k::sh_commit(&cur,&previous,&old,&data,&mut map,&mut ops,&mut values).unwrap();
    let get=|s|std::str::from_utf8(span(&data,s)).unwrap();
    let turn_res=arenas.run_turn(session,arena_id,profile,|turn|{
        let mut next=vec![0;nodes.len()];
        let mut slot=SlotId{slot:0,generation:0};
        for &request in &ops[..n as usize]{
            let i=(request>>32) as usize;
            let op=request as u32;
            match op {
                1=>turn.remove(slots[i])?,
                2=>turn.set_quota(quota)?,
                3|4=>{
                    slot=if op==3 {turn.create_text(get(values[i*3+1]))?}else{slots[values[i*3] as usize-1]};
                    next[i]=slot.slot as u64 | ((slot.generation as u64)<<32);
                },
                5=>turn.set_text(slot,get(values[3*i+1]))?,
                6=>{
                    turn.set_string_property(slot,StringProperty::SemanticTag,nodes[i].semantic_tag)?;
                    let mut id=[0;9];
                    let len=k::sh_id(nodes[i].node_idx as _,&mut id).unwrap();
                    turn.set_string_property(slot,StringProperty::Id,std::str::from_utf8(&id[..(len>>32) as usize]).unwrap())?;
                }
                7=>turn.set_role(slot,role_for_kind(nodes[i].kind))?,
                8..=10=>{
                    let (property,s)=match op{
                        8=>(StringProperty::Label,values[3*i+2]),
                        9=>(StringProperty::Value,cur[i*29+9]),
                        _=>(StringProperty::Placeholder,cur[i*29+12])
                    };
                    if s==NIL {turn.clear_string_property(slot,property)?;}
                    else {turn.set_string_property(slot,property,get(s))?;}
                },
                _=>unreachable!()
            }
        }
        Ok(next)
    });
    match k::sh_arena(actual,profile as u32+1,true,turn_res.is_ok()).unwrap(){
        18=>{let _=arenas.unregister(arena_id);return Err(WireError::BudgetExceeded);}
        rc=>error(rc)?
    }
    let mut ids=turn_res.unwrap();
    k::sh_assign(&cur,&mut map,&mut ids).unwrap();
    let slots=nodes.iter_mut().zip(ids).map(|(node,id)|{
        node.slot_id=SlotId{slot:id as _,generation:(id>>32) as _};
        (node.node_idx,node.slot_id)
    }).collect();
    let profile=["first_party","sandboxed"][profile as usize];
    Ok((slots,ProjectedScene{arena_id,profile,skeleton_id,revision,nodes}))
