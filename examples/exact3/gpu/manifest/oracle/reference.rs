#![allow(private_interfaces, dead_code, unused_imports)]
use exact_gpu_device::*;
use exact_gpu_manifest::{dxil::*, vulkan::*, *};
use std::io::{Read as _, Write as _};
mod audit;
#[path = "adapter/common.rs"]
mod common;
mod edges;
#[cfg(sweep)]
mod generated;
#[path = "extra.rs"]
mod extra;
mod values {
    macro_rules! lend_object {
        ($($unused:tt)*) => {};
    }
    include!("adapter/values.rs");
    include!("value_vectors.rs");
}
mod wire {
    include!(concat!(env!("S"), "/transport.rs"));
    pub fn trace(m: &[BakedMetalVariant]) -> Vec<u8> {
        let mut w = Writer::default();
        w.elements(m);
        let mut v = vec![];
        for span in w.spans {
            let min = w
                .counts
                .iter()
                .find(|x| x.0 == span.start)
                .map_or(0, |x| x.1);
            v.extend(common::words(&[span.len() as u32, min as u32]));
        }
        v
    }
    pub fn take<T: Field>(s: &mut &[u8]) -> T {
        let mut r = Reader(s);
        let v = T::get(&mut r).unwrap();
        *s = r.0;
        v
    }
}
mod private {
    include!(concat!(env!("S"), "/private.rs"));
}
use wire::{pack, take, unpack};
fn reference(op: u32, cfg: u32, mut s: &[u8]) -> Result<Vec<u8>, String> {
    let stage = || unpack::<Stages>(&[cfg as u8]);
    let words = || {
        s.chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect::<Vec<_>>()
    };
    let mut b = Vec::new();
    match op {
        0 => b.push(binding_kind_compatible(unpack(&s[..1]), unpack(&s[1..])) as u8),
        1 => b.push(serves(&take(&mut s), &unpack::<Vec<_>>(s)) as u8),
        2 => {
            let v: BakedMetalVariant = take(&mut s);
            if let Some(m) = v.stage(s, stage()) {
                let index = v
                    .reflection
                    .entries
                    .iter()
                    .position(|e| std::ptr::eq(e, m.entry))
                    .unwrap();
                b = common::words(&[index as u32, m.library as u32]);
            }
        }
        3 => b = sha256(s).to_vec(),
        4 => b = vertex_layouts_digest(&unpack::<Vec<_>>(s)).to_vec(),
        5 => b = shader_text_key(std::str::from_utf8(s).unwrap()).0.to_vec(),
        6 => b = container_checksum(s).to_vec(),
        7 => b = private::md5(s).to_vec(),
        8 => check_container(
            s,
            &ShaderEntryReflection {
                name: "v".into(),
                stage: stage(),
                bindings: vec![],
                vertex_inputs: vec![],
            },
        )?,
        9 => b = unpack::<BakedDxilShader>(s).digest().to_vec(),
        10 => unpack::<BakedDxilShader>(s).verify()?,
        11 => b.push(spirv_uses_f16(&words()) as u8),
        12 => b = common::words(&spirv_compute_local_size(&words())?),
        13 => b.push(unpack::<BakedVulkanShader>(s).requires_shader_f16() as u8),
        14 => b = unpack::<BakedVulkanShader>(s).digest().to_vec(),
        15 => unpack::<BakedVulkanShader>(s).verify()?,
        16 => take::<StageInterface>(&mut s).feeds(&unpack(s))?,
        17 => {
            let limits = take(&mut s);
            let targets = take::<u64>(&mut s) as usize;
            let v: StageInterface = take(&mut s);
            v.pair(
                unpack::<Option<StageInterface>>(s).as_ref(),
                limits,
                targets,
            )?
        }
        18 => {
            let [t, x, y, z] = cfg.to_le_bytes();
            unpack::<BakedMetalVariant>(s).verify(unpack(&[t]), x, y, z)?
        }
        19 | 20 => {
            let fields: Vec<Option<u8>> = take(&mut s);
            let mut values = if op == 20 {
                unpack::<Vec<u64>>(s)
            } else {
                vec![0; fields.len()]
            }
            .into_iter();
            let m = MetalStageSlots {
                entry_wgsl: String::new(),
                entry_msl: String::new(),
                stage: Stages::Vertex,
                bindings: vec![],
                vertex_buffer_slots: vec![],
                sizes_buffer_slot: None,
                sizes_buffer_fields: fields,
                needs_sizes_buffer: false,
                has_vertex_pulling: false,
                max_buffer_slot: 0,
                max_texture_slot: 0,
                max_sampler_slot: 0,
                workgroup_size: [0; 3],
            };
            let packed = m.pack_sizes_buffer(|slot| {
                b.push(slot);
                values.next().unwrap()
            });
            if op == 20 {
                b = pack(&packed)
            }
        }
        21 => {
            for (name, kind) in private::functions(s)? {
                b.extend(common::words(&[
                    (name.as_ptr() as usize - s.as_ptr() as usize) as u32,
                    name.len() as u32,
                ]));
                b.push(kind.map_or(255, |x| x as u8))
            }
        }
        22 => b = wire::metal_digest(&unpack(s)).to_vec(),
        23 => {
            let v: BakedMetalVariant = unpack(s);
            b = pack(&BakedMetalVariant::new(
                v.vertex_layouts,
                v.abi,
                v.reflection,
                v.stages,
                v.libraries,
            ))
        }
        24 => b = encode_metal_manifest(&unpack::<Vec<_>>(s))?,
        25 => b = pack(&decode_metal_manifest(s)?),
        26 => b = encode_vulkan_manifest(&unpack::<Vec<_>>(s))?,
        27 => b = pack(&decode_vulkan_manifest(s)?),
        28 => b = encode_dxil_manifest(&unpack::<Vec<_>>(s))?,
        29 => b = pack(&decode_dxil_manifest(s)?),
        30 => {
            let _v = SourceShaderEntry {
                key: take(&mut s),
                wgsl: take(&mut s),
                reflection: take(&mut s),
            };
            b.push((s.is_empty()) as u8)
        }
        _ => unreachable!(),
    }
    Ok(b)
}

fn emit(op: u32, cfg: u32, s: &[u8], case: &str) -> Vec<u8> {
    let (flag, b) = match reference(op, cfg, s) {
        Ok(b) => (0, b),
        Err(e) => (1, e.into_bytes()),
    };
    store(op, cfg, s, case, flag, b)
}
fn store(op: u32, cfg: u32, s: &[u8], case: &str, flag: u32, b: Vec<u8>) -> Vec<u8> {
    let mut frame = common::words(&[
        op,
        cfg,
        s.len() as u32,
        flag,
        b.len() as u32,
        case.len() as u32,
    ]);
    frame.extend(s);
    frame.extend(&b);
    frame.extend(case.as_bytes());
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(concat!(env!("S"), "/vectors"))
        .unwrap();
    f.write_all(&frame).unwrap();
    [&[flag as u8][..], &b].concat()
}
fn main() {
    #[cfg(sweep)]
    if std::env::args().nth(1).as_deref() == Some("sweep") {
        extra::sweep();
        return;
    }
    let a: Vec<_> = std::env::args().collect();
    if a.len() == 1 {
        extra::more();
        return;
    }
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let b = emit(a[1].parse().unwrap(), a[2].parse().unwrap(), &s, &a[3]);
    std::io::stdout().write_all(&b).unwrap();
}
