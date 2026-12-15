// The window owner supplies admitted pitch. Its selection module decides
// which enclosing lists count and whether virtualized sites remain.
fn contained(plan:&Plan,id:usize)->bool {
    use exact_kernel_style::NodeType;
    let r=&plan.regions[id];
    let (mut parent,mut arm)=(r.parent,r.arm);
    let mut ancestors=Vec::new();
    loop {
        if let Some(site)=parent {
            let node=plan.node(site);
            let tag=match NodeType::from_wire(node.node_type){
                Some(NodeType::List)=>4 | ((crate::list_window::pitch(plan,site).is_some() as u32)<<8),
                Some(NodeType::ScrollView)=>3,
                _=>0
            };
            ancestors.push(tag);
            (parent,arm)=(node.parent,node.arm);
        }else if let Some(a)=arm {
            let owner=plan.region(plan.arm(a).region);
            (parent,arm)=(owner.parent,owner.arm);
        }else{break}
    }
    let answer=k::window::web_window_contains(&ancestors,2).unwrap();
    // CHECK_REGION
    answer
}

fn containment(plan:&Plan)->bool {
    let sites=plan.nodes.iter().enumerate().map(|(i,n)| {
        let admitted=crate::list_window::pitch(plan,exact_plan::NodesId(i as u32)).is_some();
        let prop=n.bindings.iter().any(|id|{
            let b=plan.binding(id);
            b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::Virtualized as u16
        });
        admitted as u8 | ((prop as u8)<<1)
    }).collect::<Vec<_>>();
    let answer=k::window::web_window_summary(&sites).unwrap()&2!=0;
    // CHECK_CONTAINMENT
    answer
}
