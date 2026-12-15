fn pan_record(p:&Plan) {
    handle_record(p);
    let v=views::project(p);
    let fields:Vec<_>=p.types.iter().map(|t|t.fields.len).collect();
    let mut code=vec![0;p.code.len()*4];
    let mut stack=vec![0;p.code.len()];
    let masks:Vec<_>=p.nodes.iter().enumerate().map(|(i,_)| {
        [false,true].map(|canvas|pan_conflict(p,&v,&fields,i,canvas,&mut code,&mut stack))
    }).collect();
    println!("{}",json!({"pan_masks":masks,"fields":fields,"nodes":hex(&v.nodes),
        "bindings":hex(&v.bindings),"events":hex(&v.events),"code":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text)}));
}

fn conflict_cases(bound:&Plan) {
    let bits:Vec<_>=(0..=255).chain([u32::MAX]).map(|i|u8::from(gesture_carried_style(i))).collect();
    println!("{}",json!({"gesture_styles":hex(&bits)}));
    include!("at_pan_inputs.in");
    let mut p=bound.clone();
    let mut node=p.nodes.get(0).unwrap();
    node.bindings.start=1;
    node.bindings.len=2;
    node.handlers.start=1;
    node.handlers.len=2;
    let mut head=node;
    head.bindings.start=0;
    head.bindings.len=1;
    head.handlers.start=0;
    head.handlers.len=1;
    let mut empty=head;
    empty.handlers.len=0;
    empty.bindings.len=0;
    *p.nodes.to_mut()=vec![head,node,empty];
    let mut h=p.handlers[0].clone();
    h.event=exact_plan::EventKind::Pan;
    let mut passive=h.clone();
    passive.event=exact_plan::EventKind::Press;
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Prop;
    b.id=77;
    let pad=exact_plan::BindingsRow{kind:BindingKind::Prop,id:0,..b};
    for id in [74,75,76,77,78] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            let test=exact_plan::BindingsRow{id,kind,..b};
            *p.bindings.to_mut()=vec![b,pad,test];
            for (a,z) in [(true,false),(false,true),(false,false)] {
                p.handlers=vec![h.clone(),if a {h.clone()} else {passive.clone()},
                    if z {h.clone()} else {passive.clone()}];
                pan_record(&p);
            }
        }
    }
    // Exercise the expression stack's record and call arities as well
    // as the scalar dataset values in the ordinary gesture fixtures.
    let key=p.strings.len() as u32;
    p.strings.push("exact-gesture");
    let mut paths=vec![vec![3],vec![3,33,2],vec![3,3,15],vec![3,14,1,0,0,0],
                       vec![3,30,3],vec![29,11,0,0,0,3],vec![255]];
    for (idx,t) in p.types.iter().enumerate().take(12) {
        let mut part=vec![3;t.fields.len as usize];
        part.push(13);
        part.extend((idx as u32).to_le_bytes());
        paths.push(part);
    }
    p.handlers=vec![passive.clone(),passive,h];
    for value in paths {
        let offset=p.code.len() as u32;
        let mut data=vec![2];
        data.extend(key.to_le_bytes());
        data.extend(value);
        data.extend([46,1,0,0,0,40]);
        let expr=exact_plan::Code{offset,len:data.len() as u32};
        p.code.to_mut().extend(data);
        let dataset=exact_plan::BindingsRow{id:219,expr,..b};
        *p.bindings.to_mut()=vec![pad,pad,dataset];
        pan_record(&p);
        p.bindings.to_mut()[1]=b;
        pan_record(&p);
    }
}
