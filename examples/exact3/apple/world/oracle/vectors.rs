use exact_apple_world::AppleClocks;
use std::time::Duration;

fn main() {
    let c = AppleClocks::new();
    // world_host, host_safety and the C input cases, then exponent edges
    // and half-ns ties on both parities.
    let mut inputs = vec![1.5_f64, -1., 0., -0., 10.5, 10.6, 1., 1.1, 1.2, 1.3, 1.4, 1.6,
                          f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MAX, f64::from_bits(1),
                          0.0000000005, 0.0000000015, 1./1024., 3./1024., 0.25, 0.125];
    inputs.extend([/* HARVEST */]);
    for x in [992u64 << 52, 1002 << 52, 1003 << 52, 1058 << 52, (u64::MAX as f64 / 1e9).to_bits()] {
        for bits in x - 2..=x + 2 { inputs.push(f64::from_bits(bits)); }
    }
    let mut seed = 0xaee1_9876_3221_u64;
    for i in 0..128 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        inputs.push(f64::from_bits(((990 + i % 72) << 52) | (seed >> 12)));
    }
    for x in inputs {
        let lo = c.monotonic().0;
        let ns = c.event_time(x).0;
        let hi = c.monotonic().0;
        let valid = x > 0. && Duration::try_from_secs_f64(x)
            .is_ok_and(|d| d.as_nanos() <= u64::MAX as u128);
        if !valid { assert!((lo..=hi).contains(&ns)); }
        println!("event {} {valid} {}", x.to_bits(), if valid {ns} else {0});
    }
}
