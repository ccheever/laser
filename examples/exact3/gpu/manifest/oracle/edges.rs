use super::*;

// Structural errors must be reported before seals and semantic checks.
pub fn cases(m: &BakedMetalVariant, second: &BakedMetalVariant, dx: &[u8]) {
    let file = encode_metal_manifest(std::slice::from_ref(m)).unwrap();
    let st = &m.stages[0];
    let reflection = 20 + 96 + pack(&m.vertex_layouts).len() + pack(&m.abi).len();
    let stages = reflection + pack(&m.reflection).len();
    let bindings = stages + 8 + pack(&st.entry_wgsl).len() + pack(&st.entry_msl).len() + 1;
    for (offset, min) in [(reflection + 32, 25), (stages, 59), (bindings, 13)] {
        for delta in [0, 1, 2] {
            let mut data = file[..offset + 8 + min * 2 + delta].to_vec();
            data[offset..offset + 8].copy_from_slice(&2u64.to_le_bytes());
            emit(25, 0, &data, "room-after-variable-element");
        }
    }
    for needle in [
        b"test".as_slice(),
        b"restrict",
        b"naga-",
        b"fixture",
        b"14.0",
    ] {
        for (i, _) in file
            .windows(needle.len())
            .enumerate()
            .filter(|(_, s)| *s == needle)
        {
            for b in [0x80, 0xff] {
                let mut data = file.clone();
                data[i] = b;
                emit(25, 0, &data, "field-utf8");
            }
        }
    }
    let mut e = m.reflection.entries[0].clone();
    e.stage = Stages::Fragment;
    e.vertex_inputs = vec![99];
    emit(
        1,
        0,
        &[pack(&e), pack(&m.vertex_layouts)].concat(),
        "nonvertex",
    );
    let mut layouts = second.vertex_layouts.clone();
    let mut attr = layouts[0].attributes[0].clone();
    attr.location = 2;
    layouts[0].attributes.push(attr);
    emit(4, 0, &pack(&layouts), "multiple-attributes");
    for stage in 0..4 {
        emit(8, stage, dx, "all-stages");
    }
    for offset in [0, 20, 36] {
        let mut d = dx.to_vec();
        d[offset] ^= 1;
        emit(8, 0, &d, "container-magic");
    }
    for len in [31, 32, 44, 45, 46, 47, 48] {
        let mut d = dx[..len].to_vec();
        d[24..28].copy_from_slice(&(len as u32).to_le_bytes());
        if len >= 44 {
            d[40..44].fill(0);
        }
        emit(8, 0, &d, "container-short-program");
    }
}

pub fn graphics(vk: &BakedVulkanShader) {
    let mut empty = vk.clone();
    empty.reflection.entries.clear();
    empty.vertex_layouts.clear();
    empty.interfaces.clear();
    empty.modules.clear();
    empty.manifest_sha256 = empty.digest();
    emit(15, 0, &pack(&empty), "empty-not-compute");
    for targets in [0u64, 1, 2] {
        for max in [7u32, 8, 9] {
            let mut fragment = StageInterface::default();
            fragment.outputs = vk.interfaces[0].outputs.clone();
            let raw = [
                pack(&[max, 8, 2]),
                pack(&targets),
                pack(&vk.interfaces[0]),
                pack(&Some(fragment)),
            ]
            .concat();
            emit(17, 0, &raw, "exact-limits");
        }
    }
    for stages in [[0, 1, 0], [1, 0, 1], [0, 1, 3]] {
        let mut shader = vk.clone();
        let entry = shader.reflection.entries[0].clone();
        shader.reflection.entries = stages
            .into_iter()
            .map(|s| {
                let mut e = entry.clone();
                e.stage = match s {
                    0 => Stages::Vertex,
                    1 => Stages::Fragment,
                    _ => Stages::Compute,
                };
                e
            })
            .collect();
        emit(26, 0, &pack(&vec![shader]), "same-name-stages");
    }
}

pub fn namespaces(m: &BakedMetalVariant) {
    let mut v = m.clone();
    v.stages[0].sizes_buffer_slot = Some(30);
    v.stages[0].sizes_buffer_fields[0] = Some(30);
    v.manifest_sha256 = wire::metal_digest(&v);
    assert_eq!(
        &emit(18, 0x101f1f00, &pack(&v), "m-sizes-self-field")[1..],
        b"size field names an unbound buffer"
    );
    v.stages[0].bindings[0].buffer = Some(254);
    v.stages[0].sizes_buffer_fields[0] = Some(254);
    for max in [254, 30] {
        v.stages[0].max_buffer_slot = max;
        v.manifest_sha256 = wire::metal_digest(&v);
        assert_eq!(
            emit(18, 0x101fff00, &pack(&v), "m-maxima-slot-254")[0],
            u8::from(max != 254)
        );
    }
    emit(
        2,
        1,
        &[pack(m), m.stages[0].entry_wgsl.as_bytes().to_vec()].concat(),
        "wrong-stage-same-name",
    );
    for kind in [
        BindingKind::Sampler,
        BindingKind::ComparisonSampler,
        BindingKind::Texture,
    ] {
        let mut a = m.clone();
        let mut b = a.reflection.entries[0].bindings[0].clone();
        b.binding = 2;
        b.kind = kind;
        a.reflection.entries[0].bindings.push(b);
        let mut slot = a.stages[0].bindings[0].clone();
        slot.binding = 2;
        slot.buffer = None;
        if kind == BindingKind::Texture {
            slot.texture = Some(0)
        } else {
            slot.sampler = Some(0)
        }
        a.stages[0].bindings.push(slot);
        a.manifest_sha256 = wire::metal_digest(&a);
        emit(18, 0x101f1f00, &pack(&a), "distinct-slot-spaces");
        a.stages[0].bindings[1].binding = 3;
        emit(18, 0x101f1f00, &pack(&a), "binding-only");
        a.stages[0].bindings[1].binding = 2;
        a.stages[0].bindings[1].sampler = None;
        a.stages[0].bindings[1].texture = None;
        emit(18, 0x101f1f00, &pack(&a), "namespace-only");
    }
}
