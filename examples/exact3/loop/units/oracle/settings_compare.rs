pub fn lo_settings_compare() -> usize {
    let mut seed = 0x772132ab94;
    for i in 0..1_000_000 {
        let (mut units, settings) = lo_settings_sample(&mut seed, i % 1000);
        let mut copy = units.clone();
        let expected = lo_settings_reference(&mut units, &settings);
        let actual = lo_settings_port(&mut copy, &settings);
        assert_eq!(expected, actual, "settings case {i}");
        if expected.is_ok() {
            for (a, b) in units.iter().zip(copy) {
                assert_eq!(
                    (a.builds.as_ref(), a.quiet, &a.exclusive),
                    (b.builds.as_ref(), b.quiet, &b.exclusive)
                );
            }
        }
    }
    1_000_000
}
