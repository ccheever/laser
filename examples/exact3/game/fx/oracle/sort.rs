use exact_game_core::{Entity, Owner};
use exact_game_fx::{admit, Candidate};
include!(concat!(env!("TMPDIR"), "/native/fx.rs"));

fn main() {
    let mut seed = 0x5eed_2026_d15c_a11eu64;
    let mut count = 0;
    for n in (0..=256u32).chain([
        511, 512, 513, 1000, 4095, 4096, 4097, 5000, 16385, 32768, 65537,
    ]) {
        for mode in 0..10 {
            let mut rows = Vec::new();
            let mut words = Vec::new();
            for i in 0..n {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let r = (seed >> 32) as u32;
                let index = match mode {
                    0 => n - i,
                    1 => i / 3,
                    2 => (n - 1 - i) % 6,
                    3 => i.min(n - i),
                    4 => r % 2,
                    5 => r % 11,
                    6 => r % 41,
                    7 => r % 120,
                    8 => r,
                    _ => {
                        if i == n / 2 {
                            0
                        } else {
                            1
                        }
                    }
                };
                let slots = i % 10 + 1;
                words.extend([0, index, 0, 0, 0, 0, slots, i]);
                rows.push(Candidate {
                    owner: Owner::Entity(Entity {
                        index,
                        generation: 0,
                    }),
                    part: 0,
                    slots,
                    rings: i,
                });
            }
            let mut order = vec![0; n as usize];
            let k = ffi::fx_admission(&words, &[], 25, u32::MAX, &mut order).unwrap();
            let mask = admit(&mut rows, 25, u32::MAX);
            assert_eq!(
                k as usize,
                mask.iter().filter(|x| **x).count(),
                "n={n} mode={mode}"
            );
            for (p, (a, b)) in order.iter().zip(&rows).enumerate() {
                assert_eq!(*a, b.rings, "n={n} mode={mode} pos={p}");
            }
            count += 1;
        }
    }
    println!("{count}");
}
