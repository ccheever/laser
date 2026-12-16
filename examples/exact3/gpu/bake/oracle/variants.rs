// Run the original planner up to the first platform call. Observe the
// source and layout of each call and the shader chosen for each request.
use exact_gpu_device::*;
use exact_gpu_manifest::vertex_layouts_digest as layout_key;
use exact_gpu_manifest::*;
use std::collections::BTreeMap;
include!(concat!(env!("S"), "/observe.rs"));
include!("adapter/events.rs");

const VERTEX: &[u8] =
    b"@vertex fn v(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{return vec4f(f32(i));}";
const UNUSED: &[u8] = b"@fragment fn f()->@location(0) vec4f{return vec4f(1);}";

pub fn vectors() {
    // (kind, handle index, generation, source or stride)
    let cases: &[&[[u32; 4]]] = &[
        &[],
        &[
            [0, 1, 2, 0],
            [0, 2, 2, 1],
            [2, 1, 2, 8],
            [2, 1, 2, 16],
            [2, 1, 2, 8],
        ],
        &[
            [0, 1, 2, 0],
            [0, 2, 2, 1],
            [2, 1, 2, 16],
            [2, 1, 2, 8],
            [2, 1, 2, 16],
        ],
        &[[0, 1, 2, 0], [0, 1, 2, 1], [2, 1, 2, 8], [3, 1, 2, 0]],
        &[[0, 1, 2, 0], [1, 1, 2, 0], [0, 1, 2, 1], [3, 1, 2, 0]],
        &[[0, 1, 2, 0], [1, 1, 3, 0], [2, 1, 2, 8], [2, 1, 2, 8]],
        &[[0, 1, 2, 0], [0, 1, 3, 1], [2, 1, 2, 8], [2, 1, 3, 4]],
        &[[0, 1, 2, 0], [0, 2, 2, 1], [3, 1, 2, 0], [3, 2, 2, 0]],
        &[[0, 1, 2, 0], [1, 1, 2, 0]],
        &[[0, 1, 2, 0], [1, 1, 2, 0], [2, 1, 2, 8]],
        &[[0, 1, 2, 0], [3, 1, 3, 0]],
        &[[0, 1, 2, 0], [2, 2, 2, 4]],
        &[[2, 1, 2, 8]],
        &[[3, 1, 2, 0]],
        &[[4, 0, 0, 0], [3, 0, 0, 0]],
        &[[0, 1, 2, 0], [4, 0, 0, 0], [3, 0, 0, 0], [2, 1, 2, 4]],
        &[
            [0, 0, 0, 1],
            [0, 1, 0, 0],
            [2, 1, 0, 8],
            [2, 1, 0, 20],
            [2, 1, 0, 16],
            [2, 1, 0, 4],
            [2, 1, 0, 32],
            [2, 1, 0, 4],
            [3, 0, 0, 0],
        ],
    ];
    for &case in cases {
        let mut frames = vec![];
        for &[kind, i, g, value] in case {
            let h = Handle::new(i, g);
            let entry = ByteRange {
                offset: 0,
                length: 1,
            };
            let mut bytes = vec![b'v'];
            let command = match kind {
                0 => {
                    bytes = if value == 0 { VERTEX } else { UNUSED }.to_vec();
                    Command::CreateShaderModule(
                        h,
                        ByteRange {
                            offset: 0,
                            length: bytes.len() as u32,
                        },
                        Capabilities::default(),
                    )
                }
                1 => Command::Destroy(Kind::ShaderModule, Handle::new(i, g)),
                2 => Command::CreateRenderPipeline(
                    Handle::new(1, 1),
                    PipelineDesc {
                        layout: Handle::new(0, 1),
                        shader: h,
                        vertex_entry: entry,
                        fragment_entry: None,
                        vertices: vec![VertexLayout {
                            stride: value.into(),
                            step: VertexStep::Vertex,
                            attributes: vec![],
                        }],
                        targets: vec![],
                        depth: None,
                        topology: Topology::TriangleList,
                        strip_index: None,
                        samples: SampleCount::One,
                        cull: Cull::None,
                        front: FrontFace::Ccw,
                    },
                ),
                3 => Command::CreateComputePipeline(
                    Handle::new(0, 1),
                    ComputePipelineDesc {
                        layout: Handle::new(0, 1),
                        shader: h,
                        entry,
                    },
                ),
                _ => {
                    Command::CreateBakedShaderModule(h, ShaderKey([7; 32]), Capabilities::default())
                }
            };
            frames.push(Frame {
                commands: vec![command],
                bytes,
            });
        }
        let (frames, sources) = exact_gpu_bake::rewrite_frames_source_only(&frames).unwrap();
        let (ops, hashes, _) = events(&frames);
        let keys = sources.iter().flat_map(|s| s.key.0).collect::<Vec<_>>();
        let mut jobs = vec![];
        let mut requested = vec![];
        let code = match observe(&frames, &sources) {
            Ok((entries, extra, shader_keys)) => {
                requested = shader_keys;
                jobs = entries;
                u32::from(extra)
            }
            Err(e) => {
                assert_eq!(
                    exact_gpu_bake::rewrite_frames(
                        &frames,
                        MetalTarget::MacOs,
                        MetalMathMode::Safe
                    )
                    .err()
                    .unwrap(),
                    e
                );
                match e.as_str() {
                    "pipeline shader missing from recording" => 2,
                    "compute pipeline shader missing from recording" => 3,
                    _ => panic!("{e}"),
                }
            }
        };
        println!(
            "variants {} {} {} {} {} {}",
            crate::list(&ops),
            crate::hex(&keys),
            crate::hex(&hashes),
            code,
            crate::hex(&jobs),
            crate::hex(&requested)
        );
    }
    for stride in [0, 4, 8, 16, 32, u64::MAX] {
        let layouts = if stride == 0 {
            vec![]
        } else {
            vec![VertexLayout {
                stride,
                step: VertexStep::Vertex,
                attributes: vec![],
            }]
        };
        let mut bytes = vec![];
        crate::ledger::append_layouts(&mut bytes, &layouts);
        println!(
            "layout {} {}",
            crate::hex(&bytes),
            crate::hex(&layout_key(&layouts))
        );
    }
}
