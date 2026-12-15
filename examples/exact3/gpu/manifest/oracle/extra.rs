use super::*;
pub fn more() {
    artifacts();
    for a in 0..13 {
        for b in 0..13 {
            emit(0, 0, &[a, b], "bindings");
        }
    }
    let mut seed = 0x826e2015u32;
    for n in 0..=130 {
        let data: Vec<u8> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        for op in [3, 6] {
            emit(op, 0, &data, "padding");
        }
        if n % 4 == 0 {
            for op in [11, 12] {
                emit(op, 0, &data, "words");
            }
        }
    }
}

pub(super) fn fixture(op: u32) -> Vec<u8> {
    let data = std::fs::read(concat!(env!("S"), "/vectors")).unwrap();
    let mut s = &data[..];
    while !s.is_empty() {
        let [id, _, n, err, m, k] = std::array::from_fn(|_| take::<u32>(&mut s) as usize);
        if id == op as usize && err == 0 {
            return s[..n].to_vec();
        }
        s = &s[n + m + k..];
    }
    panic!("missing fixture {op}")
}

fn file(op: u32, packed: &[u8]) {
    let v = emit(op, 0, packed, "codec");
    assert_eq!(v[0], 0);
    let bytes = &v[1..];
    emit(op + 1, 0, bytes, "codec");
    let mut seed = 0x73eaa12u32;
    for i in 0..45 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = seed as usize % bytes.len();
        let mut b = bytes.to_vec();
        b[p] ^= 1 << (i % 8);
        emit(op + 1, 0, &b, "file-random");
        if i < 10 {
            emit(op + 1, 0, &b[..p], "file-cut");
        }
    }
    let mut b = bytes.to_vec();
    b.push(0);
    emit(op + 1, 0, &b, "extended");
    emit(op, 0, &[0; 8], "empty");
}

