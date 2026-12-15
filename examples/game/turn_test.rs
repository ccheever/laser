//! Test adapter for a release K library and the pinned software math reference.
#[cfg(not(fused))]
mod turn {
    include!(env!("GAME_TURN_BINDINGS"));
}

fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn mismatch(bits: u32) -> bool {
    let x = f32::from_bits(bits);
    #[cfg(not(fused))]
    let (s, c) = {
        let t = turn::game_turn(x).unwrap();
        (t.sine, t.cosine)
    };
    #[cfg(fused)]
    let (s, c) = libm::sincosf(x);
    !same(s, libm::sinf(x)) || !same(c, libm::cosf(x))
}

fn main() {
    // The first range reduction failed these four and passed the random run.
    for bits in [0x502364ce, 0x552f6dfd, 0xd02364ce, 0xd52f6dfd] {
        assert!(!mismatch(bits), "{bits:08x}");
    }
    let mut seed = 0xf0540217u32;
    for _ in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        assert!(!mismatch(seed), "{seed:08x}");
    }
    println!("Million random inputs passed");
    if std::env::args().any(|a| a == "all") {
        std::thread::scope(|s| {
            for sign in [0, 0x80000000] {
                s.spawn(move || {
                    let mut count = 0u64;
                    for v in 0..=0x7fffffff {
                        let bits = v | sign;
                        if mismatch(bits) {
                            count += 1;
                            if count <= 32 {
                                eprintln!("difference {bits:08x}");
                            }
                        }
                    }
                    println!("sign {sign:08x} disagreed on {count} of 2147483648 inputs");
                    assert_eq!(count, 0);
                });
            }
        });
    }
}
