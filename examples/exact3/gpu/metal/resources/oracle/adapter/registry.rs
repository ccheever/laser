fn layout_digest(layouts: &[VertexLayout]) -> [u8; 32] {
    let mut state = [0; 104];
    gm_resource_registry::gm_resources_digest(&mut state, 0, layouts.len() as u64, 0, 0).unwrap();
    for layout in layouts {
        gm_resource_registry::gm_resources_digest(
            &mut state, 1, layout.stride, layout.step as u32, layout.attributes.len() as u64,
        ).unwrap();
        for attr in &layout.attributes {
            gm_resource_registry::gm_resources_digest(
                &mut state, 2, attr.offset, attr.format as u32, attr.location as u64,
            ).unwrap();
        }
    }
    let n = gm_resource_registry::gm_resources_digest(&mut state, 3, 0, 0, 0).unwrap();
    state[..n as usize].try_into().unwrap()
}

fn diagnostic(tag: u32, shader: &[u8; 32], layout: &[u8; 32]) -> String {
    let mut bytes = [0; 416];
    let n = gm_resource_registry::gm_resources_reason(tag, shader, layout, &mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}

fn resource_failure(tag: u32) -> String {
    diagnostic(tag, &[0; 32], &[0; 32])
}

fn probe(cursor: &mut gm_resource_registry::GmResourceProbe, archive: bool,
         row: Option<(u32, &[u8])>, want: u32, name: &[u8]) -> bool {
    let (actual, bytes) = row.unwrap_or_default();
    let start = cursor.offset as usize;
    let end = bytes.len().min(name.len()).min(start + 4096);
    gm_resource_registry::gm_resources_probe(cursor, archive, row.is_none(), want, actual,
        bytes.len() as u64, name.len() as u64, &bytes[start..end], &name[start..end]).unwrap()
}

fn stage_index(variant: &BakedMetalVariant, name: &[u8], stage: Stages) -> Option<usize> {
    let mut cursor = gm_resource_registry::GmResourceProbe::default();
    loop {
        let i = cursor.index as usize;
        let row = match cursor.phase {
            0 => variant.stages.get(i).map(|s| (s.stage as u32, s.entry_wgsl.as_bytes())),
            _ => variant.reflection.entries.get(i).map(|e| (e.stage as u32, e.name.as_bytes())),
        };
        if probe(&mut cursor, false, row, stage as u32, name) {
            return (cursor.token as usize).checked_sub(1);
        }
    }
}

fn resource_width(value: usize) -> Result<u32, String> {
    let mut out = [0];
    if gm_resource_registry::gm_resources_width(value as u64, &mut out).unwrap() {
        Ok(out[0])
    } else {
        Err(resource_failure(13))
    }
}
