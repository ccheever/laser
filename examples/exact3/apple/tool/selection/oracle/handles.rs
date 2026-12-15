fn handle_record(p:&Plan) {handle_detail(p,None)}
fn handle_detail(p:&Plan,preload:Option<u32>) {
    let v=views::project(p);
    println!("{}",json!({"invalid_handles":invalid_handles(p),"preload":preload,
        "sites":views::sites(p),"nodes":hex(&v.nodes),"bindings":hex(&v.bindings),
        "pool":hex(&p.code),"events":hex(&v.events)}));
}

fn handle_cases(bound:&Plan) {
    use exact_plan::{BindingsRow,NodesId,Code};
    let mut p=bound.clone();
    let mut n=p.nodes.get(0).unwrap();
    n.arm=None;
    n.parent=None;
    n.handlers.start=0;
    n.handlers.len=0;
    n.bindings.start=0;
    n.bindings.len=1;
    let mut b=p.bindings.get(0).unwrap();
    b.kind=BindingKind::Prop;
    let mut direct=vec![];
    for name in ["main","other"] {
        let key=p.strings.len() as u32;
        p.strings.push(name);
        let offset=p.code.len() as u32;
        p.code.to_mut().push(2);
        p.code.to_mut().extend(key.to_le_bytes());
        p.code.to_mut().push(40);
        direct.push(Code{offset,len:6});
    }
    let computed=Code{offset:p.code.len() as u32,len:2};
    p.code.to_mut().extend([3,40]);
    let mut ev=p.handlers[0].clone();
    let mut parent=n;
    parent.parent=Some(NodesId(0));
    parent.bindings.start=1;
    let mut handle=n;
    handle.parent=Some(NodesId(1));
    handle.bindings.start=2;
    handle.bindings.len=2;
    handle.handlers.start=1;
    for (kind,other) in [(75,75),(76,76),(75,76),(76,75),(44,44)] {
        for (root,target,name) in [(1,0,direct[0]),(0,0,direct[0]),(0,1,direct[0]),
                                   (1,1,direct[0]),(1,0,computed)] {
            *p.bindings.to_mut()=vec![
                BindingsRow{id:44,expr:direct[root],..b},BindingsRow{id:44,expr:direct[target],..b},
                BindingsRow{id:kind,expr:direct[1],..b},BindingsRow{id:other,expr:name,..b}];
            for bits in [0,1,2,4,6,7] {
                p.handlers=vec![ev.clone()];
                for (mask,event) in [(1,EventKind::Heightrelease),(2,EventKind::Transformgeometry),
                                     (4,EventKind::Transformrelease)] {
                    if bits&mask!=0 {
                        ev.event=event;
                        p.handlers.push(ev.clone());
                    }
                }
                handle.handlers.len=(p.handlers.len()-1) as u32;
                *p.nodes.to_mut()=vec![n,parent,handle];
                handle_record(&p);
            }
        }
    }
    // A reused scratch row must not invent a second matching ID
    // on a root with no ID property at all.
    *p.bindings.to_mut()=vec![BindingsRow{id:45,expr:direct[1],..b},
        BindingsRow{id:44,expr:direct[0],..b},BindingsRow{id:75,expr:direct[0],..b}];
    ev.event=EventKind::Heightrelease;
    p.handlers=vec![ev];
    handle.handlers.start=0;
    handle.handlers.len=1;
    handle.bindings.len=1;
    *p.nodes.to_mut()=vec![n,parent,handle];
    let key=u32::from_le_bytes(p.code(direct[0])[1..5].try_into().unwrap());
    handle_detail(&p,Some(key));
    *p.nodes.to_mut()=vec![];
    handle_record(&p);
}
