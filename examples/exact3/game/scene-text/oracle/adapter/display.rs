fn shape(desc: &Desc, node: u32) -> String {
    let mut fields = Vec::new();
    let mut pool = Vec::new();
    let nodes: Vec<_> = desc.description.nodes.iter().map(|item| {
        let mut r = st_k::StDisplay::default();
        let cap = |n: Option<u32>| n.map_or(0, |n| u64::from(n)+1);
        match item {
            Node::Leaf(k) => r.bound = u64::from(*k),
            Node::Str(c) => { r.tag = 1; r.bound = cap(*c); }
            Node::Seq { item, cap: c } => { r.tag = 2; r.child = *item; r.bound = cap(*c); }
            Node::Array { item, n } => { r.tag = 3; r.child = *item; r.bound = u64::from(*n); }
            Node::Option(i) => { r.tag = 4; r.child = *i; }
            Node::Hint { node, .. } => { r.tag = 7; r.child = *node; }
            Node::Record(_, names, _, members) | Node::Enum(_, names, members) => {
                if let Node::Record(_, _, form, _) = item {
                    r.tag = 5;
                    r.form = *form as u32;
                } else {
                    r.tag = 6;
                }
                r.at = pool.len().try_into().unwrap();
                pool.extend_from_slice(names[0].as_bytes());
                r.end = pool.len().try_into().unwrap();
                r.child = fields.len().try_into().unwrap();
                r.count = members.len().try_into().unwrap();
                for m in members {
                    let at = pool.len().try_into().unwrap();
                    pool.extend_from_slice(m.name.as_bytes());
                    let unit = pool.len().try_into().unwrap();
                    pool.extend_from_slice(m.unit.as_bytes());
                    fields.push(st_k::StProperty { node: m.node, at, unit, end: pool.len().try_into().unwrap() });
                }
            }
        }
        r
    }).collect();
    let mut dst = vec![0; 256];
    loop {
        let n = st_k::st_display(&nodes, &fields, &pool, node, &mut dst).unwrap();
        if n != -1 {
            dst.truncate(n.try_into().unwrap());
            return String::from_utf8(dst).unwrap();
        }
        let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > dst.len(), "display exceeds the K slice limit");
        dst.resize(next, 0);
    }
}
