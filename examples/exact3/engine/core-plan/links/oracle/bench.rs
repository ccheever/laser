use std::hint::black_box;
use std::time::Instant;
include!(concat!(env!("CP_ABI"), "/production.rs"));

fn main() {
    let k = std::env::args().nth(1).unwrap() == "k";
    let mut x = 0x30322_u32;
    let mut inputs = [0u16; 4096];
    for p in &mut inputs {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        *p = ((x >> 8) % 350) as u16;
    }
    let mut sum = 0u64;
    let then = Instant::now();
    for _ in 0..512 {
        for &p in black_box(&inputs) {
            let value = if k {
                ffi::cp_carried_kind(p.into()).unwrap()
            } else {
                exact_core_plan::carried_kind(p).map_or(255, |kind| kind as u32)
            };
            sum += u64::from(black_box(value));
        }
    }
    println!("{} {sum}", then.elapsed().as_nanos());
}
