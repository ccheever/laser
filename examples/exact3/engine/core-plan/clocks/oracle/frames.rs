#[test]
fn cp_clock_vectors() {
    let mut cases = vec![
        (0., 1),
        (0., 6),
        (0., 60),
        (125., 6),
        (125., 60),
        (1000., 1),
        (1005., 1),
        (-0., 0),
        (0., u64::MAX),
        (0., 1 << 63),
    ];
    let mut seed = 41u64;
    for _ in 0..16 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((-3.25, seed));
    }
    for (base, k) in cases {
        let v = virtual_frame(base, k);
        println!("CLOCK frame {} {k} {}", base.to_bits(), v.to_bits());
    }
}
