fn lo_capture(v: Value) {
    if let Some(path) = std::env::var_os("DEFECTS_VECTORS") {
        let line = format!("{}\n", v);
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap()
            .write_all(line.as_bytes())
            .unwrap();
    }
}

pub fn shape(table: &Table) -> Vec<String> {
    let v = reference_shape(table);
    let rows: Vec<_> = table
        .defect
        .iter()
        .map(|d| json!([d.id, d.class, d.platform, d.unit, d.seed, d.expect, d.awaited]))
        .collect();
    lo_capture(json!(["shape", rows, v]));
    v
}

fn witness(bytes: &[u8], prefix: &str, expect: &str) -> Option<String> {
    let result = reference_witness(bytes, prefix, expect);
    lo_capture(json!(["witness", bytes, prefix, expect, result]));
    result
}

fn judge(row: &Defect, run: &UnitRun) -> (&'static str, Option<String>) {
    let answer = reference_judge(row, run);
    lo_capture(json!([
        "judge",
        row.seed,
        row.expect,
        run.check_bytes,
        run.failure,
        run.interrupted,
        run.unavailable,
        answer
    ]));
    answer
}

#[test]
fn lo_capture_boundaries() {
    for s in ["", " ", "s", "\u{85}", "雪"] {
        for expect in ["", "X", "雪"] {
            for rest in [
                "", " ", "X\r", "xX\n! X", "\u{2002}", "\r\r", "雪", "X\r\n! z",
            ] {
                let t = format!("! {s}{rest}");
                witness(t.as_bytes(), "! ", expect);
            }
        }
    }
    let mut table = Table { defect: vec![] };
    for (i, (id, unit, seed, platform, expect, awaited)) in [
        ("", "u", "s", "a", "", None),
        (" ", "u", "s", "b", "r", Some("x")),
        ("a", "u", "s", "b", "r", None),
        ("a", "u", "s", "a", "r", None),
        ("a", "u", "", "a", "", Some("")),
        ("b", "u", " ", "b", "r", None),
        ("c", "u", "s2", "b", "r", None),
        ("d", "v", "s", "b", "r", None),
    ]
    .into_iter()
    .enumerate()
    {
        table.defect.push(Defect {
            id: id.into(),
            class: i.to_string(),
            platform: platform.into(),
            unit: unit.into(),
            seed: seed.into(),
            expect: expect.into(),
            awaited: awaited.map(String::from),
        });
    }
    shape(&table);
}

fn classify_run(
    phase: &str,
    unit: &Unit,
    output: Result<Output, String>,
    check_bytes: Option<Vec<u8>>,
    interrupted: bool,
) -> UnitRun {
    let (flags, code, log) = match &output {
        Err(s) => (1, None, s.clone()),
        Ok(o) => (
            2 * u32::from(o.timed_out) + 4 * u32::from(o.success),
            o.code,
            o.log.clone(),
        ),
    };
    let flags = flags
        + 8 * u32::from(interrupted)
        + 16 * u32::from(code.is_some())
        + 32 * u32::from(unit.unavailable_exit.is_some())
        + 64 * u32::from(check_bytes.is_some());
    let r = reference_classify_run(phase, unit, output, check_bytes, interrupted);
    let status = u32::from(r.failure.is_some())
        + 2 * u32::from(r.interrupted)
        + 4 * u32::from(r.unavailable.is_some())
        + 8 * u32::from(r.check_bytes.is_some())
        + 16 * u32::from(r.exit.is_some());
    lo_capture(json!([
        "classify",
        phase,
        log,
        flags,
        code,
        unit.unavailable_exit,
        status,
        r.failure
    ]));
    r
}
#[test]
fn lo_classification_edges() {
    let mut unit: Unit = toml::from_str("check='true'\ngate=false\n").unwrap();
    for code in [None, Some(0), Some(-1), Some(i32::MIN), Some(i32::MAX)] {
        unit.unavailable_exit = code;
        let output = Output {
            code,
            log: "é".repeat(2001),
            ..Default::default()
        };
        classify_run("check", &unit, Ok(output), Some(vec![]), false);
    }
    for (reason, interrupted) in [
        ("interrupted", false),
        ("interrupte", false),
        ("failed", true),
        ("failed", false),
    ] {
        classify_run("requirements", &unit, Err(reason.into()), None, interrupted);
    }
}
