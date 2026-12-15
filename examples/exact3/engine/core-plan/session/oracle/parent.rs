mod parent_oracle {
    use exact_plan::{Plan, NodesId};
    include!("parent_reference.rs");
}

fn parent_cases() {
    use exact_plan::NodesId;
    use exact_core_plan::WINDOWS;
    let input = include_str!("parent.contract");
    for (name, value) in [("parent_on","true"),("parent_off","false")] {
        let p = contract::compile(&input.replace("virtualized=true", &format!("virtualized={value}"))).unwrap();
        assert!(!parent_oracle::windowed_parent::<0>(&p, NodesId(u32::MAX)));
        record(name,93,"",&[],&[0,u32::MAX.into()],0,&[0]);
        for i in 0..p.nodes.len() {
            let id = NodesId(i as u32);
            let n = p.node(id);
            let mut rows = vec![];
            let mut pool = vec![];
            for bid in n.bindings.iter() {
                let b = p.binding(bid);
                rows.push(((b.kind as u64)<<16) | u64::from(b.id));
                rows.push(((pool.len() as u64)<<32) | u64::from(b.expr.len));
                pool.extend_from_slice(p.code(b.expr));
            }
            let decided = parent_oracle::windowed_parent::<WINDOWS>(&p,id);
            record_bytes(name,93,&pool,&rows,&[WINDOWS.into(),n.node_type.into()],0,&[decided as u64]);
        }
    }
}
