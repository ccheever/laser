pub(super) type Minimum = gm_resource_tables::GmMinimum;

pub(super) fn minimums(mut rows: Vec<Minimum>) -> Vec<Minimum> {
    let n = gm_resource_tables::gm_resources_minima(&mut rows).unwrap() as usize;
    assert!(n <= rows.len());
    rows.truncate(n);
    rows
}

fn archive_key(seal: &[u8; 32], stages: &[MetalStageSlots], d: &PipelineDesc) -> Vec<u8> {
    let name = |stage| stages.iter().find(|s| s.stage == stage).map(|s| s.entry_msl.as_bytes());
    let vertex = name(Stages::Vertex).expect("prepared vertex function");
    let fragment = name(Stages::Fragment);
    let depth = d.depth.as_ref().map(|s| pixel_format(s.format).0 as u64);
    let targets = d.targets.iter().map(|t| {
        let mut row = gm_resource_tables::GmTargetKey {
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
    let mut bytes = vec![0; 52 + 2 * (vertex.len() + fragment.unwrap_or_default().len()) + 65 * targets.len()];
    let n = gm_resource_tables::gm_resources_key(
        seal, vertex, fragment.unwrap_or_default(), fragment.is_some(), samples(d.samples) as u64,
        depth.is_some(), depth.unwrap_or_default(), &targets, &mut bytes,
    ).unwrap();
    assert_ne!(n, 0);
    bytes.truncate(n as usize);
    bytes
}

pub(super) fn collect(entries: &mut Vec<archive::Entry>, input: archive::Entry) {
    let mut keys = Vec::new();
    let mut offsets = vec![0];
    for (_, key, _) in entries.iter().chain(std::iter::once(&input)) {
        keys.extend_from_slice(key);
        offsets.push(keys.len().try_into().unwrap());
    }
    let at = gm_resource_tables::gm_resources_collect(&keys, &offsets).unwrap();
    if at != u32::MAX {
        entries.insert(at as usize, input);
    }
}

fn publish_compute(id: u32, mut item: ComputeState) -> Object {
    let [x, y, z] = item.slots.workgroup_size;
    assert!(gm_resource_tables::gm_resources_compute(id, x, y, z, &mut item.metadata).unwrap());
    Object::ComputePipeline(Box::new(item))
}
