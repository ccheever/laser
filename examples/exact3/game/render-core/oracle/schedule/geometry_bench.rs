// The shipping source is linked directly to include the private projection.
mod k {
    include!("abi/rc.rs");
}
use std::hint::black_box;
use std::time::Instant;

#[inline(never)]
fn matching(width: u32, height: u32, scale: u32, words: &mut [u32]) -> u32 {
    let m = schedule::screen_matrix([width, height], f32::from_bits(scale));
    if words.len() < 16 {
        return 1;
    }
    words[..16].copy_from_slice(&m.map(f32::to_bits));
    0
}

fn project(which: u32) -> u64 {
    let mut sum = 0;
    let mut dst = [0; 16];
    for i in 0..250000u32 {
        let width = black_box(32 + (i % 2048));
        let height = black_box(64 + (i % 1024));
        let scale = black_box(1.0f32 + (i % 4) as f32 * 0.5);
        match which {
            1 => assert_eq!(matching(width, height, scale.to_bits(), &mut dst), 0),
            2 => assert_eq!(
                k::rc_screen_matrix(width, height, scale.to_bits(), &mut dst).unwrap(),
                0
            ),
            _ => dst = schedule::screen_matrix([width, height], scale).map(f32::to_bits),
        };
        let words = black_box(&dst);
        sum += u64::from(words[0] ^ words[5] ^ words[10]);
    }
    sum
}
fn main() {
    eprintln!("rows=250000 rust=64 K=64 output bytes");
    println!("round,first,shipping_ns,equivalent_ns,k_ns,control_ns,checksum");
    let expected = project(0);
    for round in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let which = (round + j) % 4;
            let start = Instant::now();
            let value = project(black_box(which));
            ns[which as usize] = start.elapsed().as_nanos();
            assert_eq!(value, expected);
        }
        if round >= 3 {
            println!(
                "{},{},{},{},{},{},{}",
                round - 3,
                round % 4,
                ns[0],
                ns[1],
                ns[2],
                ns[3],
                expected
            );
        }
    }
}
