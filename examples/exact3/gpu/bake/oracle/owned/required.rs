use crate::{ffi, hex, list};
use exact_gpu_device::*;
use exact_gpu_manifest::*;
include!(concat!(env!("S"), "/requested_original.rs"));
pub fn run(n: usize, emit: bool) {
    let tr = exact_gpu_bake::translate_metal(
        "@vertex fn v()->@builtin(position) vec4f{return vec4f(0.);}",
        &[],
    )
    .unwrap();
    let abi = MetalAbi {
        manifest_version: 0,
        target: MetalTarget::MacOs,
        min_os: String::new(),
        msl_version: (2, 4),
        math_mode: MetalMathMode::Safe,
        preserve_invariance: true,
        bounds_check_policy: String::new(),
        translator_version: String::new(),
        compiler_version: String::new(),
    };
    let mut variant = BakedMetalVariant {
        key: ShaderKey([0; 32]),
        vertex_layouts_hash: [0; 32],
        vertex_layouts: vec![],
        abi,
        reflection: tr.reflection,
        stages: tr.stages,
        manifest_sha256: [0; 32],
        libraries: vec![],
    };
    let mut keys = [0; 128];
    keys[64] = 1;
    let mut seed = 327857839u32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let stage = [Stages::Vertex, Stages::Fragment, Stages::Compute][i % 3];
        let text = match (i / 3) % 6 {
            0 => "v",
            1 => "",
            2 => "méta",
            3 => "v\0",
            4 => "\n",
            _ => "像",
        };
        let mut name = text.as_bytes().to_vec();
        if (i / 3) % 9 == 8 {
            name.push((i % 256) as u8);
        }
        if !emit && seed % 3 == 0 {
            name.extend(seed.to_le_bytes());
        }
        let slot = &mut variant.stages[0];
        slot.stage = if (i / 3) % 4 == 1 {
            Stages::VertexFragment
        } else {
            stage
        };
        slot.entry_wgsl = text.into();
        let entry = &mut variant.reflection.entries[0];
        entry.stage = if (i / 3) % 4 == 2 {
            Stages::VertexFragment
        } else {
            stage
        };
        entry.name = if (i / 3) % 4 == 3 { "x" } else { text }.into();
        let mut bytes = text.as_bytes().to_vec();
        let len = bytes.len() as u32;
        bytes.extend(entry.name.as_bytes());
        let fields = [
            0,
            stage as u32,
            0,
            len,
            0,
            4 + stage as u32,
            0,
            len,
            1,
            slot.stage as u32,
            0,
            len,
            1,
            4 + entry.stage as u32,
            len,
            entry.name.len() as u32,
        ];
        let code = variant.stage(&name, stage).is_none() as u32;
        let text = missing(stage, &name);
        if emit {
            println!(
                "required {} {} {} {} {code} {}",
                list(&fields),
                hex(&bytes),
                stage as u32,
                hex(&name),
                hex(text.as_bytes())
            );
        } else {
            keys[64..].fill(0);
            keys[64 + i % 64] = 1;
            if i % 13 == 0 && !name.is_empty() {
                let at = i % name.len();
                name[at] ^= 1;
            }
            let code = variant.stage(&name, stage).is_none() as u32;
            let text = missing(stage, &name);
            assert_eq!(
                ffi::gb_required(&keys, &bytes, &fields, &keys[64..], stage as u32, &name).unwrap(),
                code,
                "{name:?} {fields:?} {bytes:?}"
            );
            let mut dst = [0; 256];
            let used = ffi::gb_required_error(stage as u32, &name, &mut dst).unwrap();
            assert_eq!(&dst[..used as usize], text.as_bytes(), "{stage:?} {name:?}");
        }
    }
    if !emit {
        println!("recorded_stages {n}\nrecorded_errors {n}");
    }
}
