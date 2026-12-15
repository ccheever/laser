    let mut data=vec![];
    let registry:Vec<_>=registered_components.iter().flat_map(|s|[bridge::put(&mut data,s.as_bytes()),0]).collect();
    let keys:Vec<_>=existing.keys().flat_map(|(a,b)|[bridge::put(&mut data,a.as_bytes()),bridge::put(&mut data,b.as_bytes())]).collect();
    let instances:Vec<_>=existing.values().collect();
    let parents:Vec<_>=nodes.iter().map(|n|n.parent as u32).collect();
    let mut children=vec![0;nodes.len()];
    let mut next=BTreeMap::new();
    let mut degraded=vec![];
    for (idx,node) in nodes.iter().enumerate(){
        for attr in &node.attrs {
            let NodeAttr::IslandRef{component_id:a,slot_name:b,..}=attr else{continue};
            let known=k::sh_find(&data,&registry,a.as_bytes(),b"").unwrap();
            let row=k::sh_find(&data,&keys,a.as_bytes(),b.as_bytes()).unwrap();
            let mut inst=match k::sh_island(node.kind as _,known!=0,row!=0).unwrap(){
                0=>continue,
                1=>{degraded.push(a.clone());continue}
                2=>instances[row as usize-1].clone(),
                3=>ClientIslandInstance{component_id:a.clone(),slot_name:b.clone(),local_state:BTreeMap::new(),remote_children_texts:vec![]},
                _=>unreachable!()
            };
            let n=k::sh_children(bridge::count(idx).unwrap(),&parents,&mut children).unwrap();
            inst.remote_children_texts=children[..n as usize].iter().filter_map(|&i|
                node_display_text(i as usize,&nodes[i as usize],slot_values)).collect();
            next.insert((a.clone(),b.clone()),inst);
        }
    }
    (next,degraded)
