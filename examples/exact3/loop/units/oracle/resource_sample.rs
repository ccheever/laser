fn lo_resource_units(kind: usize) -> Vec<Unit> {
    let name = "cache:é🍏";
    let key = "cargo test --offline -p leaf --lib -- --exact archive";
    let publisher = |id: &str| Unit {
        id: id.into(),
        check: key.into(),
        gate: Some(false),
        publishes: Some(name.into()),
        exclusive: vec!["other".into(), name.into()],
        ..Default::default()
    };
    let mut p = publisher("pub");
    let mut r = Unit {
        id: "read".into(),
        prebuilt: vec![name.into()],
        ..Default::default()
    };
    let mut other = Unit {
        id: "other".into(),
        ..Default::default()
    };
    match kind {
        0 => return Vec::new(),
        1 => return vec![r],
        2 => return vec![r, p],
        3 => p.gate = Some(true),
        4 => r.gate = Some(true),
        5 => p.prepare = Some("".into()),
        6 => p.build_prepare = Some("".into()),
        7 => p.tool_build = Some("".into()),
        8 => p.check = "true".into(),
        9 => p.publishes = Some("notcache".into()),
        10 => {
            p.exclusive.pop();
        }
        11 => p.prebuilt.push(name.into()),
        12 => other = publisher("again"),
        13 => r.exclusive.push(name.into()),
        14 => r.platform = Some(Platform::Linux),
        15 => p.daily = true,
        16 => {
            p.daily = true;
            r.daily = true;
        }
        17 => r.daily = true,
        18 => p.platform = Some(Platform::Linux),
        19 => {
            p.platform = Some(Platform::Linux);
            r.platform = p.platform;
        }
        20 => r.prebuilt.push("cache:gone".into()),
        21 => r.prebuilt.push(name.into()),
        22 => {
            r.prebuilt.push("cache:early".into());
            other.simulator_slots = Some(0);
        }
        23 => {
            p.publishes = Some("x".into());
            p.exclusive = vec!["x".into()];
        }
        24 => {
            p.publishes = Some("cache:".into());
            p.exclusive = vec!["cache:".into()];
            r.prebuilt = p.exclusive.clone();
        }
        25 => {
            p.publishes = Some("cache".into());
            p.exclusive = vec!["cache".into()];
        }
        26 => {
            p.publishes = Some("cache-".into());
            p.exclusive = vec!["cache-".into()];
        }
        27 => r.platform = Some(Platform::Macos),
        28 => r.exclusive = vec!["a".into(), name.into(), "b".into()],
        29 => {
            r.prebuilt = vec!["missing".into()];
            other = publisher("duplicate");
        }
        30..=59 => {
            other.simulator_slots = Some((kind - 30) % 5);
            other.exclusive = match (kind - 30) / 5 {
                0 => vec![],
                1 => vec!["simulator".into()],
                2 => vec!["other".into(), "simulator".into()],
                3 => vec!["simulator2".into()],
                4 => vec!["simulato".into()],
                _ => vec!["Simulator".into()],
            };
        }
        60 => return vec![p],
        61 => {
            p.daily = true;
            r.platform = Some(Platform::Linux);
        }
        62 => {
            p.daily = true;
            r.exclusive.push(name.into());
        }
        63 => {
            p.daily = true;
            other = publisher("two");
            other.publishes = Some("cache:more".into());
            other.exclusive.push("cache:more".into());
            r.prebuilt.insert(0, "cache:more".into());
        }
        _ => {}
    }
    vec![p, r, other]
}