fn artifacts() {
    let metal: Vec<BakedMetalVariant> = unpack(&fixture(24));
    edges::namespaces(&metal[0]);
    listings(&metal[0]);
    edges::cases(&metal[0], &metal[1], &fixture(8));
    unicode(&metal[0], unpack(&fixture(18)));
    file(24, &pack(&metal));
    for m in &metal {
        for name in ["test", "bad"] {
            emit(2, 0, &[pack(m), name.as_bytes().to_vec()].concat(), "stage");
        }
        for e in &m.reflection.entries {
            emit(1, 0, &[pack(e), pack(&m.vertex_layouts)].concat(), "serves");
        }
    }
    let fields = pack(&vec![Some(0u8), None, Some(255), Some(0), Some(7)]);
    emit(19, 0, &fields, "callbacks");
    emit(
        20,
        0,
        &[fields, pack(&vec![0u64, u64::MAX, u32::MAX as u64, 77])].concat(),
        "pack",
    );
    for wgsl in ["", "@vertex fn vs() {}", "λ\0🙂"] {
        emit(5, 0, wgsl.as_bytes(), "shader");
    }
    let mut m = metal[0].clone();
    for i in 0..14 {
        let mut v = m.clone();
        let st = &mut v.stages[0];
        match i {
            0 => st.bindings[0].binding_array_size = Some(1),
            1 => st.sizes_buffer_fields[0] = Some(17),
            2 => st.needs_sizes_buffer = false,
            3 => st.max_texture_slot = 3,
            4 => st.bindings.clear(),
            5 => st.bindings[0].binding = 2,
            6 => st.entry_msl.clear(),
            7 => st.entry_wgsl = "not\n\"λ".into(),
            8 => st.bindings[0].stage = Stages::Fragment,
            9 => v.abi.compiler_version.clear(),
            10 => v.abi.bounds_check_policy.clear(),
            11 => v.libraries[0][40] = 99,
            12 => st.sizes_buffer_slot = Some(29),
            _ => st.bindings[0].buffer = None,
        }
        v.manifest_sha256 = wire::metal_digest(&v);
        emit(18, 0x101f1f00, &pack(&v), "metal-errors");
    }
    let source = SourceShaderEntry {
        key: m.key,
        wgsl: "λ🙂".into(),
        reflection: m.reflection.clone(),
    };
    emit(
        30,
        0,
        &[
            pack(&source.key),
            pack(&source.wgsl),
            pack(&source.reflection),
        ]
        .concat(),
        "source",
    );
    let mut raw = encode_metal_manifest(&metal).unwrap();
    let os = raw.windows(4).position(|b| b == b"14.0").unwrap();
    for bad in [
        b"\xff".as_slice(),
        b"\xc0\x80",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe0\x80\x80",
    ] {
        raw[os..os + bad.len()].copy_from_slice(bad);
        emit(25, 0, &raw, "utf8");
    }
    for text in ["a\0\u{7}", "b\t\r\\", "µ\u{200b}\u{300}", "漢字🙂"] {
        let mut v = m.clone();
        v.stages[0].entry_wgsl = text.into();
        emit(18, 0x101f1f00, &pack(&v), "debug");
    }
    let mut lib = m.libraries[0].clone();
    let pos = lib.windows(4).position(|s| s == b"TYPE").unwrap();
    lib[pos + 6] = 42;
    emit(21, 0, &lib, "unknown-stage");
    for at in [24, 32, 44, 52, 58, pos + 4, pos + 7] {
        let mut b = lib.clone();
        b[at] = 255;
        emit(21, 0, &b, "library-bounds");
    }
    let mut other = m.clone();
    other.libraries[0] = lib;
    other.manifest_sha256 = wire::metal_digest(&other);
    emit(18, 0x101f1f00, &pack(&other), "wrong-stage");
    let mut missing = m.reflection.entries[0].clone();
    missing.vertex_inputs = vec![2, 1];
    emit(
        1,
        0,
        &[pack(&missing), pack(&metal[1].vertex_layouts)].concat(),
        "missing-input",
    );
    m.libraries.clear();
    emit(24, 0, &pack(&vec![m]), "metal-missing");
    let mut vk: BakedVulkanShader = unpack(&fixture(15));
    audit::imports(&vk);
    vk.reflection.entries[0]
        .bindings
        .push(ShaderBindingReflection {
            group: 1,
            binding: 3,
            kind: BindingKind::Texture,
            visibility: Stages::Vertex,
            min_binding_size: 99,
        });
    vk.interfaces[0].outputs.push(Varying {
        kind: ScalarKind::Uint,
        components: 2,
        location: 1,
    });
    vk.manifest_sha256 = vk.digest();
    audit::more(&metal[0], &vk);
    audit::boundaries(&metal, &vk, &fixture(8));
    edges::graphics(&vk);
    file(26, &pack(&vec![vk.clone()]));
    emit(
        16,
        0,
        &[pack(&vk.interfaces[0]), pack(&StageInterface::default())].concat(),
        "feeds",
    );
    let mut dx = BakedDxilShader {
        reflection: vk.reflection.clone(),
        vertex_layouts: vk.vertex_layouts.clone(),
        interfaces: vk.interfaces.clone(),
        manifest_sha256: [0; 32],
        containers: vec![fixture(8)],
    };
    dx.manifest_sha256 = dx.digest();
    file(28, &pack(&vec![dx.clone()]));
    values::examples(&metal, &vk, &dx);
    emit(9, 0, &pack(&dx), "dx-digest");
    for i in 0..10 {
        let mut d = dx.clone();
        let mut v = vk.clone();
        match i {
            0 => {
                d.containers.clear();
                v.interfaces.clear();
            }
            1 => {
                d.vertex_layouts.clear();
                v.vertex_layouts.clear();
            }
            2 => {
                d.reflection.entries[0].bindings[0].group = 255;
                v.interfaces[0].outputs[0].components = 5;
            }
            3 => {
                d.manifest_sha256[0] ^= 1;
                v.manifest_sha256[0] ^= 1;
            }
            4 => {
                d.containers[0][24] ^= 1;
                v.modules[0][0] = 0;
            }
            5 => {
                d.containers[0][32] = 252;
                v.modules[0].extend([3 << 16 | 11, 1, 0]);
            }
            6 => {
                d.containers[0][40] = 99;
                v.modules[0][8] = 3;
            }
            7 => {
                d.containers[0][44] = 0;
                v.reflection.entries[0].bindings[0].visibility = Stages::Compute;
            }
            8 => {
                d.reflection.entries.clear();
                v.reflection.entries.clear();
            }
            _ => {
                d.containers[0].clear();
                v.modules[0].clear();
            }
        }
        emit(10, 0, &pack(&d), "dx-verify");
        emit(15, 0, &pack(&v), "vk-verify");
        emit(26, 0, &pack(&vec![v]), "vk-order");
        emit(28, 0, &pack(&vec![d]), "dx-order");
    }
    emit(26, 0, &pack(&vec![vk.clone(), vk]), "vk-duplicate");
    emit(28, 0, &pack(&vec![dx.clone(), dx]), "dx-duplicate");
}

