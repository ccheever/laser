pub(super) fn lo_margin_compare() -> usize {
    let mut seed = 0x65fe5101u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let labels = [
        "",
        "unit",
        "é",
        "a\t",
        "q\u{301}",
        "\u{2028}",
        "🍏",
        "some\"name",
        "a\\b",
        "a\0\n",
    ];
    let mut units = lo_empty();
    for check in labels {
        units.units.push(super::Unit {
            id: format!("X{check}="),
            check: check.into(),
            ..Default::default()
        });
    }
    for i in 0..1_000_000 {
        let u = &mut units.units[i % labels.len()];
        u.measured_ms = match draw() % 4 {
            0 => None,
            1 => Some(draw()),
            _ => Some(draw() % 6000),
        };
        let count = draw() as usize % 5;
        let seen = if i % 3 == 0 {
            count
        } else {
            draw() as usize % 6
        };
        assert_eq!(lo_every(u, count, seen), lo_every_reference(u, count, seen));
        let path = labels[draw() as usize % labels.len()];
        units.selection_margin_ms = draw() % 30001;
        let n = draw() as usize % (1 + labels.len());
        let sum = if i % 10 == 0 { draw() } else { draw() % 45001 };
        let indices: Vec<_> = (0..n).collect();
        assert_eq!(
            units.lo_path_reference(path, sum, &indices),
            units.lo_margin(false, path, sum, &mut (0..n))
        );
        assert_eq!(
            units.lo_copy_reference(path, sum),
            units.lo_margin(true, path, sum, &mut std::iter::empty())
        );
    }
    1_000_000
}
