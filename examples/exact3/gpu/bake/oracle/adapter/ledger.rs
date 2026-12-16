fn ledger_bytes(rows: &[ShaderRequest<'_>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for row in rows {
        bytes.extend(row.source_sha256);
        bytes.extend((row.wgsl.len() as u64).to_le_bytes());
        bytes.extend(row.wgsl.as_bytes());
        append_layouts(&mut bytes, row.vertices);
    }
    bytes
}

pub(crate) fn append_layouts(bytes: &mut Vec<u8>, layouts: &[VertexLayout]) {
    bytes.extend((layouts.len() as u64).to_le_bytes());
    for layout in layouts {
        bytes.extend(layout.stride.to_le_bytes());
        bytes.push(layout.step.clone() as u8);
        bytes.extend((layout.attributes.len() as u64).to_le_bytes());
        for a in &layout.attributes {
            bytes.push(a.format.clone() as u8);
            bytes.extend(a.offset.to_le_bytes());
            bytes.extend(a.location.to_le_bytes());
        }
    }
}
