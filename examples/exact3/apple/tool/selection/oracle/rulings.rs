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
        let catalogue=stamp_catalogue(p,&jobs);
        let metrics=theme_words(p,&v);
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
            "sites":sites,"theme_rows":views::theme_rows(p),"providers":hex(&providers),"metrics":hex(&metrics),
            "handles":handles,"tier":tier,"canvas":canvas,"scope":hex(&scope),"pan":hex(&pan),
            "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"pool":hex(&p.code),
            "spans":hex(&v.spans),"text":hex(&v.text)}));
    }
}

fn ruling_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,Code};
    include!("at_ruling_inputs.in");
    label_cases(bound);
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
    // A Pan handler alone does not select the gesture policy. Compare
    // the same styles with and without the reserved dataset key.
    {
        let mut p=p.clone();
        let key=p.strings.len() as u32;
        p.strings.push("exact-gesture");
        let dataset=Code{offset:p.code.len() as u32,len:12};
        p.code.to_mut().push(2);
        p.code.to_mut().extend(key.to_le_bytes());
        p.code.to_mut().extend([3,46,1,0,0,0,40]);
        for gesture in [false,true] {
            let mut rows:Vec<_>=[(62,17),(157,12),(157,13),(62,18),(143,1),(143,2),(143,4),
                (174,1),(203,1),(178,1),(201,1)].into_iter().map(|(id,i)|
                BindingsRow{kind:BindingKind::Style,id,expr:samples[i],written:true,..b}).collect();
            if gesture {
                rows.push(BindingsRow{kind:BindingKind::Prop,id:219,expr:dataset,..b});
            }
            *p.bindings.to_mut()=rows;
            let mut node=n;
            node.bindings.len=p.bindings.len() as u32;
            node.node_type=NodeType::Text as u8;
            for handlers in [0,1] {
                node.handlers.len=handlers;
                *p.nodes.to_mut()=vec![node];
                assert_eq!(exact_apple_stamp::gesture::has_gesture(&p,&node),gesture);
                ruling_record(&p);
            }
        }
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
    // Check the entire pinned vocabulary, independently of whether
    // another classifier would already have accepted a particular ID.
    let all:Vec<_>=(0u16..256).map(|id|BindingsRow{
        kind:BindingKind::Style,id,expr:words[0],written:true,..b}).collect();
    let saved=std::mem::replace(p.bindings.to_mut(),all);
    let count=n.bindings.len;
    n.bindings.len=256;
    *p.nodes.to_mut()=vec![n];
    ruling_record(&p);
    *p.bindings.to_mut()=saved;
    n.bindings.len=count;
    *p.nodes.to_mut()=vec![n];
    // Nonempty field tables separate the start offsets of the
    // field and binding columns in the core-plan projection.
    for _ in 0..5 {
        p.fields.push(exact_plan::FieldsRow{name:exact_plan::StrId(0),ty:p.slots[0].ty});
    }
    ruling_record(&p);
    // Removing the original actions leaves a single persisted slot,
    // legal for presentation guards but not for strict closed domains.
    p.actions.clear();
    ruling_record(&p);
    *p.nodes.to_mut()=vec![];
    *p.bindings.to_mut()=vec![];
    ruling_record(&p);
    theme_cases(&mut p);
}

