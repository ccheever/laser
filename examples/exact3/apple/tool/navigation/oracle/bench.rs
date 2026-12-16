use std::{hint::black_box, time::Instant};
mod reference {
    include!("near.inc");
}
use reference::near;
mod k {
    include!("abi/navigation.rs");
}
fn run(laser: bool, inputs: &[(u32, u32)]) -> (u128, usize) {
    let now = Instant::now();
    let mut count = 0;
    for _ in 0..1024 {
        for &(a, b) in black_box(inputs) {
            let hit = if laser {
                k::at_navigation_near(a, b, 20).unwrap()
            } else {
                near(
                    a.to_le_bytes()[..3].try_into().unwrap(),
                    b.to_le_bytes()[..3].try_into().unwrap(),
                )
            };
            count += usize::from(hit);
        }
    }
    (now.elapsed().as_nanos(), black_box(count))
}
fn main() {
    let mut inputs = [(0u32, 0u32); 1024];
    let mut seed = 0x7ff4ab31u32;
    for pair in &mut inputs {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        *pair = (seed & 0xffffff, (seed ^ 0x00110b18) & 0xffffff);
    }
    let reference = run(false, &inputs).1;
    assert_eq!(run(true, &inputs).1, reference);
    for i in 0..9 {
        let mut result = [0u128; 2];
        for mode in [i % 2, 1 - i % 2] {
            let (ns, answer) = run(mode != 0, &inputs);
            assert_eq!(reference, answer);
            result[mode] = ns;
        }
        println!(
            "{} {} {} {}",
            result[0],
            result[1],
            reference,
            std::mem::size_of_val(&inputs)
        );
    }
}
