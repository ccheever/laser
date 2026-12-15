use super::*;

pub fn imports(vk: &BakedVulkanShader) {
    for next in [0x10000, 0x10100] {
        for count in [5, 6] {
            let mut v = vk.clone();
            let mut module = vec![
                0x07230203,
                0x10300,
                0,
                1,
                0,
                (count << 16) | 11,
                1,
                0x4c534c47,
                0x6474732e,
                0x3035342e,
            ];
            if count == 6 {
                module.push(0);
            }
            module.extend([next, 0x4000f, 0, 7, 0x7376]);
            v.modules[0] = module;
            v.manifest_sha256 = v.digest();
            let case = if count == 5 {
                "unterminated-import"
            } else {
                "terminated-import"
            };
            emit(15, 0, &pack(&v), case);
            let bundle = pack(&vec![v]);
            emit(26, 0, &bundle, case);
            let file = [
                b"EXVKMNF1".as_slice(),
                &pack(&VULKAN_SHADER_ABI.to_string()),
                &bundle,
            ]
            .concat();
            emit(27, 0, &file, case);
        }
    }
}

pub fn boundaries(metal: &[BakedMetalVariant], vk: &BakedVulkanShader, dx: &[u8]) {
    let m = &metal[0];
    let mut raw = encode_metal_manifest(&metal[..1]).unwrap();
    let i = raw.len() - m.libraries[0].len() - 16;
    raw[i..i + 8].copy_from_slice(&2u64.to_le_bytes());
    emit(25, 0, &raw, "short-library-list");
    let mut raw = encode_metal_manifest(&metal[1..]).unwrap();
    let format = 12 + 8 + 96 + 8 + 8 + 1 + 8;
    assert_eq!(raw[format], 5);
    raw[format] = 6;
    emit(25, 0, &raw, "format-6");
    let mut a = m.clone();
    a.reflection.entries[0].stage = Stages::Fragment;
    emit(
        2,
        0,
        &[pack(&a), a.stages[0].entry_wgsl.as_bytes().to_vec()].concat(),
        "stage-mismatch",
    );
    let mut a = m.clone();
    let st = &mut a.stages[0];
    st.sizes_buffer_slot = None;
    st.sizes_buffer_fields.clear();
    st.needs_sizes_buffer = false;
    st.max_buffer_slot = 1;
    a.manifest_sha256 = wire::metal_digest(&a);
    emit(18, 0x101f1f00, &pack(&a), "pulling-without-sizes");
    let mut lib = m.libraries[0].clone();
    let t = lib.windows(4).position(|s| s == b"TYPE").unwrap();
    lib[t - 1] = 1;
    emit(21, 0, &lib, "name-terminator");
    let mut lib = m.libraries[0].clone();
    let size = u64::from_le_bytes(lib[32..40].try_into().unwrap());
    lib[32..40].copy_from_slice(&(size + 1).to_le_bytes());
    lib.push(0);
    emit(21, 0, &lib, "trailing-in-list");
    let mut d = dx.to_vec();
    d[32..36].copy_from_slice(&((dx.len() - 8) as u32).to_le_bytes());
    d[dx.len() - 4..].fill(0);
    emit(8, 0, &d, "last-offset");
    d[28..32].copy_from_slice(&(((dx.len() - 32) / 4) as u32).to_le_bytes());
    emit(8, 0, &d, "last-count");
    let mut d = dx.to_vec();
    d[4..20].fill(0);
    d[19] = 1;
    emit(8, 0, &d, "last-signature-byte");
    for cap in [9, 43, 44, 50, 51, 52, 4433, 4434] {
        let mut v = vk.clone();
        v.modules[0] = vec![
            0x07230203, 0x10300, 0, 1, 0, 0x20011, cap, 0x4000f, 0, 7, 0x7376,
        ];
        emit(11, 0, &common::words(&v.modules[0]), "capability");
        v.manifest_sha256 = v.digest();
        emit(15, 0, &pack(&v), "capability");
    }
    emit(
        12,
        0,
        &common::words(&[
            0x07230203, 0x10300, 0, 1, 0, 0x4000f, 5, 7, 0x7376, 0x70010, 7, 17, 1, 2, 3, 4,
        ]),
        "long-local-size",
    );
    let mut v = vk.clone();
    v.reflection.entries[0].name = "abcd".into();
    v.modules[0] = vec![0x07230203, 0x10300, 0, 1, 0, 0x4000f, 0, 7, 0x64636261];
    v.manifest_sha256 = v.digest();
    emit(15, 0, &pack(&v), "no-entry-nul");
    let mut v = vk.clone();
    v.vertex_layouts = vec![[1; 32], [2; 32], [2; 32]];
    v.manifest_sha256 = v.digest();
    emit(15, 0, &pack(&v), "last-layout-duplicate");
    let mut v = vk.clone();
    let bindings = &mut v.reflection.entries[0].bindings;
    bindings.push(bindings[0].clone());
    v.manifest_sha256 = v.digest();
    emit(15, 0, &pack(&v), "duplicate-binding");
    let mut v = vk.clone();
    v.reflection.entries[0].stage = Stages::Compute;
    emit(15, 0, &pack(&v), "compute-outputs");
    for (loc, limits) in [
        (0, [4u32, 3, 1]),
        (u32::MAX, [4, 4, 1]),
        (1 << 30, [4, 4, 1]),
    ] {
        let mut vertex = vk.interfaces[0].clone();
        vertex.outputs[0].location = loc;
        let mut frag = StageInterface::default();
        frag.inputs = vertex.outputs.clone();
        for f in [Some(frag), None] {
            emit(
                17,
                0,
                &[pack(&limits), pack(&0u64), pack(&vertex), pack(&f)].concat(),
                "location-limits",
            );
        }
    }
    for stage in [Stages::Vertex, Stages::Fragment] {
        let mut v = vk.clone();
        let mut e = v.reflection.entries[0].clone();
        e.stage = stage;
        v.reflection.entries.push(e);
        emit(26, 0, &pack(&vec![v]), "identity-stage");
    }
}

