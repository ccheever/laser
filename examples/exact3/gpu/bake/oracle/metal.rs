use exact_gpu_device::{VertexLayout, VertexStep};
pub fn vectors() {
    let unit = include_str!(concat!(env!("RUST_TREE"), "/gpu/bake/src/tests.rs"));
    let integration = include_str!(concat!(env!("RUST_TREE"), "/gpu/bake/tests/bake.rs"));
    entries(integration);
    let sizes = unit
        .split_once("let shader = Shader::parse(\n        \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let compute = unit
        .split_once("fn compute_metal_translation_and_bake_and_vulkan_bake")
        .unwrap()
        .1
        .split_once("let wgsl = \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let resources = integration
        .split_once("const RESOURCES: &str = \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    for (text, n) in [
        (sizes, 2),
        (resources, 0),
        (resources, 2),
        (compute, 0),
        (compute, 3),
        (
            "@vertex fn v()->@builtin(position) vec4f {return vec4f();}",
            0,
        ),
    ] {
        let layouts = vec![
            VertexLayout {
                stride: 8,
                step: VertexStep::Vertex,
                attributes: vec![]
            };
            n
        ];
        let tr = exact_gpu_bake::translate_metal(text, &layouts).unwrap();
        let shader = crate::reflect::Shader::parse(text).unwrap();
        for (i, stage) in tr.stages.iter().enumerate() {
            let entry = &tr.reflection.entries[i];
            let mut runtime = vec![];
            for (h, var) in shader.module.global_variables.iter() {
                if shader.module.types[var.ty]
                    .inner
                    .needs_host_buffer_byte_size(&shader.module.types)
                {
                    let b = var.binding.unwrap();
                    runtime.extend([
                        (!shader.info.get_entry_point(i)[h].is_empty()) as u32,
                        b.group,
                        b.binding,
                    ]);
                }
            }
            let bindings = entry
                .bindings
                .iter()
                .flat_map(|b| [b.group, b.binding, b.kind as u32])
                .collect::<Vec<_>>();
            let mut output = vec![
                stage.sizes_buffer_slot.map_or(256, u32::from),
                stage.max_buffer_slot.into(),
                stage.max_texture_slot.into(),
                stage.max_sampler_slot.into(),
                stage.vertex_buffer_slots.len() as u32,
                stage.sizes_buffer_fields.len() as u32,
            ];
            for b in &stage.bindings {
                output.push(match (b.buffer, b.texture, b.sampler) {
                    (Some(s), None, None) => s as u32,
                    (None, Some(s), None) => 256 + s as u32,
                    (None, None, Some(s)) => 512 + s as u32,
                    _ => panic!(),
                });
            }
            output.extend(stage.vertex_buffer_slots.iter().copied().map(u32::from));
            output.extend(
                stage
                    .sizes_buffer_fields
                    .iter()
                    .map(|s| s.map_or(256, u32::from)),
            );
            println!(
                "slots {} {n} {} {} {}",
                stage.stage as u32,
                crate::list(&bindings),
                crate::list(&runtime),
                crate::list(&output)
            );
        }
    }
}

use exact_gpu_device::ShaderEntryReflection;
include!(concat!(env!("S"), "/entries.rs"));
fn entries(text: &str) {
    use exact_gpu_device::{VertexAttribute, VertexFormat};
    let wgsl = text
        .split_once("const ENTRIES: &str = \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    for n in 0..3 {
        let layouts = (0..n)
            .map(|location| VertexLayout {
                stride: if location == 0 { 8 } else { 12 },
                step: VertexStep::Vertex,
                attributes: vec![VertexAttribute {
                    format: if location == 0 {
                        VertexFormat::Float32x2
                    } else {
                        VertexFormat::Float32x3
                    },
                    offset: 0,
                    location,
                }],
            })
            .collect::<Vec<_>>();
        let result = exact_gpu_bake::translate_metal(wgsl, &layouts).unwrap();
        let list = &result.reflection.entries;
        let selected = result
            .stages
            .iter()
            .map(|s| list.iter().position(|e| e.name == s.entry_wgsl).unwrap() as u32)
            .collect::<Vec<_>>();
        println!(
            "hold {} {}",
            crate::hex(&entry_packet(list, &layouts)),
            crate::list(&selected)
        );
    }
    let source = text
        .split_once("let e=shader_key(\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let err = exact_gpu_bake::shader_key(source).unwrap_err();
    println!(
        "override {} {}",
        crate::hex(b"radius"),
        crate::hex(err.as_bytes())
    );
}
