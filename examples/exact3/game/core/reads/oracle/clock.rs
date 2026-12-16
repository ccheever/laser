// Appended to the pinned before fixture in scratch.
#[cfg(with_k)]
mod k {
    #![allow(dead_code)]
    include!(env!("READ_ABI"));
}
fn main() {
    let mut sim = start(2);
    let mut seed = 0xc07d_40ba_3978_a62du64;
    let mut thresholds = vec![0, 1, 100, u32::MAX as u64, 1 << 32, u64::MAX];
    for (_, wait) in sim.world().query::<&Wait>().iter() {
        thresholds.extend([wait.first.0, wait.second.0]);
    }
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        thresholds.push(seed % 256);
    }
    for step in [0, 1, 1, 0, 198, 1] {
        sim.step(step);
        let read = sim.world();
        for &t in &thresholds {
            let yes = read.before(Tick(t));
            #[cfg(with_k)]
            assert_eq!(k::gc_read_before(read.tick().0, t).unwrap(), yes);
            println!("{} {t} {}", read.tick().0, u8::from(yes));
        }
    }
    #[cfg(with_k)]
    {
        // Real Arc allocations rarely differ by a multiple of 2^32.
        // Compare synthetic history stamps through the same exported ABI.
        let stamps = [0, 1, u32::MAX as u64, 1 << 32, (1 << 32) + 1, u64::MAX];
        let mut pairs = 0;
        for left in stamps {
            for right in stamps {
                pairs += 1;
                assert_eq!(
                    k::gc_read_instance_equal(left, right).unwrap(),
                    left == right
                );
            }
        }
        std::fs::write("identity-count", pairs.to_string()).unwrap();
        let mut count = 0;
        let mut check = |hz: u32| {
            count += 1;
            assert_eq!(
                k::gc_read_dt(hz).unwrap().to_bits(),
                (1.0f32 / hz as f32).to_bits(),
                "hz={hz}"
            );
        };
        for hz in [
            0,
            1,
            2,
            3,
            7,
            60,
            120,
            1000,
            65535,
            65536,
            (1 << 24) - 1,
            1 << 24,
            16777217,
            (1 << 24) + 2,
            (1 << 25) - 1,
            (1 << 25) + 1,
            33554435,
            1 << 30,
            (1 << 31) - 1,
            1 << 31,
            u32::MAX - 1,
            u32::MAX,
        ] {
            check(hz);
        }
        let mut state = 0x4389_5e43u32;
        for _ in 0..1_000_000 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            check(state);
        }
        std::fs::write("dt-count", count.to_string()).unwrap();
        eprintln!("{count} dt comparisons passed");
    }
    #[cfg(with_k)]
    if std::env::args().nth(1).is_some() {
        measure(&sim.world(), &thresholds);
    }
}
#[cfg(with_k)]
fn measure(read: &Read, thresholds: &[u64]) {
    use std::hint::black_box;
    for round in 0..9 {
        let mut results = [(0, 0); 2];
        for i in [round % 2, 1 - round % 2] {
            let start = std::time::Instant::now();
            let mut count = 0u64;
            for _ in 0..10000 {
                for &t in thresholds {
                    let yes = if i == 0 {
                        black_box(read).before(Tick(black_box(t)))
                    } else {
                        k::gc_read_before(black_box(read).tick().0, black_box(t)).unwrap()
                    };
                    count += u64::from(yes);
                }
            }
            results[i] = (count, start.elapsed().as_nanos());
        }
        let [(a, rust), (b, k)] = results;
        assert_eq!(a, b);
        eprintln!("{round},{rust},{k},{a}");
    }
}
