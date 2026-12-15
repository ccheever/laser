extern crate alloc;
use std::hint::black_box;
use std::rc::Rc;
use std::time::Instant;

#[allow(dead_code)]
mod rust {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
}
#[allow(dead_code)]
mod k {
    include!("adapter/index.rs");
}

const ROWS: usize = 16_384;
const QUERIES: usize = 200_000;

fn main() {
    let arm = std::env::args().nth(1).unwrap();
    let keys: Vec<Rc<str>> = (0..ROWS).map(|i| Rc::from(format!("row{i}"))).collect();
    let mut random = 0x7f04_d23du32;
    let inputs: Vec<_> = (0..QUERIES)
        .map(|_| {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            random as usize % (ROWS + 1)
        })
        .collect();
    macro_rules! measure {
        ($index:ty) => {{
            let mut index = <$index>::new(16.).unwrap();
            index.replace_keys(keys, None).unwrap();
            for i in 0..ROWS {
                let v = if i % 11 == 0 {
                    0.
                } else {
                    (i % 31) as f64 + 0.125
                };
                let tok = index.measurement_token_at(i).unwrap();
                assert!(index.set_measured_height_at(i, tok, v).unwrap());
            }
            let start = Instant::now();
            let mut digest = 0u64;
            for &i in &inputs {
                let x = black_box(&index).prefix(black_box(i)).unwrap();
                digest = digest.rotate_left(7) ^ x.to_bits();
            }
            println!("{} {}", start.elapsed().as_nanos(), digest);
        }};
    }
    match arm.as_str() {
        "rust" => measure!(rust::SizeIndex),
        "k" => measure!(k::SizeIndex),
        _ => unreachable!(),
    }
}
