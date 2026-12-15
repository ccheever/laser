use exact_gpu_painter::{CompositeOp, Ink};
use std::{hint::black_box, time::Instant};
include!(concat!(env!("S"), "/abi/solid.rs"));
include!(concat!(env!("S"), "/reference.rs"));

fn sweep(k: bool) -> (u128, u64) {
    let t = Instant::now();
    let mut checksum = 0u64;
    for a in 0..=255 {
        for c in 0..=255 {
            let rgb = black_box([c, 255 - c, c / 3, 255].map(|x| x as f32 / 255.));
            let alpha = black_box(a as f32 / 255.);
            let op = black_box(CompositeOp::SourceOver);
            let mut dst = [0; 4];
            let mode = if k {
                let [r, g, b, v] = rgb;
                cp_solid(r, g, b, v, alpha, op as u32, &mut dst).unwrap()
            } else {
                match solid(rgb, alpha, op) {
                    Ink::Solid(c) => {
                        dst = c.map(f32::to_bits);
                        0
                    }
                    Ink::Floored(c) => {
                        dst = c.map(u32::from);
                        1
                    }
                    _ => unreachable!(),
                }
            };
            checksum = checksum.wrapping_mul(31).wrapping_add(mode as u64);
            for v in dst {
                checksum = checksum.wrapping_mul(31).wrapping_add(v as u64)
            }
        }
    }
    (t.elapsed().as_nanos(), checksum)
}
fn main() {
    println!("rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..10 {
        let a = sweep(i % 2 == 1);
        let b = sweep(i % 2 == 0);
        let c = sweep(false);
        assert_eq!((a.1, b.1), (b.1, c.1));
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        if i > 0 {
            println!("{},{},{},{}", r.0, k.0, c.0, a.1)
        }
    }
}
