// Record the upstream stamp responses as an input column. Compare
// both the exact request sequence and the final ordered refusal list.
fn ruling_record(p:&Plan) {
    let v=views::project(p);
    let fields:Vec<_>=p.types.iter().map(|t|t.fields.len).collect();
    let mut wire=vec![0;p.code.len()*4];
    let mut stack=vec![0;p.code.len()];
    let handles:Vec<_>=invalid_handles(p).into_iter().flat_map(|(site,name)|
        [site,match name{"heightDragFor"=>75,"transformDragFor"=>76,_=>unreachable!()}]).collect();
    for (tier,canvas) in [(false,false),(true,false),(false,true),(true,true)] {
        let scope=style_scope(p,tier);
        let pan:Vec<_>=(0..p.nodes.len()).map(|i|pan_conflict(p,&v,&fields,i,canvas,&mut wire,&mut stack) as u8).collect();
        let jobs=style_jobs(p,&v,&scope,&pan);
        let sites=views::sites(p);
        let t=views::bytecode::Tables::new(p);
        let (catalogue,metrics)=views::stamp_inputs(p,&jobs);
        let providers=presentation_flags(p,&jobs,&catalogue);
        let mut names=std::collections::BTreeMap::new();
        names.extend([("pan",65536),("heightDragFor",65611),("transformDragFor",65612)]);
        let mut answers=vec![];
        for j in jobs.chunks_exact(3) {
            let b=p.bindings.get(j[1] as usize).unwrap();
            let (name,ok)=exact_apple_stamp::classify::uikit_node_style(p,exact_plan::NodesId(j[0]),
                &b,j[2]&1!=0,j[2]&2!=0);
            let id=b.id as u32;
            if let Some(old)=names.insert(name,id) {assert_eq!(id,old);}
            answers.push(u8::from(ok));
        }
        let refused=style_refusals_for_product(p,tier,canvas);
        let mut rows=vec![];
        for (i,name) in &refused {
            rows.extend([*i,names[name]]);
        }
        println!("{}",json!({"rulings":rows,"refused":refused,"jobs":jobs,"answers":hex(&answers),
            "bc":t.p,"names":hex(&t.text),"catalogue":hex(&catalogue),
            "sites":sites,"providers":hex(&providers),"metrics":hex(&metrics),
            "handles":handles,"tier":tier,"canvas":canvas,"scope":hex(&scope),"pan":hex(&pan),
            "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"pool":hex(&p.code),
            "spans":hex(&v.spans),"text":hex(&v.text)}));
    }
}

fn ruling_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,Code};
    include!("at_ruling_inputs.in");
    let mut p=bound.clone();
    let mut n=p.nodes.get(0).unwrap();
    n.parent=None;
    n.arm=None;
    n.bindings.start=0;
    n.handlers.start=0;
    n.handlers.len=1;
    let mut pan=p.handlers[0].clone();
    pan.event=EventKind::Pan;
    p.handlers=vec![pan];
    let b=p.bindings.get(0).unwrap();
    let mut words=vec![];
    for name in ["text","none","auto","plain","break-word"] {
        let key=p.strings.len() as u32;
        p.strings.push(name);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(key.to_le_bytes());
        p.code.to_mut().push(40);
        words.push(Code{offset,len:6});
    }
    let dynamic=Code{offset:p.code.len() as u32,len:2};
    p.code.to_mut().extend([3,40]);
    for label in [words[0],words[1],dynamic] {
        let mut rows:Vec<_>=[141,61,174,83,87,204,67,92,93,94,68,178,201,174,141,61,87]
            .into_iter().map(|id|BindingsRow{kind:BindingKind::Style,id,expr:if id==174 {label} else {words[3]},written:true,..b}).collect();
        let len=rows.len() as u32;
        for id in [44,75,76,77] {
            rows.truncate(len as usize);
            rows.push(BindingsRow{kind:BindingKind::Prop,id,expr:words[3],..b});
            *p.bindings.to_mut()=rows.clone();
            n.bindings.len=len+1;
            for node_type in [0,1,5,NodeType::Svg as u8] {
                n.node_type=node_type;
                *p.nodes.to_mut()=vec![n];
                ruling_record(&p);
            }
        }
    }
    // Compare each provider bit even when another predicate already
    // accepts the style. Include invalid timings and nonplanar axes.
    n.node_type=0;
    n.handlers.len=0;
    let mut samples=vec![dynamic];
    let base=p.strings.len() as u32;
    for s in ["none","opacity 80ms linear","opacity 160ms ease-in","layout 1s",
              "auto","pan-x","pan-y","pan-xy","squircle","round","-exact-continuous",
              "z -90deg","x 0.5turn","0 0 -1 10grad","1 0 0 12rad","5","45deg","bad",
              "opacity 50ms, transform 5ms","color .3s linear"," height 20ms ","opacity 1s -1s"] {
        let id=p.strings.len() as u32;
        p.strings.push(s);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        samples.push(Code{offset,len:6});
    }
    for num in [0.,-18.5,360.,-0.,1.0e200f64] {
        let offset=p.code.len() as u32;
        p.code.to_mut().push(0);
        p.code.to_mut().extend(num.to_le_bytes());
        p.code.to_mut().push(40);
        samples.push(Code{offset,len:10});
    }
    for (a,z) in [(0,1),(1,0),(1,2),(1,1),(3,0)] {
        let offset=p.code.len() as u32;
        p.code.to_mut().extend([1,1,30,17,0,0,0,2]);
        p.code.to_mut().extend((base+a).to_le_bytes());
        p.code.to_mut().extend([29,22,0,0,0,2]);
        p.code.to_mut().extend((base+z).to_le_bytes());
        p.code.to_mut().push(40);
        samples.push(Code{offset,len:23});
    }
    for expr in samples {
        let rows:Vec<_>=[62,157,76,143,61,83,153,117,174,201].into_iter().map(|id|
            BindingsRow{kind:BindingKind::Style,id,expr,written:true,..b}).collect();
        n.bindings.len=rows.len() as u32;
        *p.bindings.to_mut()=rows;
        *p.nodes.to_mut()=vec![n];
        ruling_record(&p);
    }
    // A Boolean is not an angle even when its payload is a valid
    // string index. Numeric zero is not the string "none" in a guard.
    let old=std::mem::take(&mut p.strings);
    for (i,word) in (&old).into_iter().enumerate() {
        p.strings.push(match i {0=>"none",1=>"90deg",_=>word});
    }
    let mut mixed=vec![1,1,30,21,0,0,0,0];
    mixed.extend(0f64.to_le_bytes());
    mixed.extend([29,26,0,0,0,2]);
    mixed.extend((base+1).to_le_bytes());
    mixed.push(40);
    p.slots[0].persist=true;
    p.slots[0].owner=None;
    p.slots[0].init=words[1];
    p.handlers.clear();
    for raw in [vec![1,1,40],vec![1,0,40],mixed,vec![6,0,0,0,0,40]] {
        let expr=Code{offset:p.code.len() as u32,len:raw.len() as u32};
        p.code.to_mut().extend(raw);
        let rows:Vec<_>=[62,157,76,143,83,153].into_iter().map(|id|
            BindingsRow{kind:BindingKind::Style,id,expr,written:true,..b}).collect();
        n.bindings.len=rows.len() as u32;
        *p.nodes.to_mut()=vec![n];
        *p.bindings.to_mut()=rows;
        ruling_record(&p);
    }
    *p.nodes.to_mut()=vec![];
    *p.bindings.to_mut()=vec![];
    ruling_record(&p);
}
