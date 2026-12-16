use exact_engine_api::Mounted;
pub fn project(nodes: &[Mounted]) -> Vec<u8> {
    let mut b = vec![];
    let size = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
    for node in nodes {
        b.push(node.node.is_some() as u8);
        if let Some(id) = node.node {
            b.extend(id.to_le_bytes());
        }
        b.extend(node.site.to_le_bytes());
        b.push(node.keys.is_some() as u8);
        if let Some(keys) = &node.keys {
            b.extend(size(keys.len()));
            for k in keys {
                b.extend(size(k.len()));
                b.extend(k.as_bytes());
            }
        }
        b.push(node.test_id.is_some() as u8);
        if let Some(id) = &node.test_id {
            b.extend(size(id.len()));
            b.extend(id.as_bytes());
        }
    }
    b
}