pub(super) mod fixture_library {
    include!(concat!(env!("S"), "/listing.rs"));
}
fn unicode(m: &BakedMetalVariant, mut first: BakedMetalVariant) {
    first.stages[0].entry_wgsl = "a\u{558}".into();
    emit(18, 0x101f1f00, &pack(&first), "audit-0558");
    for scalar in [
        'ࠀ',
        '\u{800}',
        '\u{558}',
        '\u{115f}',
        '\u{1160}',
        '\u{3164}',
        '\u{ffa0}',
        '\u{3fc3f}',
        '\u{3fc40}',
        '\u{10ffff}',
        '\u{7f}',
        '\u{80}',
        '\u{1f}',
        ' ',
        '\u{10000}',
    ] {
        let mut v = m.clone();
        let text = scalar.to_string();
        v.reflection.entries[0].name = text.clone();
        emit(18, 0x101f1f00, &pack(&v), "escaped-entry");
        emit(24, 0, &pack(&vec![v]), "escaped-file");
        let mut v = m.clone();
        v.libraries[0] = fixture_library::listing(&[(&text, 0)]);
        v.manifest_sha256 = wire::metal_digest(&v);
        emit(18, 0x101f1f00, &pack(&v), "escaped-library");
    }
}

// Exercise the actual two diagnostics, including Rust Debug's special
// handling of ASCII escapes. The last batch may be short.
#[cfg(sweep)]
pub fn sweep() {
    mod native {
        include!(concat!(env!("S"), "/abi/gm.rs"));
    }
    fn check(v: &BakedMetalVariant, case: &str, first: u32) {
        let want = v.verify(MetalTarget::MacOs, 31, 31, 16).unwrap_err();
        let mut actual = vec![0; want.len()];
        let got = native::gm_call(18, 0x101f1f00, &pack(v), &mut actual);
        assert_eq!(
            got,
            Ok((1 << 32) | want.len() as u64),
            "{case} batch {first:X}"
        );
        assert_eq!(actual, want.as_bytes(), "{case} batch {first:X}");
    }
    let metal: Vec<BakedMetalVariant> = unpack(&fixture(24));
    let mut count = 0;
    let mut batches = 0;
    let mut scalars = (0..=char::MAX as u32).filter_map(char::from_u32);
    loop {
        let names: String = scalars.by_ref().take(256).collect();
        let Some(first) = names.chars().next() else {
            break;
        };
        let mut v = metal[0].clone();
        v.stages[0].entry_wgsl = names.clone();
        check(&v, "entry", first as u32);
        let mut v = metal[0].clone();
        v.libraries[0] = fixture_library::listing(&[(&names, 0)]);
        v.manifest_sha256 = wire::metal_digest(&v);
        check(&v, "library", first as u32);
        count += names.chars().count();
        batches += 1;
    }
    println!("{count} Unicode scalars in {batches} batches per message matched");
    super::generated::run();
}

fn listings(m: &BakedMetalVariant) {
    let lib = fixture_library::listing(&[("prefix", 2), ("next", 1)]);
    let mut wrong = m.clone();
    wrong.libraries[0] = lib.clone();
    wrong.manifest_sha256 = wire::metal_digest(&wrong);
    emit(18, 0x101f1f00, &pack(&wrong), "compute-function-list");
    for n in [4, 24, 32, 39, 40, 44] {
        emit(21, 0, &lib[..n], "library-short-header");
    }
    for tag in [b"TYPE", b"NAME"] {
        let mut bad = lib.clone();
        let offset = lib.windows(4).position(|x| x == tag).unwrap();
        bad[offset] = b'Z';
        emit(21, 0, &bad, "missing-tag");
    }
    for size in [0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, u32::MAX] {
        let mut bad = lib.clone();
        bad[44..48].copy_from_slice(&size.to_le_bytes());
        emit(21, 0, &bad, "group-width");
    }
}
