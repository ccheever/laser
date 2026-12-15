//! Same release example in the untouched Rust and overlaid game workspaces.
use exact_game_core::data::{Hasher, Reader, Writer};
use exact_game_drift::{run, start, Args};
use std::hint::black_box;
use std::time::Instant;

fn workload(name: &str) -> u64 {
    match name {
        "stream" => {
            let bytes: [u8; 4096] = std::array::from_fn(|i| i.wrapping_mul(79) as u8);
            let mut h = Hasher::new();
            for _ in 0..4096 {
                h.raw(black_box(&bytes));
            }
            h.finish()
        }
        "word" => {
            let mut h = Hasher::new();
            h.raw(black_box(b"xyz"));
            for i in 0..500_000 {
                h.u64(black_box(i));
            }
            h.finish()
        }
        "codec" => {
            let mut w = Writer::new();
            let mut total = 0u64;
            for i in 0..100_000u64 {
                w.clear();
                let n = black_box(i);
                w.u64(n);
                w.i16(n as i16);
                w.f32(f32::from_bits((n as u32).wrapping_mul(591558727)));
                w.bool(n & 1 != 0);
                let mut r = Reader::new(black_box(w.as_bytes()));
                total = total.wrapping_add(r.u64().unwrap());
                total ^= r.i16().unwrap() as u64;
                total ^= r.f32().unwrap().to_bits() as u64;
                total ^= r.bool().unwrap() as u64;
                r.finish().unwrap();
            }
            total
        }
        "roll" => {
            let mut sim = start(Args::default());
            sim.edit(|w| {
                let mut total = 0u64;
                for i in 0..250_000u32 {
                    total ^= w.roll_n(i as u64, black_box("jitter"), i >> 8);
                }
                total
            })
        }
        "drift" => {
            let mut total = 0u64;
            for _ in 0..4 {
                let h = run(black_box(&Args::default()), 600);
                assert_eq!(h, 0x7efc_745c_7cd2_ed23);
                total = total.wrapping_add(h);
            }
            total
        }
        _ => panic!("unknown workload"),
    }
}

fn main() {
    let name = std::env::args().nth(1).unwrap();
    if std::env::args().nth(2).as_deref() == Some("long") {
        let begin = Instant::now();
        let mut sum = 0u64;
        for _ in 0..128 {
            sum = sum.wrapping_add(black_box(workload(&name)));
        }
        println!("{} {sum:016x}", begin.elapsed().as_nanos());
        return;
    }
    let start = Instant::now();
    let digest = black_box(workload(&name));
    println!("{} {digest:016x}", start.elapsed().as_nanos());
}
