fn lo_flags(units: &Units) -> Vec<u8> {
    units
        .units
        .iter()
        .map(|u| {
            let gate = match u.gate {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            };
            gate | (u.budget_ms.is_some() as u8) << 2
        })
        .collect()
}

fn lo_wide_sample(seed: &mut u64, n: usize) -> Units {
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        *seed ^ (*seed >> 33)
    };
    let mut units = lo_empty();
    for i in 0..n {
        let (measured_ms, budget_ms) = match draw() % 8 {
            0 => (None, Some(0)),
            1 => (None, Some(draw() % 31)),
            2 => (Some(0), None),
            3 => (Some(0), Some(0)),
            4 => (Some(11), None),
            5 => (Some(11), Some(0)),
            6 => (Some(11), Some(8)),
            _ => (Some(draw() % 101), Some(draw() % 100)),
        };
        units.units.push(super::Unit {
            id: format!("unit / № {i}"),
            gate: match draw() % 6 {
                0 => None,
                1 => Some(false),
                _ => Some(true),
            },
            check: ["true", "", "true", "a", "a", "é"][draw() as usize % 6].into(),
            prepare: match draw() % 6 {
                0 => Some("".into()),
                1 => Some("true".into()),
                _ => None,
            },
            measured_ms,
            budget_ms,
            ..Default::default()
        });
    }
    units
}
