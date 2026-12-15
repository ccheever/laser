use crate::vp::{flags, emit, k};

fn field_for(plan:&exact_plan::Plan,row:&exact_plan::ResourcesRow,evaluate:bool)->Option<usize>{
    let ty=plan.type_(row.ty);
    let fields=ty.fields.iter().map(|f|{
        let name=plan.str(plan.field(f).name);
        crate::vp::FIELDS.iter().position(|&s|s==name).unwrap_or(11) as u32
    }).collect::<Vec<_>>();
    let f=flags(&[plan.str(row.source)==exact_plan_analysis::viewport::SOURCE,ty.kind==TypeKind::Record,
        !row.gate.is_empty(),!row.args.is_empty(),!row.each.is_empty(),row.keep,row.reader,
        row.initial.len!=0,crate::resource::sources::viewport_placeholder(row)]);
    usize::try_from(k::web_viewport_declared(f,&fields,evaluate).unwrap()).ok()
}

fn field(plan:&exact_plan::Plan,row:&exact_plan::ResourcesRow)->Option<usize>{
    field_for(plan,row,false)
}

pub(crate) fn subscriber(plan:&Plan,reads:&Reads)->Option<String>{
    use exact_plan_analysis::viewport_reads::Constant;
    let media=reads.media_for("pointer");
    let mut text=String::new();
    let mut ends=Vec::new();
    for v in media.iter().flatten() {
        if let Constant::Str(s)=&v.constant {
            text.push_str(s);
            ends.push(text.len() as u32);
        }
    }
    let used=k::web_viewport_keywords(media.is_none(),text.as_bytes(),&ends).unwrap();
    let f=flags(&[reads.reads("pointer"),declared(plan)])|(u32::try_from(used).unwrap()<<2);
    let text=emit(19,f,0,"","",&[], || Ok(reference_subscriber(plan,reads).unwrap_or_default())).unwrap();
    (!text.is_empty()).then_some(text)
}

impl Sheet {
    fn style_rules(&mut self,site:u32,values:[String;3]){
        let extra=format!("{}{}",values[1],values[2]);
        let css=emit(21,values[1].len() as u32,site,&values[0],&extra,&[], || {
            let mut s=Sheet::default();
            s.reference_style_rules(site,values.clone());
            Ok(s.css)
        }).unwrap();
        if !css.is_empty(){self.nodes.insert(site);self.css.push_str(&css);}
    }
    fn hide(&mut self,site:u32,hidden:[bool;3]){
        let css=emit(20,flags(&hidden),site,"","",&[], || {
            let mut s=Sheet::default();
            s.reference_hide(site,hidden);
            Ok(s.css)
        }).unwrap();
        if !css.is_empty(){self.nodes.insert(site);self.css.push_str(&css);}
    }
}

fn visibility_plan(plan:&Plan, inputs:&Inputs, sheet:&mut Sheet)->Vec<(usize,Option<ArmsId>)>{
    let mut owners=vec![0u32;plan.arms.len()];
    for a in plan.slots.iter().filter_map(|r|r.owner).chain(plan.derives.iter().filter_map(|r|r.owner)){
        owners[a.0 as usize]=1;
    }
    let mut nodes=Vec::new();
    for node in plan.nodes.iter(){
        let kind=NodeType::from_wire(node.node_type);
        let node_flags=flags(&[!node.handlers.is_empty(),node.surface.is_some(),
            kind==Some(NodeType::View),kind==Some(NodeType::Text)]);
        let bindings=node.bindings.iter().map(|id|{
            let b=plan.binding(id);
            flags(&[b.kind==BindingKind::Prop,b.id==PropId::Id as u16,
                sheet.binding(id.0),exact_plan::bytecode::is_literal(plan,plan.code(b.expr))]) as u8
        }).collect::<Vec<_>>();
        let hazard=(!k::web_viewport_passive(node_flags,&bindings).unwrap()) as u32;
        nodes.extend([node.arm.map_or(0,|a|a.0+1),node.parent.map_or(0,|a|a.0+1),hazard]);
    }
    let mut regions=Vec::new();
    for r in &plan.regions {
        let choices=inputs.read(r.subject);
        let kind=if r.kind!=RegionKind::When{0}else if choices.is_some(){2}
            else{exact_plan::bytecode::is_literal(plan,plan.code(r.subject)) as u32};
        let mask=match choices {
            Some([Value::Bool(a),Value::Bool(b),Value::Bool(c)])=>flags(&[a,b,c]),_=>8
        };
        regions.extend([r.arm.map_or(0,|a|a.0+1),r.parent.map_or(0,|a|a.0+1),
            r.arms.start,r.arms.len as u32,kind,mask]);
    }
    let mut hidden=vec![0;plan.nodes.len()];
    let mut mount=vec![0;plan.regions.len()];
    assert_eq!(k::web_viewport_lower(&nodes,&regions,&owners,&mut hidden,&mut mount).unwrap(),0);
    // CHECK_VISIBILITY
    for (i,bits) in hidden.into_iter().enumerate(){
        if bits!=0 {sheet.hide(i as u32,[bits&1!=0,bits&2!=0,bits&4!=0]);}
    }
    mount.into_iter().enumerate().filter_map(|(i,v)|{
        (v!=0).then(||(i,(v==2).then(||ArmsId(plan.regions[i].arms.start+1))))
    }).collect()
}
