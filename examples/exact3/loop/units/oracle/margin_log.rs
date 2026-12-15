fn lo_margin_log(
    kind: u32,
    label: &str,
    x: u64,
    y: u64,
    ms: Option<u64>,
    checks: Vec<&str>,
    result: Option<&String>,
) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LOOP_MARGIN_OBSERVATIONS") else {
        return;
    };
    let msg = serde_json::to_string(&(kind, label, x, y, ms, checks, result)).unwrap();
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(f, "{msg}").unwrap();
}

#[test]
fn lo_margin_cases() {
    let mut units = lo_empty();
    for check in [
        "",
        "a",
        "\n\r\0\\",
        "\t\"",
        "β\u{301}",
        "\u{2028}🍏",
        "foo",
        "foo",
    ] {
        units.units.push(super::Unit {
            id: format!("row {check}:"),
            check: check.into(),
            ..Default::default()
        });
    }
    for u in &mut units.units {
        for ms in [
            None,
            Some(0),
            Some(2999),
            Some(3000),
            Some(3001),
            Some(4017),
            Some(u64::MAX),
        ] {
            u.measured_ms = ms;
            for (count, seen) in [(0, 0), (1, 0), (1, 1), (2, 1), (2, 2), (2, 3)] {
                let reason = lo_every_reference(u, count, seen);
                lo_margin_log(
                    0,
                    &u.id,
                    count as u64,
                    seen as u64,
                    ms,
                    vec![&u.check],
                    reason.as_ref(),
                );
            }
        }
    }
    for (sum, margin) in [
        (0, 0),
        (1, 0),
        (2, 1),
        (7, 7),
        (9, 10),
        (10, 9),
        (24000, 24000),
        (24001, 24000),
        (30000, 30000),
        (u64::MAX, u64::MAX - 1),
    ] {
        units.selection_margin_ms = margin;
        for label in ["", "a/é/🧪", "copied/fixture.toml#verification[0]"] {
            let msg = units.lo_copy_reference(label, sum);
            lo_margin_log(2, label, sum, margin, None, vec![], msg.as_ref());
            for n in 0..=units.units.len() {
                let ids: Vec<_> = (0..n).collect();
                let msg = units.lo_path_reference(label, sum, &ids);
                let checks = ids.iter().map(|&i| units.units[i].check.as_str()).collect();
                lo_margin_log(1, label, sum, margin, None, checks, msg.as_ref());
            }
        }
    }
}
