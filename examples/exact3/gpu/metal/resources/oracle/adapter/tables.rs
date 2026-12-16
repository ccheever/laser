pub(super) type Minimum = gm_resource_tables::GmMinimum;

pub(super) fn minimums(mut rows: Vec<Minimum>) -> Result<Vec<Minimum>, String> {
    resource_width(rows.len())?;
    let n = gm_resource_tables::gm_resources_minima(&mut rows).unwrap() as usize;
    assert!(n <= rows.len());
    rows.truncate(n);
    Ok(rows)
}

fn archive_key(seal: &[u8; 32], stages: &[MetalStageSlots], d: &PipelineDesc) -> Vec<u8> {
    // Preparation emits vertex then optional fragment in K order.
    let vertex = stages.first().unwrap_or_else(|| panic!("{}", resource_failure(12))).entry_msl.as_bytes();
    let fragment = stages.get(1).map(|s| s.entry_msl.as_bytes());
    let depth = d.depth.as_ref().map(|s| pixel_format(s.format).0 as u64);
    let targets = d.targets.iter().map(|t| {
        let mut row = gm_resource_registry::GmTargetKey {
            format: pixel_format(t.format).0 as u64, mask: t.write_mask, ..Default::default()
        };
        if let Some(b) = &t.blend {
            row.blend = 1;
            row.src_rgb = factor(b.color.src).0 as u64;
            row.dst_rgb = factor(b.color.dst).0 as u64;
            row.op_rgb = blend_op(b.color.operation).0 as u64;
            row.src_alpha = factor(b.alpha.src).0 as u64;
            row.dst_alpha = factor(b.alpha.dst).0 as u64;
            row.op_alpha = blend_op(b.alpha.operation).0 as u64;
        }
        row
    }).collect::<Vec<_>>();
    ordered_key(seal, vertex, fragment, samples(d.samples) as u64, depth, &targets)
}

pub(super) fn collect(entries: &mut Vec<archive::Entry>, input: archive::Entry) {
    let mut cursor = gm_resource_registry::GmResourceProbe::default();
    loop {
        let row = entries.get(cursor.index as usize).map(|e| (0, e.1.as_slice()));
        if probe(&mut cursor, true, row, 0, &input.1) { break; }
    }
    if let Some(at) = (cursor.token as usize).checked_sub(1) {
        entries.insert(at, input);
    }
}

fn publish_compute(id: u32, mut item: ComputeState) -> Object {
    let [x, y, z] = item.slots.workgroup_size;
    assert!(gm_resource_tables::gm_resources_compute(id, x, y, z, &mut item.metadata).unwrap());
    Object::ComputePipeline(Box::new(item))
}
