use crate::{ffi, list};
use exact_gpu_device::{VertexAttribute, VertexFormat, VertexLayout, VertexStep};

include!(concat!(env!("S"), "/rust_rows.rs"));

fn project(mode: u32, data: &[u32]) -> (u64, Vec<u32>) {
    let mut result = vec![0; data.len()];
    let code = ffi::gb_fields(mode, data, &mut result).unwrap();
    if code >> 32 == 0 {
        result.truncate(code as usize)
    } else {
        result.clear()
    }
    (code, result)
}

fn sample(mode: u32, data: &[u32], want: Vec<u32>, emit: bool) {
    let target = (want.len() as u64, want);
    if emit {
        println!("rows {mode} {} {}", list(data), list(&target.1));
    } else {
        assert_eq!(project(mode, data), target, "mode {mode} {data:?}");
    }
}

pub fn run(n: usize, emit: bool) {
    let mut seed = 73423u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 5
    };
    let mut module=naga::front::wgsl::parse_str(
        "@vertex fn z(@location(7) a:u32)->@builtin(position) vec4f{return vec4f();}
         @vertex fn a(@location(7) b:f32)->@builtin(position) vec4f{return vec4f();}
         @fragment fn f(@location(0) x:vec2f,@location(1) @interpolate(flat) y:u32,@location(2) @interpolate(flat) z:i32)->@location(0) vec4f{return vec4f();}"
    ).unwrap();
    let mut layouts = [VertexLayout {
        stride: 4,
        step: VertexStep::Vertex,
        attributes: vec![
            VertexAttribute {
                format: VertexFormat::Float32,
                offset: 0,
                location: 7,
            },
            VertexAttribute {
                format: VertexFormat::Uint32,
                offset: 0,
                location: 7,
            },
        ],
    }];
    for i in 0..n {
        let len = if emit { i % 10 } else { next() as usize % 13 };
        let vals = (0..len)
            .map(|_| (next() % 4, next() % 4))
            .collect::<Vec<_>>();
        let fields = vals.iter().flat_map(|&(a, b)| [a, b]).collect::<Vec<_>>();
        let locs = vals.iter().map(|v| v.0).collect::<Vec<_>>();
        sample(0, &fields, original_binding_order(&vals), emit);
        sample(1, &locs, original_input_set(locs.clone()), emit);
        let mut raw = vec![];
        for (arg, (kind, width)) in
            module.entry_points[2]
                .function
                .arguments
                .iter_mut()
                .zip([(2, 2), (1, 1), (0, 1)])
        {
            let Some(naga::Binding::Location { location, .. }) = &mut arg.binding else {
                panic!()
            };
            *location = next() % 8;
            raw.extend([*location, kind, width]);
        }
        let interfaces = crate::reflect::interfaces(&module).unwrap();
        let want = interfaces[2]
            .inputs
            .iter()
            .flat_map(|v| [v.location, v.kind as u32, v.components])
            .collect();
        sample(2, &raw, want, emit);
        let mut attributes = vec![];
        for a in &mut layouts[0].attributes {
            a.location = next() % 3 + 6;
            a.format = if next() % 2 == 0 {
                VertexFormat::Float32
            } else {
                VertexFormat::Uint32
            };
            attributes.extend([a.location, a.format.clone() as u32]);
        }
        let answer = crate::reflect::vertex_types(&module, &[&layouts]);
        let code = match answer {
            Ok(()) => 0,
            Err(msg) => {
                let first = layouts[0]
                    .attributes
                    .iter()
                    .position(|a| a.location == 7)
                    .unwrap();
                let entry = if msg.contains("entry a's") {
                    1
                } else {
                    assert!(msg.contains("entry z's"));
                    0
                };
                (((first + 1) as u64) << 32) | entry
            }
        };
        if emit {
            println!("conflict {} {code}", list(&attributes));
        } else {
            assert_eq!(
                ffi::gb_conflict(b"za", &[7, 1, 0, 1, 7, 2, 1, 1], &attributes).unwrap(),
                code,
                "{attributes:?}"
            );
        }
        let tag = (i % 8) as u32;
        let mut dims = [next() % 4, next() % 4, next() % 4];
        let (status, expected) = original_stage(tag, dims);
        if emit {
            println!("stage {tag} {} {status} {}", list(&dims), list(&expected));
        } else {
            let src = dims;
            assert_eq!(
                (ffi::gb_stage_kind(tag, &mut dims).unwrap(), dims),
                (status, expected),
                "{tag} {src:?}"
            );
        }
    }
    if !emit {
        println!(
            "fields_bindings {n}\nfields_locations {n}\nfields_interfaces {n}\nvertex_conflicts {n}\nshader_stages {n}"
        );
    }
}
