fn hint_record(p:&Plan) {
    let v=views::project(p);
    let t=views::bytecode::Tables::new(p);
    let tabs:Vec<_>=p.routes.iter().map(|r|u8::from(r.tab)).collect();
    println!("{}",json!({"native_hints":selection::native_hints(p),"tabs":hex(&tabs),"bc":t.p,"names":hex(&t.text),
        "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"pool":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text),"press":press_haptics(p),
        "blur":exact_core_link::plan_uses_foreground_blur(p)}));
}

fn hint_cases(bound:&Plan){
    use exact_plan::{BindingsRow,Code};
    let tabs=contract::compile(include_str!("at_tabs.contract")).unwrap();
    hint_record(&tabs);
    for app in ["hello","notes"] {
        let p=contract::compile_path(&exact_apple_tool::root().join(format!("apps/{app}/app.contract"))).unwrap();
        hint_record(&p);
    }
    let mut p=bound.clone();
    let mut node=p.nodes.get(0).unwrap();
    node.bindings.start=0;
    node.bindings.len=1;
    node.handlers.start=0;
    node.handlers.len=0;
    node.parent=None;
    node.arm=None;
    let b=p.bindings.get(0).unwrap();
    let mut codes=vec![];
    for name in ["text","none"," None ","unset","initial","\u{2003}","linear-gradient(red, blue)",
                 "blur(0px)","blur(2px)","other"] {
        let id=p.strings.len() as u32;
        p.strings.push(name);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        codes.push(Code{offset,len:6});
    }
    for raw in [vec![3,40],vec![3,3,15,40],vec![1,0,40],vec![0,0,0,0,0,0,0,0,0,40]]{
        let offset=p.code.len() as u32;
        p.code.to_mut().extend(&raw);
        codes.push(Code{offset,len:raw.len() as u32});
    }
    for id in [141,174,133,140,142,173,175] {
        for expr in &codes {
            *p.nodes.to_mut()=vec![node];
            *p.bindings.to_mut()=vec![BindingsRow{id,kind:BindingKind::Style,expr:*expr,..b}];
            hint_record(&p);
        }
    }
    for id in [6,9,43,46,5,47,80,205,39,62] {
        for node_type in [0,1,5] {
            node.node_type=node_type;
            *p.nodes.to_mut()=vec![node];
            for kind in [BindingKind::Prop,BindingKind::Style] {
                *p.bindings.to_mut()=vec![BindingsRow{id,kind,expr:codes[0],..b}];
                hint_record(&p);
            }
        }
    }
    // Distinguish a missing filter from a known zero-radius filter. A
    // binding need not be attached to a node for the plan-wide query.
    let first=p.strings.len() as u32;
    let mut filters=Vec::new();
    for value in ["none","blur()","blur(-0px)","blur(2px)","", " \u{a0}\u{2003}",
                  "BLUR(\u{2003}+0PX)","blur(-0)","bLuR(0e3px)","blur(1e-50px)",
                  "blur(-.1px)","blur(0.)","blur(0.1)","blur(1e400px)","blur(65px)",
                  "blur(0px) blur(0px)","url(#a)","blur(0px","hue-rotate(0)",
                  " none x","drop-shadow(0 0 0 red)","brightness()","blur(0)junk"] {
        let id=p.strings.len() as u32;
        p.strings.push(value);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(id.to_le_bytes());
        p.code.to_mut().push(40);
        filters.push(Code{offset,len:6});
    }
    for (a,b) in [(0,0),(1,0),(0,2),(0,3),(3,2),(3,3)] {
        let offset=p.code.len() as u32;
        p.code.to_mut().extend([1,1,30,17,0,0,0,2]);
        p.code.to_mut().extend((first+a).to_le_bytes());
        p.code.to_mut().extend([29,22,0,0,0,2]);
        p.code.to_mut().extend((first+b).to_le_bytes());
        p.code.to_mut().push(40);
        filters.push(Code{offset,len:23});
    }
    node.bindings.len=0;
    *p.nodes.to_mut()=vec![node];
    let zero=BindingsRow{id:133,kind:BindingKind::Style,expr:filters[2],..b};
    let other=BindingsRow{id:133,kind:BindingKind::Prop,expr:filters[3],..b};
    for expr in filters {
        *p.bindings.to_mut()=vec![other,zero,BindingsRow{expr,..zero}];
        hint_record(&p);
    }
}
