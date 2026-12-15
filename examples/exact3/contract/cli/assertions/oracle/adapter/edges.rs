fn reader_edges(c: &Component, target: &str, injectors: &BTreeMap<String,Vec<String>>) -> Vec<u8> {
    let mut edges = Vec::new();
    let mut edge = |tag: u8, from:&str, to:&str| {
        edges.push(tag);
        edges.extend_from_slice(from.as_bytes());
        edges.push(0);
        edges.extend_from_slice(to.as_bytes());
        edges.push(0);
    };
    for d in &c.derives {
        for name in collect_ident_refs(&d.expr) { edge(1,&name,&d.name); }
    }
    for r in &c.resources {
        for e in r.args.iter().chain(&r.gate) {
            for name in collect_ident_refs(e) { edge(2,&name,&r.name); }
        }
    }
    for p in &c.provides {
        for name in collect_ident_refs(&p.expr) { edge(3,&name,&p.name); }
    }
    for (name,components) in injectors {
        for component in components { edge(4,name,component); }
    }
    let names = std::iter::once(target)
        .chain(c.derives.iter().map(|d| d.name.as_str()))
        .chain(c.resources.iter().map(|r| r.name.as_str()));
    for name in names {
        for reader in component_readers(c,name) {
            if reader=="view" { edge(5,name,""); }
        }
    }
    edges
}
