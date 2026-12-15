fn transform_record(p:&Plan) {
    let v=views::project(p);
    let fields:Vec<_>=p.types.iter().map(|t|t.fields.len).collect();
    let skip=selection::vector_sites(p);
    println!("{}",json!({"transforms":uses_box_transforms(p),"fields":fields,"skip":skip,
        "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"events":hex(&v.events),
        "code":hex(&p.code),"spans":hex(&v.spans),"text":hex(&v.text)}));
}

fn transform_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,Code};
    include!("at_transform_inputs.in");
    let mut p=bound.clone();
    let mut node=p.nodes.get(0).unwrap();
    node.parent=None;
    node.arm=None;
    node.node_type=0;
    node.bindings.start=1;
    node.bindings.len=2;
    let mut head=node;
    head.bindings.start=0;
    head.bindings.len=1;
    head.handlers.len=0;
    *p.nodes.to_mut()=vec![head,node];
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Style;
    b.id=61;
    let pad=BindingsRow{kind:BindingKind::Prop,id:0,..b};
    fn code(p:&mut Plan,data:&[u8])->Code {
        let offset=p.code.len() as u32;
        p.code.to_mut().extend_from_slice(data);
        Code{offset,len:data.len() as u32}
    }
    fn word(p:&mut Plan,text:&str)->Vec<u8> {
        let id=p.strings.len() as u32;
        p.strings.push(text);
        [&[2][..],&id.to_le_bytes()].concat()
    }
    let mut expr=vec![];
    for num in [0.,1.,-1.,1.0f64+2.0f64.powi(-24),1.0+2.0f64.powi(-23),1.0-2.0f64.powi(-25),
                1.0-2.0f64.powi(-24),2.0] {
        expr.push(code(&mut p,&[&[0][..],&num.to_le_bytes(),&[40]].concat()));
    }
    for name in ["","none","\u{2003}INITial ","Unset","\t ","NONE!","translate(1px)","é"] {
        let mut bytes=word(&mut p,name);
        bytes.push(40);
        expr.push(code(&mut p,&bytes));
    }
    for bytes in [&[1,1,40][..],&[3,40],&[6,0,0,0,0,40],&[3,3,40]] {
        expr.push(code(&mut p,bytes));
    }
    for id in [60,61,158,179] {
        for &e in &expr {
            *p.bindings.to_mut()=vec![pad,pad,BindingsRow{id,expr:e,..b}];
            transform_record(&p);
        }
        *p.bindings.to_mut()=vec![pad,pad,BindingsRow{id,kind:BindingKind::Prop,expr:expr[0],..b}];
        transform_record(&p);
    }
    for id in [59,62,74,75,76,77,82,83,84,116,117,118,142,143,144,152,153,154,157,159,178,180] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            *p.bindings.to_mut()=vec![pad,pad,BindingsRow{id,kind,expr:expr[1],..b}];
            transform_record(&p);
        }
    }
    *p.bindings.to_mut()=vec![pad,pad,pad];
    for event in [EventKind::Pan,EventKind::Press] {
        p.handlers[0].event=event;
        transform_record(&p);
    }
    for key in ["exact-gesture","exact-Gesture","other"] {
        let name=word(&mut p,key);
        let value=word(&mut p,"exact-gesture");
        for path in [value.clone(),[value.clone(),vec![33,2]].concat(),vec![3],vec![3,3],
                     vec![29,11,0,0,0,3],vec![255]] {
            let bytes=[&name[..],&path,&[46,1,0,0,0,40]].concat();
            let data=code(&mut p,&bytes);
            for (kind,id) in [(BindingKind::Prop,219),(BindingKind::Style,219),(BindingKind::Prop,220)] {
                let dataset=BindingsRow{kind,id,expr:data,..b};
                *p.bindings.to_mut()=vec![pad,dataset,BindingsRow{expr:expr[0],..b}];
                transform_record(&p);
            }
        }
    }
    // A scale on the second vector tests advancement through a sorted
    // exclusion set. Keep the actual plan columns and substitute only
    // the upstream accepted-site response.
    *p.bindings.to_mut()=vec![pad,pad,BindingsRow{expr:expr[0],..b}];
    for skip in [vec![1u32],vec![0,1],vec![0],vec![]] {
        let v=views::project(&p);
        let fields:Vec<_>=p.types.iter().map(|t|t.fields.len).collect();
        println!("{}",json!({"transforms":masked_transform(&p,&skip),"fields":fields,"skip":skip,
            "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"events":hex(&v.events),
            "code":hex(&p.code),"spans":hex(&v.spans),"text":hex(&v.text)}));
    }
    // Probe property ID collisions with translation styles, unowned
    // padding and records of zero, one and multiple fields.
    for id in [60,158,179] {
        *p.bindings.to_mut()=vec![pad,pad,BindingsRow{id,kind:BindingKind::Prop,expr:expr[14],..b}];
        transform_record(&p);
    }
    let name=word(&mut p,"exact-gesture");
    // Jump past a matching NativeProps. A failed decode at the target
    // must not reuse the skipped instruction's opcode and operand.
    let mut corpus=vec![vec![3,29,16,0,0,0,46,1,0,0,0,255],vec![3,46,1,0,0,0,255],vec![3,46,1,0,0,0,33,255],vec![3,33,255,46,1,0,0,0,40]];
    use exact_plan::{TypesRow,TypeKind,FieldsRange,StrId,TypesId,FieldsRow};
    let ty=TypesId(p.types.len() as u32);
    p.types.push(TypesRow{kind:TypeKind::String,elem:None,fields:FieldsRange{start:0,len:0},name:StrId(0)});
    for n in [0,1,2,4] {
        let id=p.types.len() as u32;
        let start=p.fields.len() as u32;
        for _ in 0..n {p.fields.push(FieldsRow{name:StrId(0),ty});}
        p.types.push(TypesRow{kind:TypeKind::Record,elem:None,fields:FieldsRange{start,len:n},name:StrId(0)});
        for count in [n,n+1] {
            let mut path=vec![3;count as usize];
            path.push(13);
            path.extend(id.to_le_bytes());
            path.extend([46,1,0,0,0,40]);
            corpus.push(path);
        }
    }
    for path in corpus {
        let data=code(&mut p,&[&name[..],&path].concat());
        *p.bindings.to_mut()=vec![pad,BindingsRow{kind:BindingKind::Prop,id:219,expr:data,..b},
            BindingsRow{expr:expr[0],..b}];
        transform_record(&p);
    }
    *p.nodes.to_mut()=vec![head;32];
    *p.bindings.to_mut()=vec![pad;12];
    transform_record(&p);
    for text in ["svg(width=30, height=30, viewBox=\"0 0 30 30\", scale=2):\n      circle(cx=15, cy=15, r=6)",
                 "svg(width=30, height=30, viewBox=\"0 0 30 30\"):\n      circle(cx=15, cy=15, r=6, scale=2)"] {
        let src=format!("component App:\n  view:\n    {text}\n");
        transform_record(&contract::compile(&src).unwrap());
    }
}
