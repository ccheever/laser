use exact_game_rigid_source::Cells;
use std::{hint::black_box, time::Instant};
mod k {
    include!(concat!(env!("S"), "/abi/rigid.rs"));
}
fn measure(laser: bool, inputs: &[Cells]) -> (u128, u64) {
    let t = Instant::now();
    let mut checksum = 0u64;
    for _ in 0..256 {
        for &r in black_box(inputs) {
            let [x, y] = r.first;
            let [u, v] = r.last;
            let n = if laser {
                k::rg_count(x, y, u, v).unwrap()
            } else {
                u64::try_from(r.count()).unwrap()
            };
            checksum = checksum.wrapping_add(black_box(n));
        }
    }
    (t.elapsed().as_nanos(), checksum)
}
fn main() {
    let mut inputs = [Cells::EMPTY; 4096];
    for (i, r) in inputs.iter_mut().enumerate() {
        let k = i32::try_from(i).unwrap();
        *r = Cells {
            first: [k - 2048, -k],
            last: [k * 2 - 2200, k - 64],
        };
    }
    println!(
        "inclusive_cell_count 1048576 calls per sample, input bytes {}, no heap in kernels",
        std::mem::size_of_val(&inputs)
    );
    println!("pair,rust_ns,k_ns,checksum");
    for i in 0..12 {
        let a = measure(i % 2 == 1, &inputs);
        let b = measure(i % 2 == 0, &inputs);
        assert_eq!(a.1, b.1);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{},{},{}", r.0, k.0, r.1);
    }
}
