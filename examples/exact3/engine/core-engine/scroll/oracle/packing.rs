fn record_pack(t: &Tables, rev: &exact_scene::Revision, tag: u32, made: usize, applied: usize) {
    use serde_json::json;
    use std::io::Write;
    let items = t.items.iter().map(|v| (v.node.node,v.node.generation,&v.children)).collect::<Vec<_>>();
    let texts = t.sides.texts.values().map(|(r,s)| (r.node,s)).collect::<Vec<_>>();
    let rows = rev.nodes.iter().map(|n| (n.node,n.generation,n.children_offset,n.children_count)).collect::<Vec<_>>();
    let labels = rev.texts.iter().map(|r| (r.node,r.text_offset,r.text_count)).collect::<Vec<_>>();
    let h = rev.header;
    let data = json!([tag,made,applied,[h.session,h.generation,h.revision,h.base,h.whole,h.roots],
        t.roots,items,texts,rows,rev.children,labels,rev.utf8]);
    let mut out = std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var_os("CE_PACK_LOG").unwrap()).unwrap();
    writeln!(out,"{data}").unwrap();
}
