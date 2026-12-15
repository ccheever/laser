
#[test]
fn ao_samples() {
    let max = MAX_CLOCK_MS;
    let mut samples = vec![
        (0., 0.), (-0., -0.), (0., 300.), (1000., 0.), (max-1., 2.),
        (max, 0.), (max, 1.), (1., -2.), (0., f64::INFINITY),
        (f64::NEG_INFINITY, 0.), (0., f64::NAN),
    ];
    let mut state = 73u32;
    for _ in 0..32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        samples.push((f64::from(state)/8., f64::from(state as i32)/4.));
    }
    for (offset, elapsed) in samples {
        let word = boot_clock(offset, elapsed).map(f64::to_bits).unwrap_or(u64::MAX);
        println!("AO boot {} {} {word}", offset.to_bits(), elapsed.to_bits());
    }
}
