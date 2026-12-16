    let rows: Vec<u32> = scene.nodes.iter().flat_map(|n| [
        n.node, n.children_offset, n.children_count, n.x.to_bits(), n.y.to_bits(), n.width.to_bits()
    ]).collect();
    crate::record(serde_json::json!(["scene", rows, scene.children,
        [list.y.to_bits(), row.x.to_bits(), row.width.to_bits()]]));
