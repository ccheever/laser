mod generated_cases;
mod k {
    include!(concat!(env!("TMPDIR"), "/abi/driver.rs"));
}

fn main() {
    let pieces = [
        "",
        " warning [",
        "] ",
        "lower-symbol-platform",
        " ships web (a), where it is blank",
        " blank on web too",
        " ships ",
        "a) and b",
        ", where it is blank",
        "é",
        "\n",
        "🌀",
    ];
    let mut state = 13u32;
    let mut bytes = [0; 512];
    let mut cases = 0;
    let limit: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000);
    let ids = [
        "lower-symbol-platform",
        "forma-unreachable",
        "style-undrawn",
        "lower-header-nested",
        "lower-symbol-alias",
        "未知",
        "",
    ];
    let prototype = generated_cases::prototype();
    for i in 0..limit {
        let mut s = match i % 4 {
            0 => "x warning [lower-symbol-platform] ",
            1 => " warning [lower-symbol-platform] x blank on web too",
            2 => " warning [",
            _ => "",
        }
        .as_bytes()
        .to_vec();
        for _ in 0..(i % 11) {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.extend_from_slice(pieces[state as usize % pieces.len()].as_bytes());
        }
        if i % 3 == 0 {
            s.push(i as u8);
        }
        let web = k::cli_web_only_said(&s).unwrap();
        let n = k::cli_web_only_line(&s, state as u64, &mut bytes).unwrap();
        if let Ok(text) = std::str::from_utf8(&s) {
            assert_eq!(web, contract::web_only_said(text), "{s:?}");
            let want = contract::web_only_line(text, state as usize);
            assert_eq!(n, want.len() as i64, "{s:?}");
            assert_eq!(&bytes[..n as usize], want.as_bytes(), "{s:?}");
        } else {
            assert!(!web && n == -2, "{s:?}");
        }
        let id = ids[i % ids.len()];
        let message = String::from_utf8_lossy(&s);
        let warning = contract::CompileError {
            pass: "warning",
            id: id.into(),
            message: message.to_string(),
            span: Default::default(),
            file: None,
            related: Box::new([]),
        };
        let rank = contract::warning_rank(&warning);
        assert_eq!(
            k::cli_warning_rank(id.as_bytes(), message.as_bytes()).unwrap(),
            u32::from(rank)
        );
        assert_eq!(
            k::cli_web_only(id.as_bytes(), message.as_bytes()).unwrap(),
            contract::web_only(&warning)
        );
        assert_eq!(
            k::cli_information(id.as_bytes()).unwrap(),
            contract::information(&warning)
        );
        let mut other = warning.clone();
        other.id = ids[state as usize % ids.len()].into();
        let mut text = id.as_bytes().to_vec();
        text.extend(message.as_bytes());
        let second = text.len() as u32;
        text.extend(other.id.as_bytes());
        let middle = text.len() as u32;
        text.extend(message.as_bytes());
        let ends = [id.len() as u32, second, middle, text.len() as u32];
        let mut order = [99; 2];
        assert_eq!(
            k::cli_driver_warning_order(&text, &ends, &mut order).unwrap(),
            2
        );
        assert_eq!(
            order,
            if rank <= contract::warning_rank(&other) {
                [0, 1]
            } else {
                [1, 0]
            }
        );
        launches(i, state);
        generated_cases::snapshot(i, state);
        generated_cases::shape(&prototype, state);
        generated_cases::import(state);
        generated_cases::display(warning, &s, state);
        generated_cases::trap(i,state);
        cases += 1;
    }
    println!("{cases}");
}

#[path = "adapter/steps.rs"]
mod steps;
fn launches(i: usize, seed: u32) {
    let selector = format!("https://api.test/{seed}é");
    let own = if i & 1 == 1 {
        selector.as_str()
    } else {
        "other"
    };
    let epoch = if i & 2 == 2 { "  epoch now\n" } else { "" };
    let leading = if i & 4 == 4 { "  tap \"before\"\n" } else { "" };
    let src = format!(
        "epoch now\nfail fetch \"{selector}\"\n\ntest \"one\"\n{epoch}{leading}  fail fetch \"{own}\"\n  tap \"go\"\n\ntest \"two\"\n  tap \"ok\"\n"
    );
    let file = contract_syntax::parse(&src).unwrap_or_else(|e| panic!("{src:?} {e:?}"));
    let rust = contract::tests(&src).unwrap_or_else(|e| panic!("{src:?} {e:?}"));
    let mut text = Vec::new();
    let mut rows = Vec::new();
    let mut steps = Vec::new();
    let mut ends = Vec::new();
    for s in &file.launch {
        steps::push(s, &mut text, &mut rows);
        steps.push(s);
    }
    for test in &file.tests {
        for s in &test.steps {
            steps::push(s, &mut text, &mut rows);
            steps.push(s);
        }
        ends.push(steps.len() as u32);
    }
    let mut order = [99; 12];
    let mut offsets = [99; 2];
    let n = k::cli_tests_batch(
        &text,
        &rows,
        file.launch.len() as u32,
        &ends,
        &mut offsets,
        &mut order,
    )
    .unwrap();
    let mut pos = 0;
    for (test, end) in rust.iter().zip(offsets) {
        for step in &test.steps {
            assert_eq!(steps[order[pos] as usize], step, "{src:?}");
            pos += 1;
        }
        assert_eq!(end as usize, pos, "{src:?}");
    }
    assert_eq!(n, pos as i64, "{src:?}");
    let prop = format!("value{seed}");
    let src = format!("component App({prop}: string):\n  view\n    text {prop}\n");
    let e = contract::standalone_root(&src).unwrap_err();
    assert_eq!(e.id, "analyze-root-props", "{src:?}");
    let mut dst = [0; 512];
    let n = k::cli_root_props(b"App", prop.as_bytes(), &[prop.len() as u32], &mut dst).unwrap();
    assert_eq!(n, e.message.len() as i64, "{src:?}");
    assert_eq!(&dst[..n as usize], e.message.as_bytes(), "{src:?}");
}
