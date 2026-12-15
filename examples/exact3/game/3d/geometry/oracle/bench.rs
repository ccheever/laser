// Each path owns a newly allocated mesh. Word paths hand the caller two
// contiguous buffers. Typed Rust stops before serializing the vertices.
use exact_game_3d::Shape;
use std::{hint::black_box, time::Instant};
type Mesh = (Vec<u32>, Vec<u32>);
fn pack(shape: Shape) -> Mesh {
    let mut words = Vec::with_capacity(7 * shape.vertices.len());
    for v in shape.vertices {
        let p = v.position;
        let n = v.normal;
        words.extend([
            p.x.to_bits(),
            p.y.to_bits(),
            p.z.to_bits(),
            n.x.to_bits(),
            n.y.to_bits(),
            n.z.to_bits(),
            u32::from_le_bytes(v.colour),
        ]);
    }
    (words, shape.indices)
}
fn native(radius: f32, detail: u32, seed: u32) -> Mesh {
    let r = radius.to_bits();
    let plan = k::g3_shape_organic_plan(1, r, 0, detail).unwrap();
    assert_eq!(plan.status, 0);
    let mut v = vec![0; plan.completed as usize * 7];
    let mut ix = vec![0; plan.remaining as usize];
    let m = k::g3_shape_boulder(r, detail, seed, &mut v, &mut ix).unwrap();
    assert_eq!(m.vertex_count as usize * 7, v.len());
    assert_eq!(m.index_count as usize, ix.len());
    (v, ix)
}
fn sample(path: usize) -> u128 {
    let start = Instant::now();
    for i in 0u32..96 {
        let d = black_box(i % 3 + 1);
        let seed = black_box(i.wrapping_mul(0x9e3779b9));
        let r = black_box(1.75);
        match path {
            1 => {
                black_box(native(r, d, seed));
            }
            2 => {
                black_box(Shape::boulder(r, d, seed));
            }
            _ => {
                black_box(pack(Shape::boulder(r, d, seed)));
            }
        }
    }
    start.elapsed().as_nanos()
}
fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        sample(arg.parse().unwrap());
        return;
    }
    for i in 0u32..96 {
        let seed = i.wrapping_mul(0x9e3779b9);
        assert_eq!(
            pack(Shape::boulder(1.75, i % 3 + 1, seed)),
            native(1.75, i % 3 + 1, seed)
        );
    }
    println!("boulders,meshes=96,detail=1..3");
    println!("pair,rust_ns,k_ns,typed_rust_ns,rust_repeat_ns");
    for i in 0..13 {
        let mut times = [0; 4];
        for j in if i % 2 == 0 {
            [0, 1, 2, 3]
        } else {
            [3, 2, 1, 0]
        } {
            times[j] = sample([0, 1, 2, 0][j]);
        }
        if i > 1 {
            println!(
                "{},{},{},{},{}",
                i - 1,
                times[0],
                times[1],
                times[2],
                times[3]
            );
        }
    }
}
