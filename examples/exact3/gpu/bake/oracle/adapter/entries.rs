fn entry_packet(entries: &[ShaderEntryReflection], layouts: &[VertexLayout]) -> Vec<u8> {
    let mut bytes = Vec::new();
    crate::game::append_layouts(&mut bytes, layouts);
    for e in entries {
        bytes.push(e.stage.clone() as u8);
        bytes.extend((e.vertex_inputs.len() as u64).to_le_bytes());
        for location in &e.vertex_inputs {
            bytes.extend(location.to_le_bytes());
        }
    }
    bytes
}