// Exercise UIKit predicates that the ordinary product fixtures mask.
// Keep the upstream classifier as the sole source of expected answers.
fn label_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,Code,NodesId,ComponentUsesRow,ComponentSlotsRow,ComponentDefsId,ArgsRange};
    let mut p=bound.clone();
    let mut label=p.nodes.get(0).unwrap();
    label.node_type=NodeType::Text as u8;
    label.handlers.len=0;
    label.bindings.start=0;
    label.parent=None;
    label.arm=None;
    let b=p.bindings.get(0).unwrap();
    let mut code=Vec::new();
    for name in ["text","none","auto","plain","break-word","hidden","visible","-exact-grouped-section-width"] {
        let key=p.strings.len() as u32;
        p.strings.push(name);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(key.to_le_bytes());
        p.code.to_mut().push(40);
        code.push(Code{offset,len:6});
    }
    let style=|id,k:usize,written|BindingsRow{kind:BindingKind::Style,id,expr:code[k],written,..b};
    let prop=|id|BindingsRow{kind:BindingKind::Prop,id,expr:code[3],..b};
    let trim=style(201,3,true);
    let select=style(174,0,true);
    p.regions.clear();
    p.component_uses.clear();
    p.component_slots.clear();
    // Separate positive and negative cases for every context-sensitive row.
    for rows in [
        vec![trim],
        vec![trim,select],vec![select,trim,prop(10)],
        vec![style(174,1,true),style(203,1,true)],
        vec![style(174,1,true),style(203,1,true),prop(13)],
        vec![style(87,4,true),style(178,1,true),style(178,2,false),style(87,4,false)],
        vec![style(87,4,false),style(178,1,false),style(178,2,true),style(153,7,false)],
        vec![style(64,3,true),prop(30),style(65,3,true),style(69,3,true)],
        vec![style(64,3,true),prop(31),style(65,3,true),style(69,3,true)],
        vec![style(117,3,true)],vec![style(117,3,true),style(60,3,true)],
        vec![prop(0),style(120,5,true)],vec![prop(0),style(120,6,true)],
        vec![prop(0),style(120,5,true),style(120,5,true)],
    ] {
        label.bindings.len=rows.len() as u32;
        *p.bindings.to_mut()=rows;
        for node_type in [1,0] {
            *p.nodes.to_mut()=vec![exact_plan::NodesRow{node_type,..label}];
            ruling_record(&p);
        }
    }
    // Distinguish absence of a direct visibility word from "hidden".
    // Compare a passive leaf and a leaf with a handler in both cases.
    {
        let mut p=p.clone();
        let dynamic=Code{offset:p.code.len() as u32,len:2};
        p.code.to_mut().extend([3,40]);
        let mut passive=label;
        passive.handlers.start=0;
        passive.bindings.len=2;
        for rows in [
            vec![prop(0),style(120,5,true)],
            vec![prop(0),BindingsRow{expr:dynamic,..style(120,5,true)}],
            vec![style(174,1,true),style(203,1,true)],
            vec![select,trim],
        ] {
            *p.bindings.to_mut()=rows;
            for handlers in [0,1] {
                passive.handlers.len=handlers;
                *p.nodes.to_mut()=vec![passive];
                ruling_record(&p);
            }
        }
    }
    // A selectable ancestor, a grandparent or a child changes trim.
    // Include two edges in each table so stride and offset matter.
    let mut parent=label;
    parent.node_type=0;
    parent.bindings.len=2;
    label.bindings.start=2;
    label.bindings.len=1;
    label.parent=Some(NodesId(0));
    let mut other=label;
    other.node_type=0;
    other.bindings.len=0;
    for kind in [0,1,5,8,2,4,6,7,9] {
        parent.node_type=kind;
        *p.nodes.to_mut()=vec![parent,label,other];
        *p.bindings.to_mut()=vec![prop(0),style(174,1,true),trim];
        ruling_record(&p);
    }
    parent.node_type=0;
    *p.bindings.to_mut()=vec![prop(0),select,trim];
    *p.nodes.to_mut()=vec![parent,label,other];
    ruling_record(&p);
    label.parent=Some(NodesId(1));
    *p.nodes.to_mut()=vec![parent,other,label];
    ruling_record(&p);
    *p.bindings.to_mut()=vec![prop(0),style(174,1,true),trim];
    label.parent=Some(NodesId(0));
    other.parent=Some(NodesId(1));
    *p.nodes.to_mut()=vec![parent,label,other];
    ruling_record(&p);
    *p.nodes.to_mut()=vec![parent,label];
    for which in 0..3 {
        for parent in [None,Some(NodesId(1))] {
            match which {
                0=>p.regions.push(exact_plan::RegionsRow{parent,kind:exact_plan::RegionKind::When,
                    arm:None,order:0,subject:b.expr,key:b.expr,arms:exact_plan::ArmsRange{start:0,len:0}}),
                1=>p.component_uses.push(ComponentUsesRow{def:ComponentDefsId(0),parent,arm:None,
                    order:0,args:ArgsRange{start:0,len:0}}),
                _=>p.component_slots.push(ComponentSlotsRow{def:ComponentDefsId(0),parent,arm:None,order:0}),
            };
        }
        ruling_record(&p);
        p.regions.clear();
        p.component_uses.clear();
        p.component_slots.clear();
    }
}


