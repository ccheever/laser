// Rerun the reviewer's large unique-name case, plus a late duplicate.
include!(concat!(env!("S"), "/abi/gm.rs"));
use exact_gpu_device::{ShaderEntryReflection, ShaderKey, ShaderReflection, Stages};
use exact_gpu_manifest::{encode_vulkan_manifest, vulkan::BakedVulkanShader};
use std::time::Instant;

fn main() {
    for n in [2_000, 8_000, 32_000] {
        for repeat in [false, true] {
            let mut entries = Vec::new();
            let mut input = 1u64.to_le_bytes().to_vec();
            input.extend([0; 64]);
            input.extend((n as u64).to_le_bytes());
            for i in 0..n {
                let name = if repeat && i == n - 1 {
                    "vs1".into()
                } else {
                    format!("vs{i}")
                };
                input.extend((name.len() as u64).to_le_bytes());
                input.extend(name.as_bytes());
                input.extend([0; 17]);
                entries.push(ShaderEntryReflection {
                    name,
                    stage: Stages::Vertex,
                    bindings: vec![],
                    vertex_inputs: vec![],
                });
            }
            input.extend([0; 24]);
            let values = [BakedVulkanShader {
                reflection: ShaderReflection {
                    key: ShaderKey([0; 32]),
                    entries,
                },
                vertex_layouts: vec![],
                interfaces: vec![],
                modules: vec![],
                manifest_sha256: [0; 32],
            }];
            let start = Instant::now();
            let expected = encode_vulkan_manifest(&values).unwrap_err();
            let rust = start.elapsed();
            assert_eq!(expected.contains("duplicate"), repeat);
            let mut out = vec![0; n * 4];
            assert_eq!(gm_call(26, 0, &input, &mut out[..4 * n - 1]), Ok(2 << 32));
            let start = Instant::now();
            assert_eq!(
                gm_call(26, 0, &input, &mut out),
                Ok((1 << 32) | expected.len() as u64)
            );
            let k = start.elapsed();
            assert_eq!(&out[..expected.len()], expected.as_bytes());
            println!(
                "entries {n}, bytes {}, repeat {repeat}, Rust {rust:?}, K {k:?}",
                input.len()
            );
        }
    }
}
