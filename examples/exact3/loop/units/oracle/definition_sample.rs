fn lo_definition_sample(seed: &mut u64, n: usize) -> (Unit, [bool; 5]) {
    let mut next = || {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 32) as usize
    };
    let mut unit = Unit {
        id: format!("{} λ", n % 7),
        check: "cargo build -p game".into(),
        paths: vec!["a/./b//".into()],
        gate: Some(false),
        ..Default::default()
    };
    let mut flags = [false; 5];
    let choice = n % 60;
    let blank = ["", " ", "\t", "\u{2002}\u{85}", "\r\n"][next() % 5];
    match choice {
        0..=4 => {
            unit.readings_ms = Some([10, 8, 2, 7, 1]);
            unit.measured_ms = [None, Some(0), Some(8), Some(10), Some(12)][choice];
            flags[1] = next() % 3 == 0;
        }
        5..=9 => {
            let paths = [
                "",
                ".",
                "../x",
                "a/..",
                "a//../x",
                "..",
                "/a",
                "./a",
                "a/.//",
                "a/..é",
                "a/./x",
                "a/.",
                "a.../b",
                "/\t\"λ\n\0",
                "./",
                "x///",
                "a/b/../../../c",
                "a////b/..",
                "../\u{200b}",
            ];
            unit.paths.push(paths[next() % paths.len()].into());
        }
        10..=14 => {
            unit.tool_build = Some(
                [
                    "cargo build -p a",
                    "cargo build",
                    "cargo build ",
                    "cargo test -p a",
                    "Cargo build x",
                ][next() % 5]
                    .into(),
            );
            unit.builds = (next() % 2 == 0).then(String::new);
            flags[2] = next() % 2 == 0;
            flags[3] = next() % 3 != 0;
            if choice == 10 {
                unit.gate = Some(true);
            }
            if choice == 11 {
                unit.build_prepare = Some("a".into());
            }
        }
        15..=17 => {
            unit.prepare = (choice == 15).then(String::new);
            unit.build_prepare = Some(if next() % 3 == 0 { blank } else { "build" }.into());
            unit.builds = (next() % 2 == 0).then(String::new);
            unit.gate = Some(choice == 17);
        }
        18..=20 => {
            unit.hourly_seconds = Some(
                [
                    f64::NAN,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    -0.0,
                    0.0,
                    1.0,
                    -0.01,
                    f64::from_bits(1),
                    f64::MAX,
                ][next() % 9],
            );
        }
        21..=23 => {
            unit.warm = true;
            unit.prepare = (choice == 21).then(String::new);
            unit.gate = Some(choice == 22);
            flags[4] = next() % 2 == 0;
        }
        24..=26 => {
            unit.max_format_files = Some(0);
            unit.gate = Some(choice == 24);
            if choice != 26 {
                unit.check = "cargo fmt --all -- --check".into();
            }
        }
        27 => unit.exclusive = vec!["tool".into(), blank.into()],
        28 => unit.check = blank.into(),
        29..=41 => {
            unit.gate = Some(true);
            unit.budget_ms = match choice {
                29 => None,
                30 => Some(0),
                31 => Some(60001),
                32 => Some(u64::MAX),
                33 => Some(1),
                _ => Some(60000),
            };
            unit.measured_ms = (choice != 34).then_some(0);
            flags[0] = choice == 35;
            if choice == 36 {
                unit.unavailable_exit = Some(1)
            }
            if choice == 37 {
                unit.awaited = Some(Awaited::default())
            }
            unit.daily = choice == 38;
            flags[1] = next() % 5 == 0;
        }
        42..=46 => {
            unit.awaited = Some(Awaited {
                reason: if choice == 42 { blank } else { "reason" }.into(),
                until: if choice == 43 { blank } else { "until" }.into(),
                diagnostic: Some(
                    ["ready", "\n", blank, "a\nb", "a\rb", "a\u{200b}b"][next() % 6].into(),
                ),
            });
        }
        47 => unit.requires = vec!["ok".into(), blank.into()],
        48..=51 => {
            unit.unavailable_exit = Some([-1, 0, 1, 255, 256, i32::MIN, i32::MAX][next() % 7])
        }
        52 => unit.gate = None,
        53 => unit.paths.clear(),
        54 => unit.block_on_dependency_change = true,
        55 => {
            unit.paths.clear();
            unit.package = Some("pkg".into());
            unit.block_on_dependency_change = true;
        }
        _ => {
            unit.paths.extend(["./bad".into(), "../bad2".into()]);
            unit.readings_ms = Some([0; 5]);
            unit.measured_ms = (next() % 2 == 0).then_some(0);
            unit.check = blank.into();
            unit.gate = None;
        }
    }
    (unit, flags)
}
