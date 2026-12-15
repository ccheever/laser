#![allow(dead_code, unused_imports)]
include!(env!("MODELS"));
#[path = "adapter/lib.rs"]
mod port;
use std::hint::black_box;

fn convert(m: Model) -> port::Model {
    port::Model {
        vertices: m
            .vertices
            .into_iter()
            .map(|v| port::Vertex {
                position: v.position,
                colour: v.colour,
            })
            .collect(),
        indices: m.indices,
        parts: m
            .parts
            .into_iter()
            .map(|p| port::Part {
                indices: p.indices,
                pose: p.pose,
                tint: p.tint,
            })
            .collect(),
    }
}
fn outcome(f: impl FnOnce() -> u32 + std::panic::UnwindSafe) -> Result<u32, String> {
    std::panic::catch_unwind(f).map_err(|p| {
        if let Some(text) = p.downcast_ref::<String>() {
            text.clone()
        } else {
            p.downcast_ref::<&str>()
                .expect("unexpected panic")
                .to_string()
        }
    })
}
fn main() {
    let templates = models();
    let mut x = 0x31415926u32;
    let mut n = 0u32;
    let mut accepted = 0u32;
    let hook = std::panic::take_hook();
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut m = templates[(x % 3) as usize].clone();
        let k = (x as usize >> 8) % m.parts.len();
        m.parts[k].tint = x.to_le_bytes();
        let limit = m.indices.len() as u32;
        m.vertices[0].position.x = f32::from_bits(x);
        match i % 16 {
            1 => m.indices[0] = m.vertices.len() as u32,
            2 => m.parts.clear(),
            3 => m.parts[k].indices = 0..0,
            4 => m.parts[k].indices = 1..0,
            5 => m.parts[k].indices = 0..limit + 1,
            6 => m.parts[k].indices = 0..limit - 1,
            7 => {
                m.indices[0] = u32::MAX;
                m.parts.clear()
            }
            8 => m.parts[k].indices = (x % 7)..((x >> 10) % 21),
            9 => m.indices.clear(),
            10 if i % 4096 == 10 => m.parts.resize(
                if x & 0x80000000 == 0 { 256 } else { 257 },
                m.parts[0].clone(),
            ),
            _ => {}
        }
        let p = convert(m.clone());
        if i == 0 {
            std::panic::set_hook(Box::new(|_| {}));
        }
        let left = outcome(|| Meshes::new().linear().model(m).0);
        let right = outcome(|| port::Meshes::new().linear().model(p).0);
        if left != right {
            std::panic::set_hook(hook);
            panic!("model input {i}, generator word {x:08x}, part {k}, Rust {left:?}, K {right:?}");
        }
        accepted += u32::from(left.is_ok());
        n += 1;
    }
    std::panic::set_hook(hook);
    assert!(accepted > 0 && accepted < n);
    println!("{{\"model\":{n}}}");
}
