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
    use crate::vp::plan_view as shared;
    let v=shared::view(plan);
    let c=shared::code(plan);
    let baked=shared::baked(plan.regions.len(),plan.baked_arms().iter().map(|(r,b)|(r.0 as usize,*b)));
    let component=(0..plan.regions.len()).map(|i|plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8).collect::<Vec<_>>();
    let tags=[NodeType::View as u32,NodeType::Text as u32,PropId::Id as u32,RegionKind::When as u32];
    let local=plan.slots.iter().map(|s|s.owner).chain(plan.derives.iter().map(|r|r.owner))
        .map(|a|a.map_or(shared::NONE,|a|a.0)).collect::<Vec<_>>();
    let unsettled=plan.derives.iter().map(|d|d.unsettled as u8).collect::<Vec<_>>();
    let marked=(0..plan.bindings.len()).map(|i|sheet.binding(i as u32) as u8).collect::<Vec<_>>();
    let surfaces=plan.nodes.iter().map(|n|n.surface.is_some() as u8).collect::<Vec<_>>();
    let choices=plan.regions.iter().map(|r|match inputs.read(r.subject) {
        Some([Value::Bool(a),Value::Bool(b),Value::Bool(c)])=>flags(&[a,b,c]) as u8,
        Some(_)=>8,None=>9,
    }).collect::<Vec<_>>();
    let mut sites=vec![0;3*plan.nodes.len()];
    let mut branches=vec![0;6*plan.regions.len()];
    let mut owners=vec![0;v.arms.len()];
    let mut hidden=vec![0;plan.nodes.len()];
    let mut mount=vec![0;plan.regions.len()];
    let mut stack=vec![0;32];
    let mut ins=vec![0;192];
    loop {
        let rc=k::web_viewport_visibility(&v.nodes,&v.regions,&v.arms,&v.bindings,&baked,&tags,
            &local,&surfaces,&marked,&component,&choices,&plan.code,&c.derives,&unsettled,
            &mut stack,&mut ins,&mut sites,&mut branches,&mut owners,&mut hidden,&mut mount).unwrap();
        if rc==-1 {assert!(crate::vp::grow(stack.len()).is_some() || crate::vp::grow(ins.len()).is_some());stack.resize(crate::vp::grow(stack.len()).unwrap_or(stack.len()),0);ins.resize(crate::vp::grow(ins.len()).unwrap_or(ins.len()),0);continue}
        assert_eq!(rc,0);
        break
    }
    // CHECK_VISIBILITY
    for (i,bits) in hidden.into_iter().enumerate(){
        if bits!=0 {sheet.hide(i as u32,[bits&1!=0,bits&2!=0,bits&4!=0]);}
    }
    mount.into_iter().enumerate().filter_map(|(i,state)|{
        (state!=0).then(||(i,(state==2).then(||ArmsId(v.regions[i*10+8]+1))))
    }).collect()
}
