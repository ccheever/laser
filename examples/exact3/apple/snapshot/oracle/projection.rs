// A flat loan of the scene provider's header, changed Nodes and children.
// Authored roles and removal keys are separate to preserve ordering.
fn columns(r: &exact_scene::Revision) -> (Vec<u8>,Vec<u32>,Vec<u32>,Vec<u32>) {
    let h=&r.header;
    let mut data=Vec::new();
    for word in [h.session,h.revision,h.base] { data.extend(word.to_le_bytes()); }
    let removed:Vec<_>=r.removals.iter().filter(|v| v.table==exact_scene::Table::Node as u32).collect();
    for word in [h.schema as u32,h.generation as u32,h.whole as u32,h.roots,
        u32::try_from(r.nodes.len()).expect("node count"),u32::try_from(removed.len()).expect("removal count"),
        u32::try_from(r.children.len()).expect("child count"),0] {
        data.extend(word.to_le_bytes());
    }
    let mut rects=Vec::new();
    for n in &r.nodes {
        for v in [n.node,n.generation,n.flags,n.children_offset,n.children_count] { data.extend(v.to_le_bytes()); }
        rects.extend([n.kind,n.x.to_bits(),n.y.to_bits(),n.width.to_bits(),n.height.to_bits()]);
    }
    for r in removed {data.extend(r.table.to_le_bytes()); data.extend(r.key.to_le_bytes());}
    for v in &r.children {data.extend(v.to_le_bytes());}
    let roles=r.roles.iter().flat_map(|r|[r.node,r.role]).collect();
    let removals=r.removals.iter().flat_map(|r|[r.table,r.key as u32]).collect();
    (data,rects,roles,removals)
}
