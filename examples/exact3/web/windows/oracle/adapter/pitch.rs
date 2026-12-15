    let constant=|b:exact_plan::BindingsRow|{
        let mut value=[0];
        match k::web_window_literal(plan.code(b.expr),&mut value).unwrap(){
            1=>Some(Value::Number(f64::from_bits(value[0]))),
            2=>Some(Value::Bool(value[0]!=0)),
            3=>Some(Value::str(plan.str(exact_plan::StrId(value[0] as u32)))),
            _=>None,
        }
    };
    let facts=|n:&NodesRow| {
        let mut words=Vec::new();
        for bid in n.bindings.iter(){
            let b=plan.binding(bid);
            let (tag,bits)=match constant(b.clone()) {
                Some(Value::Number(n))=>(1,n.to_bits()),
                Some(Value::Bool(true))=>(3,0),
                Some(v) if b.kind==BindingKind::Style && b.id==Height as u16 && !matches!(v.as_str(),Some("auto"|"none"))=>
                    fixed_pixels(v).map_or((0,0),|n|(2,n.to_bits())),
                Some(v)=>(match v.as_str(){
                    Some("static")=>4,Some("relative")=>5,Some("block")=>6,Some("flex")=>7,
                    Some("grid")=>8,Some("none")=>9,Some("auto")=>10,Some("scroll")=>11,_=>0
                },0),
                _=>(0,0),
            };
            words.extend([((b.kind as u64)<<16)|b.id as u64,tag,bits]);
        }
        words
    };
    let mut ids=vec![0;plan.nodes.len().max(plan.regions.len())];
    let mut out=[0;3];
    let ok=k::web_window_root(id.0,node.arm.map_or(u32::MAX,|a|a.0),&index.rows,&index.regions,&index.arms,&mut ids,&mut out).unwrap();
    if ok==0{return None}
    assert_eq!(ok,1);
    let region=plan.region(RegionsId(out[0]));
    let arm=exact_plan::ArmsId(out[1]);
    let root=out[2] as usize;
    let row=plan.node(NodesId(out[2]));
    let mut constrained=0;
    let (mut parent,mut outer)=(node.parent,node.arm);
    while parent.is_some()||outer.is_some(){
        if let Some(p)=parent {
            let n=plan.node(p);
            constrained+=u32::from(!k::web_window_ancestor(n.node_type as u32,&facts(&n)).unwrap());
            (parent,outer)=(n.parent,n.arm);
        }else{
            let region=plan.region(plan.arm(outer?).region);
            (parent,outer)=(region.parent,region.arm);
        }
    }
    let topology=[node.node_type as u32,0,0,1,region.kind as u32,region.key.len as u32,
        region.arms.len as u32,1,0,row.node_type as u32,constrained];
    let mut result=[0;3];
    let status=k::web_window_pitch(&topology,&facts(node),&facts(&row),&mut result).unwrap();
    k::observed("pitch");
    if status==0{return None}
    assert_eq!(status,1);
    let measured=result[2]&8!=0;
    let nodes=std::cell::RefCell::new(Vec::new());
    let visit=|n:&NodesRow,depth:u32|{
        let fragment=binding(plan,n,BindingKind::Prop,PropId::Id as u16).is_some_and(|b|
            [Opcode::LoadItem,Opcode::LoadIndex].into_iter().any(|op|crate::active::access(plan,b.expr,op).contains(&depth)));
        let dynamic=n.bindings.iter().any(|b|!exact_plan::bytecode::is_literal(plan,plan.code(plan.binding(b).expr)));
        let pin=[PropId::Href,PropId::Focusable,PropId::Selectable,PropId::TabIndex].into_iter()
            .any(|p|binding(plan,n,BindingKind::Prop,p as u16).is_some());
        let none=binding(plan,n,BindingKind::Style,UserSelect as u16)
            .and_then(|b|exact_plan::bytecode::instructions(plan.code(b.expr)).next()?.ok())
            .is_some_and(|inst|inst.op==Opcode::Str && plan.str(exact_plan::StrId(inst.args[0] as u32))=="none");
        nodes.borrow_mut().extend([n.node_type as u32,depth,fragment as u32,n.handlers.len as u32,dynamic as u32,pin as u32,none as u32]);
        false
    };
    visit(&row,0);
    let mut walk=vec![0;plan.nodes.len()*2];
    let size=k::web_window_walk(root as u32,arm.0,&index.rows,&index.regions,&index.arms,&mut ids,&mut walk).unwrap();
    walk.truncate(size.try_into().unwrap());
    k::observed("walk");
    let descendants=|f:&dyn Fn(&NodesRow,u32)->bool| walk.chunks_exact(2).any(|v| f(&plan.node(NodesId(v[0])),v[1]));
    descendants(&visit);
    let mask=k::web_window_descendants(&nodes.into_inner()).unwrap();
    let mut handlers=Vec::new();
    for id in node.handlers.iter(){
        let h=plan.handler(id);
        handlers.extend([h.event as u32,plan.action(h.action).params.len as u32,h.args.len as u32]);
    }
    let margin=match binding(plan,node,BindingKind::Prop,PropId::ReachMargin as u16){
        None=>Some(EdgeMargin::default()),
        Some(b)=>constant(b).and_then(|v|EdgeMargin::parse(v.as_str()?)),
    };
    let (tag,a,b)=pack(margin);
    let events=k::web_window_handlers(&handlers,tag,a,b,measured).unwrap();
    let fragments=mask&16384!=0;
    let patch_items=mask&32768!=0;
    let (lazy,recycle,item_only_key)=lazy::classify(plan,arm,&row,root,&region,fragments,patch_items,
        &|_,_,_,_,f|descendants(f));
    let items=k::web_window_items(id.0+1,mask as u32,u32::from(margin.is_some()),item_only_key).unwrap();
    assert_eq!(items.window,id.0+1);
    Some(Window{
        pitch:f64::from_bits(result[0]),port:(result[1]!=0).then(||f64::from_bits(result[1])),
        measured,document:result[2]&1!=0,pins:mask&64!=0,fragments,patch_items:items.patch_items!=0,
        fragment_children:items.fragment_children!=0,start:events&2048!=0,end:events&4096!=0,
        scroll:events&8192!=0,edge_margin:events&262144!=0,margin:margin.filter(|_|items.margin!=0),lazy,recycle,item_only_key:items.item_only_key!=0,row_root:root,
    })
}
