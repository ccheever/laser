fn kind_record(p:&Plan) {
    let v=views::project(p);
    let rows=[false,true].map(|draws| kind_refusals(p,draws).into_iter().map(|r| {
        let ids=r.nodes.into_iter().map(|n| n.0).collect::<Vec<_>>();
        (r.key,r.description,r.guidance,ids)
    }).collect::<Vec<_>>());
    println!("{}",json!({"kind_rows":rows,"nodes":hex(&v.nodes),"bindings":hex(&v.bindings),
        "derives":v.derives,"code":hex(&p.code),"text":hex(&v.text),"spans":hex(&v.spans)}));
}

fn kind_cases(bound:&Plan) {
    for p in include!("at_kind_inputs.in") {
        kind_record(&p);
    }
    kind_record(&include!("at_switch.in"));
    let mut p=bound.clone();
    let mut node=p.nodes.get(0).unwrap();
    node.parent=None;
    node.arm=None;
    node.bindings.start=0;
    node.bindings.len=0;
    *p.nodes.to_mut()=Vec::new();
    *p.bindings.to_mut()=Vec::new();
    kind_record(&p);
    for ty in (0..=38).chain([255]) {
        node.node_type=ty;
        *p.nodes.to_mut()=vec![node];
        kind_record(&p);
    }
    let mut control=node;
    control.node_type=NodeType::Control as u8;
    control.bindings.len=1;
    *p.nodes.to_mut()=Vec::new();
    let mut b=bound.bindings.get(0).unwrap();
    b.kind=BindingKind::Prop;
    b.id=15;
    let mut mixed=Vec::new();
    for name in ["file","datetime-local","checkbox","switch","radio","checkbox","file","date","time","range","select","button"] {
        let offset=p.code.len() as u32;
        let id=p.strings.len() as u32;
        p.strings.push(name);
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        b.expr=exact_plan::Code{offset,len:6};
        control.bindings.start=p.bindings.len() as u32;
        p.bindings.to_mut().push(b);
        mixed.push(control);
        *p.nodes.to_mut()=vec![control];
        kind_record(&p);
    }
    node.node_type=NodeType::Canvas as u8;
    mixed.insert(0,node);
    mixed.push(node);
    *p.nodes.to_mut()=mixed;
    kind_record(&p);
    p.nodes.to_mut().reverse();
    kind_record(&p);
    *p.nodes.to_mut()=vec![node;258];
    kind_record(&p);
}
