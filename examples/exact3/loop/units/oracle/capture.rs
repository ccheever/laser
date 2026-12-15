fn lo_record(kind: &str, input: impl serde::Serialize, answer: impl serde::Serialize) {
    use std::io::Write;
    use std::sync::Mutex;
    static SEEN: OnceLock<Mutex<BTreeSet<String>>> = OnceLock::new();
    let row = serde_json::to_string(&(kind, input, answer)).unwrap();
    let mut seen = SEEN.get_or_init(Default::default).lock().unwrap();
    if seen.insert(row.clone()) {
        let path = std::env::var_os("LOOP_UNIT_OBSERVATIONS").unwrap();
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        writeln!(f, "{row}").unwrap();
    }
}

#[test]
fn lo_boundaries() {
    for gate in [None, Some(false), Some(true)] {
        for platform in [None, Some(Platform::Linux), Some(Platform::Macos)] {
            let u = Unit {
                gate,
                platform,
                ..Unit::default()
            };
            let _ = (u.gate(), u.hourly_host());
        }
    }
    for (measured_ms, budget_ms) in [
        (Some(0), None),
        (Some(500), Some(601)),
        (Some(501), None),
        (None, Some(503)),
        (Some(u64::MAX / 10), None),
        (Some(u64::MAX / 10 + 1), Some(11)),
        (None, Some(u64::MAX)),
    ] {
        let u = Unit {
            measured_ms,
            budget_ms,
            ..Unit::default()
        };
        for cpu in [
            0,
            4999,
            5000,
            5001,
            5010,
            5011,
            5030,
            5031,
            u64::MAX - 5,
            u64::MAX - 4,
            u64::MAX,
        ] {
            for wall in [0, 119999, 120000, 120001, u64::MAX] {
                let _ = u.hard_over(cpu, wall);
            }
        }
    }
    let mut fixtures: Vec<String> = [
        "test",
        "command",
        "true -v x",
        "command -f arg",
        "command -d x",
        "test -v x",
        "command -v x y",
        "test -f a b c",
        "true  ",
        "true -f y",
        "command -v x$",
        "$bad operand",
        "test -x !a z",
        "command -v ? y",
        "test -d",
        "test -d \t",
        "test\t-f\tfile\x0c",
        "command -v\narg",
        "test\r -x any",
        "",
        ".",
        "..",
        "loop/tables/",
        "loop/tables/units.toml",
        "loop/tables/units/",
        "loop/tables/units/.toml",
        "loop/tables/units/a.toml",
        "loop/tables/units/x/y.toml",
        "loop/tables/units/é.toml",
        "loop/tables/units/a.TOML",
        "loop/tables/units//.toml",
        "loop/tables/recorded.jsonl",
        "loop/tables/replay-ceilings.toml",
        "loop/tables/name",
        "Cargo.lock",
        "rust-toolchain",
        "rust-toolchain.toml",
        "package.json",
        "bun.lock",
        ".cargo/",
        ".cargo",
        ".cargo/x",
        "scripts/gate",
        "scripts/hourly",
        "scripts/queue",
        "game",
        "gpu",
        "apple/world",
        "android/shell",
        "game/..",
        "game/a/../x",
        "game//...",
        "game/./x",
        "game/../",
        "game/..y",
        "game/x/..",
        "game/.",
        "game/",
        "game/é",
        "game//x",
        "true",
        ":",
        "test -x ./a",
        "test -d y",
        "test -f a",
        "command -v a",
        "test -z x",
        "command -v",
        "true false",
        "test -x a b",
        "command -v a b",
        "true\n",
        "true\r",
        "true\x0b",
        " \ttrue\x0c",
        "test  -f   a",
        "test -f \u{0}",
        "test -x $a",
    ]
    .map(String::from)
    .to_vec();
    for byte in 0..=127u8 {
        fixtures.push(char::from(byte).into());
    }
    let base = fixtures.clone();
    for s in &base {
        fixtures.extend([format!("{s}x"), format!("x{s}"), format!("{s}/x")]);
        if let Some((i, _)) = s.char_indices().last() {
            fixtures.push(s[..i].into());
        }
    }
    for s in &fixtures {
        let _ = (
            file_unit(s),
            control(s),
            game_scope::game_path(s),
            blocking_policy::literal(s),
            blocking_policy::lo_prepare(s),
        );
    }
}
