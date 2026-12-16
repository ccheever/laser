use exact_core_eval::held_bits;

fn inputs() -> impl Iterator<Item = u64> {
    let mut seed = 0xd80d_947a_3312_5205u64;
    let boundaries = [
        0,
        1,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3ff0_0000_0000_0000,
        0x7fef_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0x7ff7_ffff_ffff_ffff,
        0x7ff8_0000_0000_0000,
        0x7ff8_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ];
    boundaries
        .into_iter()
        .flat_map(|n| [n, n | 1 << 63])
        .chain((24..256).map(move |i| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            if i % 3 == 0 {
                seed | f64::INFINITY.to_bits()
            } else {
                seed
            }
        }))
}

#[cfg(not(bench))]
fn main() {
    for n in inputs() {
        println!("{n:016x}\t{:016x}", held_bits(f64::from_bits(n)));
    }
}

#[cfg(bench)]
mod k {
    include!("abi/held.rs");
}

#[cfg(bench)]
fn main() {
    use std::{hint::black_box, time::Instant};
    let raw: Vec<_> = inputs().collect::<Vec<_>>().repeat(256);
    let mut a = vec![0; raw.len()];
    let mut b = a.clone();
    for pair in 0..10 {
        let mut elapsed = [0u128; 2];
        for which in [pair % 2, 1 - pair % 2] {
            let start = Instant::now();
            for _ in 0..128 {
                let source = black_box(&raw[..]);
                let count = if which == 0 {
                    for (out, &n) in a.iter_mut().zip(source) {
                        *out = held_bits(f64::from_bits(n));
                    }
                    black_box(&a).len()
                } else {
                    let n = k::cp_region_cases_held(source, &mut b).unwrap();
                    black_box(&b);
                    n as usize
                };
                assert_eq!(count, raw.len());
            }
            elapsed[which] = start.elapsed().as_nanos();
        }
        assert_eq!(a, b);
        if pair > 0 {
            println!(
                "{} {} {} {} {}",
                pair,
                raw.len() * 128,
                2 * raw.len() * 8,
                elapsed[0],
                elapsed[1]
            );
        }
    }
}
