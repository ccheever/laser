fn doc(raw: &str, file: &str, id: &str, values: [u64; 5]) -> Value {
    let expected = stock_edit(raw, file, Named { id: id.into() }, values);
    let mut events = [0u32; 512];
    let mut text = [0u8; 1024];
    let mut bytes = [0u8; 2048];
    let (ms, budget) = expected
        .as_ref()
        .map(|(_, x, y)| (*x, *y))
        .unwrap_or_default();
    let args = [
        values[0], values[1], values[2], values[3], values[4], ms, budget,
    ];
    let size = k::lo_cli_document(
        raw.as_bytes(),
        file.as_bytes(),
        id.as_bytes(),
        &args,
        &mut events,
        &mut text,
        &mut bytes,
    )
    .unwrap();
    assert_eq!(
        k::lo_cli_budget(ms, false).unwrap(),
        if expected.is_ok() { budget } else { 100 }
    );
    if let Ok((ref want, _, _)) = expected {
        assert!(size <= bytes.len() as u64, "{id} {raw:?} {size} {want:?}");
        assert_eq!(
            std::str::from_utf8(&bytes[..size as usize]).unwrap(),
            want,
            "{id} {raw:?}"
        );
    } else {
        assert_eq!(size, u64::MAX);
    }
    json!([raw, file, id, args, expected.ok().map(|x| x.0)])
}

fn drift(raw: &str, success: bool, timeout: bool, one: bool, ceiling: usize) -> Value {
    let mut output = Output {
        log: raw.into(),
        success,
        timed_out: timeout,
        code: Some(if one { 1 } else { 2 }),
        ..Default::default()
    };
    format_drift(&mut output, ceiling);
    let mut files = [0; 64];
    let mut dst = [0; 192];
    let n = k::lo_cli_drift(
        raw.as_bytes(),
        success,
        timeout,
        one,
        ceiling as u64,
        &mut files,
        &mut dst,
    )
    .unwrap();
    assert_eq!(n >> 32, u64::from(output.success), "{raw:?}");
    let suffix = &output.log[raw.len()..];
    assert_eq!(&dst[..n as u32 as usize], suffix.as_bytes());
    json!([raw, success, timeout, one, ceiling, suffix, output.success])
}

fn measured() -> usize {
    let mut fixed = vec![];
    let unit = "loop/tables/units/measure-pass.toml";
    let file = "copied/pkg.toml";
    for raw in [
        FIXTURE,
        "check = 'true'\n",
        "gate=true\n# hello\ncheck='true'\n# heading\nprepare = 'cargo build'\n",
        "check = 'yes'\nmeasured_ms=0\nbudget_ms=0\nreadings_ms = [1, 2, 3, 4, 5]\n",
        "paths = [\n  'file'\n]\ncheck='true'\n",
        "check='true'",
        "check='true'\n# m\nmeasured_ms = 3 # w\n\n# b\nbudget_ms = 4 # v\n",
    ] {
        fixed.push(doc(raw, unit, "measure-pass", [9, 30, 5, 1, 10]));
    }
    for (raw, name) in [
        ("[[test]]\ncheck='ok'\n", "test[0]"),
        ("[[test]]\ncheck='ok'\n", "test[1]"),
        (
            "[suite.abc]\nbudget_ms  = 1 # hi\nmeasured_ms=0\n",
            "suite.abc",
        ),
        ("[a]\nx=9\n", "z"),
        ("check='a'\n", ""),
        ("[[a]]\nx=1\n[[a]]\nx=2\n", "a[1]"),
    ] {
        fixed.push(doc(raw, file, &format!("{file}#{name}"), [0, 0, 0, 0, 0]));
    }
    // Rust retains the last value's suffix, including spaces before a comma.
    for raw in [
        "u = {}\n",
        "u = { }\n",
        "u={x=1}\n",
        "u={x=1,}\n",
        "u={budget_ms = 1} # hi\n",
        "u = { check = 'true' }\n",
        "u={measured_ms=1, budget_ms=2}\n",
        "u={x=[1,2], measured_ms=1  }\n",
    ] {
        doc(raw, "m", "m#u", [0, 0, 0, 0, 9]);
    }
    let mut drifts = vec![];
    for raw in [
        "",
        "Diff in ::",
        "Diff in a:",
        "Diff in a:7:\r\nDiff in a:8:\n",
        "Diff in c:a:b:\nDiff in c:a:c:\nDiff in c:b:d:\n",
        "error",
        "Error",
        "erro",
        "Error\nDiff in x:1:",
        "diff in x:1:\n",
        "Diff in ::\nDiff in a::\n",
        "Diff in é:0:\n error",
    ] {
        for (s, t, o, c) in [
            (true, false, false, 1),
            (false, false, true, 1),
            (true, true, true, 2),
            (false, false, false, 3),
            (true, false, true, 0),
        ] {
            drifts.push(drift(raw, s, t, o, c));
        }
    }
    let mut millis = vec![];
    for a in [
        0.0,
        0.0005,
        0.0004999999999999999,
        1.0015,
        2.2,
        1e12,
        1e17,
        -0.2,
        f64::INFINITY,
        f64::NAN,
    ] {
        for b in [0.0, 0.125] {
            let ms: f64 = (a + b) * 1000.0;
            millis.push((a.to_bits(), b.to_bits(), ms as u64, ms.round() as u64));
        }
    }
    println!("{}", json!([fixed, drifts, millis]));
    let mut seed = 6031u64;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let mut n = 0;
    for _ in 0..trials() {
        let mut raw = String::new();
        for _ in 0..pick(6) {
            raw.push_str(
                [
                    "Diff in ",
                    "Diff in",
                    "error",
                    "Error",
                    " Error",
                    "Diff in :",
                ][pick(6)],
            );
            raw.push_str(&format!(
                "{}{}",
                pick(4),
                [":1:\n", ":\r\n", "::", "\n", ":x:y:\n", ""][pick(6)]
            ));
        }
        drift(&raw, pick(2) == 1, pick(2) == 1, pick(2) == 1, pick(4));
        let mut raw = String::new();
        let mut keys = vec![
            "check",
            "gate",
            "budget_ms",
            "measured_ms",
            "prepare",
            "readings_ms",
            "paths",
        ];
        for j in 0..7 {
            keys.swap(j, pick(7));
        }
        for key in keys {
            if key != "check" && pick(3) == 0 {
                continue;
            }
            if pick(4) == 0 {
                raw.push_str("\n# comment\n");
            }
            let v = match key {
                "check" | "prepare" => "'true'",
                "gate" => "true",
                "paths" => "['δ']",
                "readings_ms" => "[1,2,3,4,5]",
                _ => "17",
            };
            raw.push_str(&format!(
                "{}{}{}{}\n",
                key,
                [" = ", "=", "  =  "][pick(3)],
                v,
                if key != "readings_ms" && pick(3) == 0 {
                    " # end"
                } else {
                    ""
                }
            ));
        }
        doc(&raw, unit, "measure-pass", [pick(1000) as u64, 2, 3, 4, 5]);
        n += 1;
    }
    n
}
