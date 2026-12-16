    let v=index.view;
    let facts=|site:u32,n:&NodesRow| {
        let mut words=vec![0;n.bindings.len as usize*3];
        let len=k::web_window_view_styles(&v.nodes,&v.bindings,&v.strs,&plan.code,&v.text,site,&mut words).unwrap();
        assert_eq!(len,words.len() as i64);
        for row in words.chunks_exact_mut(3).filter(|r|r[1]==12) {
            let text=plan.str(exact_plan::StrId(row[2] as u32));
            (row[1],row[2])=fixed_pixels(Value::str(text)).map_or((0,0),|n|(2,n.to_bits()));
        }
        words
    };
    let mut ids=vec![0;plan.nodes.len().max(plan.regions.len())];
    let mut out=[0;3];
    let ok=k::web_window_root(id.0,node.arm.map_or(u32::MAX,|a|a.0),&index.rows,&index.regions,&index.view.arms,&mut ids,&mut out).unwrap();
    if ok==0{return None}
    assert_eq!(ok,1);
    let region=plan.region(RegionsId(out[0]));
    let arm=exact_plan::ArmsId(out[1]);
    let root=out[2] as usize;
    let row=plan.node(NodesId(out[2]));
    let mut constrained=0;
    let count=table.chain(node.parent,node.arm,4,&mut ids);
    for &parent in &ids[..count] {
        let n=plan.node(NodesId(parent));
        constrained+=u32::from(!k::web_window_ancestor(n.node_type as u32,&facts(parent,&n)).unwrap());
    }
    let topology=[node.node_type as u32,0,0,1,region.kind as u32,region.key.len as u32,
        region.arms.len as u32,1,0,row.node_type as u32,constrained];
    let mut result=[0;3];
    let status=k::web_window_pitch(&topology,&facts(id.0,node),&facts(out[2],&row),&mut result).unwrap();
    k::observed("pitch");
    if status==0{return None}
    assert_eq!(status,1);
    let measured=result[2]&8!=0;
    let mut nodes=Vec::new();
    let keys=[PropId::Id as u32,PropId::Href as u32,PropId::Focusable as u32,
        PropId::Selectable as u32,PropId::TabIndex as u32,UserSelect as u32];
    let mut visit=|site:u32,depth:u32|{
        let mut row=[0;7];
        let id=k::web_window_view_node(&v.nodes,&v.bindings,&v.strs,&index.derives,&keys,&plan.code,&v.text,site,&mut row).unwrap();
        assert!(id>=0);
        row[1]=depth;
        if id>0 {
            let b=plan.binding(exact_plan::BindingsId(id as u32-1));
            row[2]=[Opcode::LoadItem,Opcode::LoadIndex].into_iter().any(|op|crate::active::access(plan,b.expr,op).contains(&depth)) as u32;
        }
        nodes.extend(row);
    };
    visit(root as u32,0);
    let mut walk=vec![0;plan.nodes.len()*2];
    let size=k::web_window_walk(root as u32,arm.0,&index.rows,&index.regions,&index.view.arms,&mut ids,&mut walk).unwrap();
    walk.truncate(size.try_into().unwrap());
    k::observed("walk");
    for pair in walk.chunks_exact(2){visit(pair[0],pair[1]);}
    let mask=k::web_window_descendants(&nodes).unwrap();
    let margin=match k::web_window_view_margin(&v.nodes,&v.bindings,&plan.code,id.0,PropId::ReachMargin as u32).unwrap(){
        -1=>Some(EdgeMargin::default()),
        -2=>None,
        value=>EdgeMargin::parse(plan.str(exact_plan::StrId(value.try_into().unwrap()))),
    };
    let (tag,a,b)=pack(margin);
    let events=k::web_window_view_events(&v.nodes,&v.handlers,&v.actions,&index.inputs,id.0,tag,a,b,measured).unwrap();
    assert!(events>=0);
    k::observed("view_events");
    let lazy=lazy::classify(plan,arm,root as u32,&region,&index.regions,&walk,mask as u32);
    Some((root as u32,[result[0],result[1],result[2],mask as u64,events as u64,lazy as u64],tag,a,b))
}