pub fn more(m: &BakedMetalVariant, vk: &BakedVulkanShader) {
    let words = [
        0x07230203, 0x10300, 0, 1, 0, 0x4000f, 5, 7, 0x7376, 0x60010, 7, 17, 1, 2, 3,
    ];
    emit(12, 0, &common::words(&words), "local");
    for (i, x) in [
        (5, 0),
        (5, 0x30000f),
        (6, 0),
        (9, 0x70010),
        (10, 8),
        (11, 16),
        (12, 0),
        (13, 0),
        (14, 0),
    ] {
        let mut altered = words;
        altered[i] = x;
        emit(12, 0, &common::words(&altered), "local-boundary");
    }
    for raw in [
        vec![0x10011, 9],
        vec![0x10011],
        vec![0x20011],
        vec![0, 0x20011, 4433],
        vec![0x30011, 4434, 0],
    ] {
        emit(
            11,
            0,
            &common::words(&[words[..5].to_vec(), raw].concat()),
            "f16-short",
        );
    }
    for i in 0..12 {
        let mut v = vk.clone();
        let e = &mut v.reflection.entries[0];
        let a = &mut v.interfaces[0];
        let words = &mut v.modules[0];
        match i {
            0 => e.stage = Stages::VertexFragment,
            1 => words[3] = 0,
            2 => words[4] = 1,
            3 => words.truncate(5),
            4 => words.extend([0x10011]),
            5 => a.outputs[0].components = 0,
            6 => a.outputs.push(a.outputs[0].clone()),
            7 => a.inputs = a.outputs.clone(),
            8 => {
                e.stage = Stages::Compute;
                a.inputs = std::mem::take(&mut a.outputs);
            }
            9 => {
                let mut b = e.bindings[0].clone();
                b.group = 0;
                e.bindings.push(b);
            }
            10 => {
                let mut b = e.bindings[0].clone();
                b.binding = 4;
                e.bindings.push(b);
            }
            _ => {
                e.name.clear();
                *words = vec![0x07230203, 0x10300, 0, 1, 0, 0x4000f, 0, 7, 0];
            }
        }
        v.manifest_sha256 = v.digest();
        emit(15, 0, &pack(&v), "vulkan-boundary");
    }
    let bytes = encode_metal_manifest(std::slice::from_ref(m)).unwrap();
    let abi = 20 + 96 + 8;
    let entry = bytes.windows(4).position(|x| x == b"test").unwrap();
    for (p, x) in [
        (abi + 4, 7),
        (entry + 4, 4),
        (entry + 4 + 1 + 8 + 8, 4),
        (entry + 4 + 1 + 8 + 9, 13),
    ] {
        let mut b = bytes.clone();
        b[p] = x;
        emit(25, 0, &b, "tag-upper-bound");
    }
    for i in 0..11 {
        let mut a = m.clone();
        let stage = &mut a.stages[0];
        match i {
            0 => a.reflection.entries[0].bindings.clear(),
            1 => stage.bindings[0].buffer = Some(31),
            2 => stage.sizes_buffer_fields = vec![],
            3 => stage.max_sampler_slot = 1,
            4 => stage.max_buffer_slot = 29,
            5 => stage.has_vertex_pulling = false,
            _ => {
                for j in 0..4 {
                    let mut e = a.reflection.entries[0].clone();
                    let mut stage = a.stages[0].clone();
                    e.name = format!("test{j}");
                    stage.entry_wgsl = e.name.clone();
                    stage.entry_msl = format!("fn{j}");
                    a.reflection.entries.push(e);
                    a.stages.push(stage);
                    a.libraries.push(a.libraries[0].clone());
                }
                let duplicate = if i == 9 { 4 } else { 3 };
                a.stages[duplicate].entry_msl = a.stages[1].entry_msl.clone();
                if i == 10 {
                    a.stages[duplicate].max_sampler_slot = 1;
                }
                if i == 7 {
                    a.stages[2].max_sampler_slot = 2;
                }
                if i == 8 {
                    a.reflection.entries[2].name = a.reflection.entries[0].name.clone();
                    a.reflection.entries[3].stage = Stages::VertexFragment;
                }
            }
        }
        emit(18, 0x101f1f00, &pack(&a), "slot-priority");
    }
}
