use crate::{ffi, hex};
use exact_gpu_device::{
    ShaderEntryReflection, Stages, VertexAttribute, VertexFormat, VertexLayout, VertexStep,
};
use naga::back::msl;
include!(concat!(env!("S"), "/pipeline_original.rs"));
include!(concat!(env!("S"), "/entries.rs"));
pub fn run(n: usize, emit: bool) {
    let mut seed = 975827u32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let count = [0, 1, 2, 30][i / 4 % 4];
        let stage = [
            Stages::Vertex,
            Stages::Fragment,
            Stages::VertexFragment,
            Stages::Compute,
        ][i % 4];
        let code = 1 + i as u32 % 10;
        let limit = if emit {
            [0, 1, 30, 128, 255][i / 10 % 5]
        } else {
            seed as u8
        };
        let answer = message(code, limit);
        let pipeline = original(stage, count).unwrap_or(u32::MAX);
        if emit {
            println!("slottext {code} {limit} {}", hex(answer.as_bytes()));
            println!("pipeline {} {count} {pipeline}", stage as u32);
            continue;
        }
        assert_eq!(
            ffi::gb_pipeline(stage as u32, count).unwrap(),
            pipeline,
            "{stage:?} {count}"
        );
        let mut buf = [0; 128];
        let len = ffi::gb_slot_text(code, limit.into(), &mut buf).unwrap();
        assert_eq!(&buf[..len as usize], answer.as_bytes(), "{code} {limit}");
        let layout = VertexLayout {
            stride: seed as u64,
            step: if i % 3 == 0 {
                VertexStep::Vertex
            } else {
                VertexStep::Instance
            },
            attributes: (0..seed % 4)
                .map(|j| VertexAttribute {
                    offset: j as u64,
                    location: (seed >> 4) % 5 + j,
                    format: VertexFormat::Uint32,
                })
                .collect(),
        };
        let layouts = if seed % 7 == 0 { vec![] } else { vec![layout] };
        let entries = (0..(seed >> 12) % 5)
            .map(|j| ShaderEntryReflection {
                name: String::new(),
                stage: if j == 0 { stage } else { Stages::Vertex },
                bindings: vec![],
                vertex_inputs: (0..(seed >> 14) % 3).map(|k| j + k).collect(),
            })
            .collect::<Vec<_>>();
        let held = entries
            .iter()
            .enumerate()
            .filter(|(_, e)| exact_gpu_manifest::serves(e, &layouts))
            .map(|(i, _)| i as u32)
            .collect::<Vec<_>>();
        let packet = entry_packet(&entries, &layouts);
        let mut dst = [0; 5];
        let used = ffi::gb_hold(&packet, &mut dst).unwrap();
        assert_eq!(&dst[..used as usize], held, "{layouts:?} {entries:?}");
        let mut bytes = Vec::new();
        crate::ledger::append_layouts(&mut bytes, &layouts);
        let mut hash = [0; 32];
        assert!(ffi::gb_layout(&bytes, &mut hash).unwrap());
        assert_eq!(
            hash,
            exact_gpu_manifest::vertex_layouts_digest(&layouts),
            "{layouts:?}"
        );
    }
    if !emit {
        println!("msl_pipeline {n}\nslot_errors {n}\nheld_entries {n}\nlayout_digest {n}");
    }
}
