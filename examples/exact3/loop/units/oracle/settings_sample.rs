fn lo_settings_sample(seed: &mut u64, index: usize) -> (Vec<Unit>, Settings) {
    let mut draw = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 24) as usize
    };
    let mut settings = Settings::default();
    let mut units = Vec::new();
    let mut count = index % 7;
    if index < 70 {
        count = 3;
    }
    for j in 0..count {
        let mask = if index < 70 { 0 } else { draw() };
        let check = match j {
            0 => "a",
            1 => "b",
            2 => "c",
            3 => "a",
            4 => "B",
            _ => "aa",
        };
        let row = Unit {
            id: format!("r{j}"),
            check: check.into(),
            platform: [None, Some(Platform::Linux), Some(Platform::Macos)][mask % 3],
            gate: [None, Some(false), Some(true)][(mask >> 3) % 3],
            quiet: mask & 32 != 0,
            builds: (mask & 64 != 0).then(|| "original".to_owned()),
            measured_ms: (mask & 128 != 0).then_some(0),
            budget_ms: (mask & 256 != 0).then_some(12),
            simulator_slots: (mask & 1024 != 0).then_some(0),
            linux_budget_ms: [None, Some(1), None, Some(u64::MAX)][(mask >> 11) % 4],
            exclusive: vec![["x", "apple-", "cache:apple-", "simulators"][(mask >> 13) % 4].into()],
            prebuilt: vec![
                ["x", "cache:apple", "simulator", "cache:apple-test"][(mask >> 15) % 4].into(),
            ],
            publishes: (mask & 131072 != 0).then(|| "cache:apple-pp".to_owned()),
            ..Default::default()
        };
        if mask & 1 != 0 {
            settings
                .hourly_builds
                .insert(check.into(), format!("build {j}"));
        }
        if mask & 2 != 0 {
            settings.hourly_resources.insert(
                check.into(),
                vec![
                    format!("r{j}"),
                    if mask & 4 != 0 {
                        "simulator".into()
                    } else {
                        "cache:apple".into()
                    },
                ],
            );
        }
        if mask & 8 != 0 {
            settings.hourly_tools.insert(check.into(), "".into());
        }
        units.push(row);
    }
    if index < 70 {
        let reserved = crate::hourly::schedule::EARLY_TARGET.to_string();
        let k = ["a", "b", "c"][(index / 23) % 3];
        let u = &mut units[(index / 23) % 3];
        match index % 23 {
            0 => {
                settings
                    .hourly_resources
                    .insert("a\t\n\"🦀".into(), vec!["x".into(), reserved]);
            }
            1 => {
                u.exclusive.push(reserved);
            }
            2 => {
                settings.hourly_tools.insert("new".into(), "ignored".into());
            }
            3 => {
                settings.hourly_builds.insert("new".into(), "ok".into());
            }
            4 => {
                settings.hourly_builds.insert(k.into(), " \u{2003}".into());
            }
            5 => {
                settings.hourly_resources.insert("new".into(), vec![]);
            }
            6 => {
                settings
                    .hourly_resources
                    .insert(k.into(), vec!["ok".into(), "\n".into()]);
            }
            7 => {
                u.linux_budget_ms = Some(0);
            }
            8 => {
                u.platform = Some(Platform::Linux);
                u.quiet = true;
            }
            9 => {
                u.platform = Some(Platform::Linux);
                u.measured_ms = Some(0);
            }
            10 => {
                u.platform = Some(Platform::Linux);
                u.budget_ms = Some(0);
            }
            11 => {
                u.platform = Some(Platform::Linux);
                u.prebuilt.push("simulator".into());
            }
            12 => {
                u.platform = Some(Platform::Linux);
                u.publishes = Some("cache:apple-".into());
            }
            13 => {
                u.platform = Some(Platform::Linux);
                u.simulator_slots = Some(0);
            }
            14 => {
                u.platform = Some(Platform::Linux);
                u.exclusive.push("cache:apple-x".into());
            }
            15 => {
                u.platform = Some(Platform::Linux);
                u.exclusive.push("simulator".into());
                settings.hourly_resources.insert(k.into(), vec![]);
            }
            16 => {
                u.gate = Some(true);
                settings.hourly_builds.insert(k.into(), "reason".into());
            }
            17 => {
                u.gate = Some(true);
                u.builds = Some("old".into());
                settings
                    .hourly_resources
                    .insert(k.into(), vec!["other".into()]);
            }
            18 => {
                u.platform = Some(Platform::Linux);
                u.gate = Some(true);
                settings.hourly_builds.insert(k.into(), "reason".into());
            }
            19 => {
                u.platform = Some(Platform::Linux);
                settings
                    .hourly_resources
                    .insert(k.into(), vec!["simulator".into()]);
            }
            20 => {
                u.exclusive.push(reserved.clone());
                settings.hourly_resources.insert(k.into(), vec![reserved]);
                settings.hourly_tools.insert("new".into(), "".into());
            }
            21 => {
                u.platform = Some(Platform::Linux);
                u.simulator_slots = Some(1);
                u.linux_budget_ms = Some(0);
            }
            _ => {
                u.exclusive.push("early-targets".into());
                settings
                    .hourly_resources
                    .insert(k.into(), vec!["other".into()]);
                settings.hourly_builds.insert(k.into(), "reason".into());
            }
        }
    }
    (units, settings)
}
