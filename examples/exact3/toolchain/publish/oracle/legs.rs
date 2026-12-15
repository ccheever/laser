use super::*;

fn command(scope: &str, units: &[&str]) -> Command {
    Command {
        command: "cargo test".into(),
        units: units.iter().map(|s| s.to_string()).collect(),
        status: "passed".into(),
        exit_code: Some(0),
        execution: ExecutionKind::Shell,
        artifact_sha256: None,
        capability_scope: scope.into(),
    }
}

fn hourly(commands: Vec<Command>) -> Hourly {
    Hourly {
        schema: 1,
        revision: String::new(),
        tree: String::new(),
        host_os: "macos".into(),
        host_arch: "arm64".into(),
        status: "complete".into(),
        not_started: vec![],
        passed: true,
        passed_count: commands.len(),
        failed_count: 0,
        skipped_count: 0,
        awaited_count: 0,
        refused_count: 0,
        commands,
        record_sha256: None,
    }
}

fn run(row: &Hourly, emit: bool) -> bool {
    let original = row.passed_legs();
    let input = LegInput::new(row);
    let order = input.order();
    let expected = original.as_ref().map(|set| {
        set.iter()
            .map(|leg| {
                input
                    .legs
                    .iter()
                    .position(|&(unit, scope)| unit == leg.unit && scope == leg.capability_scope)
                    .unwrap() as u32
            })
            .collect::<Vec<_>>()
    });
    assert_eq!(order, expected);
    if emit {
        assert_eq!(input.collect(), original);
        println!(
            "{}",
            json!([
                "legs",
                row.passed,
                row.status,
                input.counts,
                input.commands,
                input.data,
                input.ranges,
                expected
            ])
        );
    }
    expected.is_some()
}

pub fn fixed() {
    for v in 0..19 {
        let mut r = hourly(vec![
            command("", &["b", "a"]),
            command("net", &["a", "a\0", "δ"]),
        ]);
        match v {
            0 => {}
            1 => r.passed = false,
            2 => r.status = "incomplete".into(),
            3 => r.status = "complete!".into(),
            4 => r.status = "completE".into(),
            5 => r.not_started.push(String::new()),
            6 => r.failed_count = 1,
            7 => r.skipped_count = u32::MAX as usize,
            8 => r.awaited_count = 1,
            9 => r.refused_count = 1,
            10 => r.passed_count = 1,
            11 => r.passed_count = 3,
            12 => r.commands[1].exit_code = None,
            13 => r.commands[0].units.push("b".into()),
            14 => r.commands[1].capability_scope.clear(),
            15 => r.commands[1].units.push("".into()),
            16 => r.commands[0].status.clear(),
            17 => r.commands[1].artifact_sha256 = Some("X".repeat(64)),
            18 => r.commands[1].units.clear(),
            _ => unreachable!(),
        }
        run(&r, true);
    }
    run(&hourly(vec![]), true);
    run(&hourly(vec![command("", &[])]), true);
    for units in [
        vec!["x"],
        vec!["x", "y"],
        vec!["y", "x"],
        vec!["x", "x"],
        vec!["x", "y", "x"],
        vec!["a", "a", "z"],
        vec!["a", "z", "z"],
        vec!["z", "x", "y", "a", "b", "c"],
        vec!["aa", "a", "á", "abc", "a\0", "\0"],
    ] {
        run(&hourly(vec![command("", &units)]), true);
    }
    for n in 2..=17 {
        let mut words: Vec<_> = (0..n).map(|i| format!("{i:02}")).collect();
        for _ in 0..n.min(3) {
            words.rotate_left(1);
            run(
                &hourly(vec![command(
                    "team",
                    &words.iter().map(String::as_str).collect::<Vec<_>>(),
                )]),
                true,
            );
        }
    }
    for n in [1024, 4097] {
        let words: Vec<_> = (0..n).rev().map(|i| format!("{i:04}")).collect();
        let r = hourly(vec![command(
            "large",
            &words.iter().map(String::as_str).collect::<Vec<_>>(),
        )]);
        assert!(run(&r, false));
    }
}
pub fn generated(i: usize, x: u64, y: u64) -> usize {
    let names = ["a", "b", "ab", "a\0", "δ", "Ω", "🍊", "x"];
    let get = |a: u64, z: u64| names[((a >> z) & 7) as usize];
    let mut r = hourly(vec![
        command(get(x, 9), &[get(x, 0), get(x, 3), get(x, 6)]),
        command(get(y, 9), &[get(y, 0), get(y, 3)]),
    ]);
    match i % 11 {
        0 => r.commands[0].units[0].clear(),
        1 => r.failed_count = 1,
        2 => r.commands[1].exit_code = None,
        3 => r.status.clear(),
        4 => r.commands[1].capability_scope = r.commands[0].capability_scope.clone(),
        _ => {}
    }
    run(&r, false) as usize
}
