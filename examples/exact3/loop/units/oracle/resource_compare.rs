fn lo_product_compare() -> usize {
    let mut state = 0x5ca11ab1effu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 33)
    };
    for trial in 0..1_000_000 {
        let mut units = lo_resource_units(draw() as usize % 65);
        if units.len() == 3 {
            let at = draw() as usize % 3;
            let unit = &mut units[at];
            unit.daily = draw() % 2 == 0;
            unit.platform =
                [None, Some(Platform::Linux), Some(Platform::Macos)][draw() as usize % 3];
            if draw() % 4 == 0 {
                unit.gate = Some(true);
            }
            if draw() % 3 == 0 {
                unit.simulator_slots = Some(draw() as usize % 6);
            }
            if draw() % 3 == 0 {
                unit.exclusive.push("simulator".into());
            }
            if draw() % 6 == 0 {
                unit.prebuilt.push("cache:é🍏".into());
            }
            if draw() % 2 == 0 {
                units.reverse();
            }
        }
        let limit = draw() as usize % 5;
        let expected = validate_product_resources(&units, limit);
        assert_eq!(lo_products(&units, limit), expected, "products {trial}");
    }
    1_000_000
}
