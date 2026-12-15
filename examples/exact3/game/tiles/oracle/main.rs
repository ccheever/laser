mod generated;
#[path = "adapter/wire.rs"]
mod wire;
mod rounding;
mod examples;
mod layer;
mod picture;
mod queries;
use exact_game_tiles::*;
use std::hint::black_box;
mod k {
    include!(env!("TILES_ABI"));
}
fn crossings() -> Vec<(bool, f64, f64)> {
    let mut cases = vec![
        (true, 2.75, 1.),
        (false, -2.25, 1.),
        (true, 1., 1.),
        (false, 1., 1.),
    ];
    for top in [-4194303., -1., 0., 1., 4194303.] {
        let t: f64 = top - 0.00001;
        for bottom in [t.next_down(), t, t.next_up(), f64::NAN, f64::INFINITY] {
            cases.push((true, bottom, top));
        }
    }
    let mut seed = 173u32;
    for _ in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((seed & 1 != 0, seed as i32 as f64, seed as i16 as f64));
    }
    cases
}
fn bench() {
    let cases = crossings();
    println!("crosses_top 930000 calls per sample, {} input bytes, no per-call heap, rust_ns k_ns checksum",std::mem::size_of_val(&cases[..]));
    for round in 0..11 {
        let mut ns = [0; 2];
        let mut sums = [0; 2];
        for i in [round % 2, 1 - round % 2] {
            let start = std::time::Instant::now();
            let mut n = 0u32;
            for _ in 0..10000 {
                for &case in &cases {
                    let (d, b, t) = black_box(case);
                    let ok = if i == 0 {
                        crosses_top(d, b, t)
                    } else {
                        k::gt_crosses_top(d, b, t).unwrap()
                    };
                    n += black_box(ok) as u32;
                }
            }
            ns[i] = start.elapsed().as_nanos();
            sums[i] = n;
        }
        assert_eq!(sums[0], sums[1]);
        println!("{} {} {}", ns[0], ns[1], sums[0]);
    }
}
fn main() {
    if std::env::args().nth(1).as_deref()==Some("generated") {return generated::run();}
    if std::env::args().nth(1).is_some() {
        return bench();
    }
    rounding::vectors();
    layer::vectors();
    layer::changes();
    layer::saved();
    layer::insertion_and_wrap();
    queries::vectors();
    picture::vectors();
    examples::vectors();
    println!("pub fn test_crossings() -> bool:");
    for (down, b, t) in crossings() {
        println!("\tif gt_crosses_top(down: {down}, bottom: f64_from_bits({}), top: f64_from_bits({}))!={}: return false",b.to_bits(),t.to_bits(),crosses_top(down,b,t));
    }
    println!("\treturn true");
}