fn theme_cases(p:&mut Plan) {
    use exact_plan::{StrId,ThemeRow,ThemeSlicesRange};
    let mut add=|name:&str,kind,value:&str,role:&str,len|{
        let id=p.strings.len() as u32;
        for s in [name,value,role] {p.strings.push(s);}
        p.theme.push(ThemeRow{name:StrId(id),value:StrId(id+1),role:StrId(id+2),kind,
            slices:ThemeSlicesRange{start:0,len}});
    };
    for (i,s) in ["#Fa0023","#aaBBCCff","#ABC","#1234567","#aabbcG","  #012345",
                  "light-dark(#000000, #FFFFFF)","light-dark( #AbCd1234,\u{2003}#111222 )",
                  "light-dark(#123456,#111111,#222222)","light-dark(red,#000000)",
                  "light-dark(#000000,#111111","light-dark(#000000,)","light-dark()"].into_iter().enumerate(){
        add(&format!("ink{i}"),0,s,"",0);
    }
    for (i,s) in ["1px","  +.25rem  ","-1.3em","0%","3","1e-6","1PX","-2.","-0",
                   "NaN","inf","-Infinity","1e40","1e-70","1 em","calc(1px)","px","", "1.25%"].into_iter().enumerate(){
        for kind in [1,2] {add(&format!("size{kind}_{i}"),kind,s,"",0);}
    }
    add("shadow",3,"1px black","",0);
    add("empty",3,"\u{3000}","",0);
    add("families",6,"Arial","",0);
    add("sliced",1,"8px","",1);
    add("role",2,"5","scaler",0);
    add("ink_role",0,"#008800","accent",1);
    add("mixed",0,"#ggffff","",0);
    add("mixed",0,"#ffffff","",0);
    add("first",3,"valid","",0);
    add("first",3,"","",0);
    add("-exact-grouped-section-width",1,"1rem","",0);
    let schema:serde_json::Value=serde_json::from_slice(&std::fs::read(
        exact_apple_tool::root().join("kernel/tables/schema.json")).unwrap()).unwrap();
    for row in schema["metrics"].as_array().unwrap() {
        p.strings.push(format!("-exact-{}",row[0].as_str().unwrap()));
    }
    for name in ["-exact-","-Exact-grouped-section-width","-exact-missing","mixed","first"] {p.strings.push(name);}
    ruling_record(p);
}

fn theme_words(p:&Plan,_:&views::Views)->Vec<u8> {
    use exact_schema::{metrics, MetricValue};
    let words=p.strings.iter().map(|s|{
        let fixed=exact_core_plan::theme_fixed_literal(p,s).is_some();
        let unset=metrics::named(s).is_some_and(|m|matches!(
            metrics::value(m,metrics::Column::Web),MetricValue::Text("unset")));
        u8::from(fixed) | u8::from(unset)<<1
    }).collect();
    words
}

fn stamp_catalogue(p:&Plan,jobs:&[u32])->Vec<u8> {
    let providers=jobs.chunks_exact(3).map(|j|{
        let b=p.bindings.get(j[1] as usize).unwrap();
        let id=b.id as u32;
        let (name,basic,heading,_)=exact_scene_images::uikit_style(id).unwrap();
        assert_eq!(name,views::STYLE_LABELS[id as usize]);
        let scene=exact_scene::uikit_style(id).is_some_and(|r|r.1);
        u8::from(basic) | u8::from(heading)<<1 | u8::from(scene)<<2
    }).collect();
    providers
}
