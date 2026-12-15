fn access_cases(bound:&Plan) {
    for (i,p) in include!("at_access.in").into_iter().enumerate() {
        record(&format!("role-authored-{i}"), &p);
    }
    let mut p = bound.clone();
    p.handlers.truncate(1);
    p.handlers[0].event=EventKind::Key;
    p.bindings.to_mut().truncate(1);
    p.nodes.to_mut().truncate(1);
    let node=&mut p.nodes.to_mut()[0];
    node.handlers.start=0;
    node.handlers.len=1;
    node.bindings.start=0;
    node.bindings.len=1;
    let id=p.strings.len() as u32;
    let start=p.code.len() as u32;
    p.code.to_mut().extend([2,0,0,0,0,40]);
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Prop;
    b.expr=exact_plan::Code{offset:start,len:6};
    b.id=21;
    let names=["alert", "alertdialog", "group", "link", "progressbar", "radio", "radiogroup", "region",
               "separator", "status", "tab", "tablist", "tabpanel", "button", "switch", "heading",
               "none", "alert-dialog", "lists", "presentation", "img", "", " region ", "sTaTuS",
               "button\tALERT\nradio", "link\u{000c}separator", "status\u{b}region", "tab\u{a0}separator",
               " tab \r\n ReGion", "\t\tSeParator  ", "\0status", "separator ", "region\0", "nonsense 🔑", "paragraph", "row"];
    for (i,word) in names.iter().enumerate() {
        p.strings.push(*word);
        p.code.to_mut()[start as usize+1..start as usize+5].copy_from_slice(&(id+i as u32).to_le_bytes());
        p.bindings.to_mut()[0]=b;
        record(&format!("role-{i}"),&p);
    }
    for prop in [20,21,22,23,24,25,26,27,28,29,30,31,32,72,73,74,223,224,225,230,231,232] {
        b.id=prop;
        b.kind=BindingKind::Prop;
        p.bindings.to_mut()[0]=b;
        record(&format!("role-state-{prop}"),&p);
        b.kind=BindingKind::Style;
        p.bindings.to_mut()[0]=b;
        record(&format!("role-style-{prop}"),&p);
    }
    b.id=21;
    b.kind=BindingKind::Prop;
    let mut ops=vec![vec![],vec![255],vec![0],vec![1],vec![1,255,40],vec![2],vec![2,1,1,1],
                     vec![0,255,33,2,4,5,6,7,8,40],vec![3],vec![40],vec![40,255],vec![7,0,0,0,0,40]];
    for prefix in [vec![1,1],vec![0,1,2,3,4,5,6,7,8],vec![40],vec![2,0,0,0,0]] {
        let mut data=prefix;
        data.push(2);
        data.extend((id+8).to_le_bytes());
        data.push(40);
        ops.push(data);
    }
    let mut exact = vec![2];
    exact.extend((id+8).to_le_bytes());
    ops.extend([vec![40,40,2,1,1], exact]);
    for (i,data) in ops.into_iter().enumerate() {
        b.expr.len=data.len() as u32;
        p.code.to_mut().truncate(start as usize);
        p.code.to_mut().extend(data);
        p.bindings.to_mut()[0]=b;
        record(&format!("role-code-{i}"),&p);
    }
    p.bindings.to_mut()[0].kind=BindingKind::Style;
    record("role-code-wrong-kind",&p);
    p.bindings.to_mut()[0].kind=BindingKind::Prop;
    for event in [EventKind::Submit, EventKind::Input, EventKind::Change] {
        p.handlers[0].event=event;
        record("role-other-event",&p);
    }
    let role = p.bindings.get(0).unwrap();
    let other = exact_plan::BindingsRow { id:20, ..role };
    let mut site = p.nodes.get(0).unwrap();
    site.bindings.start=1;
    site.bindings.len=2;
    site.handlers.start=1;
    let mut key=p.handlers[0].clone();
    key.event=EventKind::Key;
    p.handlers.push(key);
    *p.bindings.to_mut()=vec![other,other,role];
    *p.nodes.to_mut()=vec![site];
    record("role-second-binding",&p);
    site.handlers.start=0;
    p.nodes.to_mut()[0]=site;
    record("role-key-offset",&p);
    *p.nodes.to_mut()=vec![site;32];
    *p.bindings.to_mut()=vec![other;11];
    record("role-table-boundaries",&p);
}
