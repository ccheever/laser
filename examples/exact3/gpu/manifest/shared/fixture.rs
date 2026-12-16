// Emit a real Rust bundle and reference bytes for the external K consumer.
use exact_gpu_device::*;
use exact_gpu_manifest::{decode_vulkan_manifest, encode_vulkan_manifest, vulkan::*};

fn shader(key: [u8; 32], graphics: bool) -> BakedVulkanShader {
    let mut v = BakedVulkanShader {
        reflection: ShaderReflection {
            key: ShaderKey(key),
            entries: vec![],
        },
        vertex_layouts: vec![],
        modules: vec![],
        interfaces: vec![],
        manifest_sha256: [0; 32],
    };
    let mut module = vec![0x07230203, 0x00010300, 0, 2, 0, (2 << 16) | 17, 1];
    if graphics {
        v.vertex_layouts = keys().to_vec();
        let varying = Varying {
            location: 6,
            kind: ScalarKind::Uint,
            components: 3,
        };
        for (stage, model) in [(Stages::Vertex, 0), (Stages::Fragment, 4)] {
            let vertex = stage == Stages::Vertex;
            let mut words = module.clone();
            if !vertex {
                words.extend([(2 << 16) | 17, 4433]);
            }
            words.extend([(4 << 16) | 15, model, 1, 0xbbce]);
            v.modules.push(words);
            v.reflection.entries.push(ShaderEntryReflection {
                name: "λ".into(),
                stage,
                vertex_inputs: if vertex { vec![0, 31] } else { vec![] },
                bindings: [0, 5]
                    .map(|binding| ShaderBindingReflection {
                        group: 3,
                        binding,
                        visibility: stage,
                        kind: BindingKind::StorageRead,
                        min_binding_size: (1u64 << 48) + u64::from(binding),
                    })
                    .to_vec(),
            });
            v.interfaces.push(StageInterface {
                inputs: if vertex { vec![] } else { vec![varying] },
                outputs: vec![
                    Varying {
                        location: 0,
                        kind: ScalarKind::Float,
                        components: 4,
                    },
                    varying,
                ],
            });
        }
    } else {
        module.extend([(4 << 16) | 15, 5, 1, 0x7363, (6 << 16) | 16, 1, 17, 8, 4, 2]);
        v.modules.push(module);
        v.reflection.entries.push(ShaderEntryReflection {
            name: "cs".into(),
            stage: Stages::Compute,
            vertex_inputs: vec![],
            bindings: vec![],
        });
        v.interfaces.push(StageInterface::default());
    }
    v.manifest_sha256 = v.digest();
    v
}
fn keys() -> [[u8; 32]; 3] {
    let mut keys = [[0; 32]; 3];
    keys[0][1] = 255;
    keys[1][0] = 1;
    keys[2][0] = 1;
    keys[2][31] = 3;
    keys
}
fn literal(name: &str, bytes: &[u8]) {
    print!("const GM_VKT_{name}: Slice[u8]=b\"");
    for b in bytes {
        print!("\\x{b:02x}");
    }
    println!("\"");
}
fn main() {
    let keys = keys();
    let expected = [
        shader(keys[0], false),
        shader(keys[1], true),
        shader(keys[2], false),
    ];
    let mut bytes = encode_vulkan_manifest(&expected).unwrap();
    let rows = decode_vulkan_manifest(&bytes).unwrap();
    assert_eq!(rows, expected);
    let body = bytes.len() - 16 - VULKAN_SHADER_ABI.len();
    let count: usize = rows.iter().map(|v| v.modules.len()).sum();
    let total = body + 16 * rows.len() + 12 * count;
    literal("FILE", &bytes);
    literal("EMPTY", &encode_vulkan_manifest(&[]).unwrap());
    for (i, v) in rows.iter().enumerate() {
        literal(&format!("KEY{i}"), &v.reflection.key.0);
        literal(&format!("SEAL{i}"), &v.manifest_sha256);
        for (j, w) in v.modules.iter().enumerate() {
            literal(
                &format!("WORDS{i}{j}"),
                &w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(),
            );
        }
    }
    assert!(!rows[0].requires_shader_f16() && rows[1].requires_shader_f16());
    assert_eq!(
        spirv_compute_local_size(&rows[0].modules[0]).unwrap(),
        [8, 4, 2]
    );
    let seal = bytes
        .windows(32)
        .position(|b| b == rows[2].manifest_sha256)
        .unwrap();
    bytes[seal] ^= 1;
    literal("BAD", &bytes);
    literal(
        "ERROR",
        decode_vulkan_manifest(&bytes).unwrap_err().as_bytes(),
    );
    let tests = include_str!("tests.lsrk.in")
        .replace("TABLE_BYTES", &total.to_string())
        .replace("SHORT_BYTES", &(total - 1).to_string())
        .replace("BODY_BYTES", &body.to_string())
        .replace("SHORT_BODY", &(body - 1).to_string());
    print!("{tests}");
}
