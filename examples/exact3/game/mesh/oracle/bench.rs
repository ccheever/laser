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
fn main() {
    let k = std::env::args().nth(1).unwrap() == "K";
    let m = models()[0].clone();
    let p = convert(m.clone());
    let mut total = 0u64;
    let start = std::time::Instant::now();
    if k {
        for _ in 0..2000 {
            let mut producer = port::Meshes::new();
            for _ in 0..16 {
                total += u64::from(producer.model(black_box(p.clone())).0);
            }
            black_box(producer);
        }
    } else {
        for _ in 0..2000 {
            let mut producer = Meshes::new();
            for _ in 0..16 {
                total += u64::from(producer.model(black_box(m.clone())).0);
            }
            black_box(producer);
        }
    }
    println!("{} {total}", start.elapsed().as_nanos());
}
