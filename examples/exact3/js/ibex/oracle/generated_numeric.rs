#[test]
fn generated_numeric_inputs() {
    let mut rng = Rng(0xdeb0_00c5_1011_00ff);
    let edges = [
        0.,
        -0.,
        1.,
        2.,
        -1.,
        21.,
        21.001,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -f64::from_bits(1),
    ];
    let (mut accepted, mut in_range) = (0, 0);
    for i in 0..N {
        let k = if i % 3 == 0 {
            edges[(i / 3) % edges.len()]
        } else {
            f64::from_bits(rng.word())
        };
        let digits = if k.is_finite() && (0.0..=21.0).contains(&k) {
            u32::from(k as u8)
        } else {
            256
        };
        assert_eq!(
            k::ibx_fraction(k.to_bits()).unwrap(),
            digits,
            "fraction {i} {:x}",
            k.to_bits()
        );
        in_range += usize::from(digits != 256);
        let group = 1 + rng.n(3) as u32;
        let expected = crate::web_events::ibx_stock_receiver(group, k);
        assert_eq!(
            k::ibx_receiver(group, k.to_bits()).unwrap(),
            expected,
            "receiver {i} {group} {:x}",
            k.to_bits()
        );
        accepted += usize::from(expected);
    }
    report("receiver", accepted, N - accepted);
    report("fraction_digits", in_range, N - in_range);
}
