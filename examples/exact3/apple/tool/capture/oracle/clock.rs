fn clocks(out: &mut impl Write) {
    for archive in [
        "image_reports",
        "images",
        "inputs",
        "vectors",
        "shown",
        "images_shown",
        "image_report",
        "vectorsX",
        "",
    ] {
        for (i, args) in [
            vec![],
            vec!["-D", "CLOCK"],
            vec!["-D", "CAPTURED_CLOCK"],
            vec!["-D", "CLOCK", "-D", "CAPTURED_CLOCK"],
            vec!["CLOCK", "CAPTURED_CLOCK", "-D"],
            vec!["-D", "-D", "CAPTURED_CLOCK", "-D", "CLOCK", "-D"],
            vec!["-D", "CLOCKS", "-D", "CAPTURED_CLOCK"],
            vec!["-D", "CLOCK", "-D", "CAPTURED_CLOC"],
            vec!["-d", "CLOCK", "-D", "CAPTURED_CLOCK"],
        ]
        .into_iter()
        .enumerate()
        {
            for f in 0..6 {
                let capture = (f >= 2).then_some(CapturedInputs {
                    clock: f >= 4,
                    shown: true,
                });
                let result = check_clock(bit(f, 0), capture, archive, &crate::strings(&args));
                let text = result.err().map(|e| e.to_string()).unwrap_or_default();
                record(
                    out,
                    95,
                    f,
                    &format!("{}|{}", archive, args.join(",")),
                    i as u32,
                    &text,
                );
            }
        }
    }
}

fn selection_cases(out: &mut impl Write) {
    let p=contract::compile("component App:\n  state message = \"Copied from the diary\"\n  action copy:\n    copyText(\"First write\")\n    copyText(message)\n  view:\n    button \"Copy entry\" press=copy testId=\"copy-entry\"\n").unwrap();
    let hello = contract::compile_path(&crate::root().join("apps/hello/app.contract")).unwrap();
    let manifest = serde_json::json!({"app":{"id":"org.example.copy","name":"Copy"},"grants":["clipboard.write"]});
    for (i, plan) in [&hello, &p].into_iter().enumerate() {
        for standalone in [false, true] {
            let result = clipboard::select(plan, &manifest, standalone);
            let f = i as u32 + 2 * standalone as u32;
            let status = match result {
                Ok(false) => 0,
                Ok(true) => 1,
                Err(_) => 2,
            };
            record(out, 96, f, "", status, &result.err().unwrap_or_default());
        }
    }

    for (handlers, events) in [
        ("focus=focused", "focus"),
        ("blur=focused", "blur"),
        ("", ""),
    ] {
        let p=contract::compile(&format!("component App\n  state text = \"\"\n  action focused\n    text = \"focus\"\n  view\n    input {handlers} aria-label=\"Field\"\n")).unwrap();
        for f in 0..8 {
            let mut v = vec![];
            add_event_sources(&mut v, &p, bit(f, 0), bit(f, 1), bit(f, 2));
            record(out, 97, f, events, 0, &paths(v));
        }
    }

    let fixture = std::fs::read_to_string(
        crate::root().join("apple/tool/tests/navigation/native_callbacks.contract"),
    )
    .unwrap();
    let mut plans = vec![
        p,
        hello,
        contract::compile_path(
            &crate::root().join("apple/tool/tests/navigation/retained_controls.contract"),
        )
        .unwrap(),
    ];
    for rows in [8, 64] {
        for images in [false, true] {
            let mut source = fixture.clone();
            if images {
                source.push_str("      image \"symbol:star\" width=16 height=16\n");
            }
            source.push_str(&format!(
                "      for i in range({rows}) key=i\n        text `retained ${{i}}`\n"
            ));
            plans.push(contract::compile(&source).unwrap());
        }
    }
    for p in plans {
        for f in 0..16 {
            let row = CapturedInputs::for_plan(&p, bit(f, 0), bit(f, 1), bit(f, 2), bit(f, 3));
            let facts = [
                sharing::uses_share(&p),
                crate::selection::alerts(&p),
                crate::selection::hrefs(&p),
                crate::selection::native(&p, "Field"),
                crate::selection::native(&p, "Range"),
                crate::selection::native(&p, "Switch"),
                crate::selection::native(&p, "Date"),
                crate::selection::native(&p, "Time"),
                exact_core_link::plan_uses_native_views(&p),
                exact_core_link::plan_uses_refresh(&p),
            ];
            let mask = facts
                .iter()
                .enumerate()
                .fold(f, |m, (i, &b)| m | ((b as u32) << (i + 4)));
            let events = p
                .handlers
                .iter()
                .map(|r| (r.event as u8).to_string())
                .collect::<Vec<_>>()
                .join(",");
            record(
                out,
                94,
                mask,
                &events,
                row.map_or(0, |a| 1 + 2 * a.clock as u32 + 4 * a.shown as u32),
                "",
            );
        }
    }
}
