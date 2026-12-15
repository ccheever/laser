fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn words(s: &[u32]) -> String {
    s.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}
fn list(s: &[String]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter()
        .map(|v| format!("{}:{}", v.len(), hex(v.as_bytes())))
        .collect::<Vec<_>>()
        .join(",")
}

fn vectors() {
    syntax_cases();
    warning_cases();
    schedule_cases();
    for s in [
        "",
        "{}",
        r#"{"dependencies":{"@exact/child-process":false}}"#,
        r#"{"devDependencies":{"@exact/child-process":null}}"#,
        r#"{"dependencies":{}}"#,
        r#"{"depEndencies":{"@exact/child-process":true}}"#,
        r#"{"grAnts":["k"]}"#,
        r#"{"grantsMore":["a"]}"#,
        r#"{"grants":["","a","b",3,{},["c"],false]}"#,
        r#"{"nameGrants":["d"],"grants":["a"]}"#,
        r#"{"nameGrants":null,"grants":["β"]}"#,
        r#"{"nameGrants":[],"grants":["x"]}"#,
        r#"{"grants":["e"],"grants":["a"]}"#,
        r#"{"grants":[1,null,"\u00ff"]}"#,
        "[]",
        "{",
        "true",
    ] {
        let (has, lines) = configuration(s.as_bytes());
        println!(
            "json\t{}\t{}\t{}",
            hex(s.as_bytes()),
            has as u8,
            list(&lines)
        );
    }
    for s in [
        "",
        "spawn",
        "@exact/child-process",
        "spawn@exact/child-process",
        "import { execPath } from '@exact/child-process'",
        "execFile\n@exact/child-process",
        "execPath execFile\nspawn\n@exact/child-process",
        "spawn import x @exact/child-process",
        "spawn import@exact/child-process",
        "spawn_ @exact/child-process",
        "123spawn @exact/child-process",
        "βspawn @exact/child-process",
        "spawn1 @exact/child-process",
        "$spawn$ @exact/child-process",
        "importspawn @exact/child-process",
        "@exact/child-process\nspawn @exact/child-process",
        "\nimport{execFile,execPath}@exact/child-process",
    ] {
        println!("import\t{}\t{}", hex(s.as_bytes()), imported(s));
    }
    for ts in [false, true] {
        for spec in [
            "",
            "secret.keep ok",
            "secret.keep ok\nenv.launch bad",
            "secret.keep ok\nnet.listen unexpected",
            "secret.keep ok\nprocess.spawn ",
            "secret.keep a\\nsecret.keep b",
            "secret.keep a\nsecret.keep a",
            "secret.keep a\nunknown",
            "device.midi purpose.midi\nsecret.keep ok",
            "secret.keep a b",
            "secret.keep a\nnet.fetch https://x.test/",
            "secret.keep \\x61",
            "secret.keep \\u0061",
            "secret.keep a\nprocess.spawn path:tar\nprocess.spawn path:tar",
            "secret.keep \\0",
            "secret.keep \\",
            "\n# test\nsecret.keep ok ",
        ] {
            println!(
                "kept\t{}\t{}\t{}",
                ts as u8,
                hex(spec.as_bytes()),
                list(&selected(spec, ts))
            );
        }
    }
    for names in [
        vec![],
        vec!["b.ts"],
        vec!["a-x.ts", "a/b.ts", "a/a.ts", "a-a.rs", "a/b-x.rs", "a/c.rs"],
        vec!["z", "b", "a", "c", "x", "d", "y"],
        vec!["aa", "a", "a/b", "a/b.cc", "a/b/d"],
    ] {
        let mut order: Vec<u32> = (0..names.len() as u32).collect();
        order.sort_by_key(|i| Path::new(names[*i as usize]));
        println!("files\t{}\t{}", names.join(","), words(&order));
    }
}

fn syntax_cases() {
    for s in [
        RESOURCE.to_owned(),
        RESOURCE.replace("state", "sent"),
        RESOURCE.replace("shape M", "shape Missing"),
        app("sendMIDI(\"\", [1])", "column"),
        app("sendMIDI(out,[1])", "column"),
        app("sendMIDI(\"x\", [1])", "column"),
        app("requestMIDIAccess()", "column"),
        app("if true\n      requestMIDIAccess()", "column"),
        app("sendMIDI(\"\", [1])\n    requestMIDIAccess()", "column"),
    ] {
        let mut f = contract_syntax::parse(&s).unwrap();
        for (i, (name, g)) in [
            ("none", "device.camera"),
            ("exactMIDI", "device.camera"),
            ("exactMIDI", "device.camera"),
            ("sendMIDI", "auth.passkey"),
            ("requestMIDIAccess", "device.camera"),
            ("exactMIDI", "device.microphone"),
        ]
        .iter()
        .enumerate()
        {
            let mut m = module(name, &serde_json::json!({"grants":[g]}).to_string());
            m.declared = format!("module{i}");
            f.modules.push(m);
        }
        capture_uses(&f);
    }
    let mut f = contract_syntax::parse(RESOURCE).unwrap();
    capture_uses(&f);
    let r = &mut f.components[0].resources[0];
    r.shape = contract_syntax::TypeExpr::Infer(r.span);
    capture_uses(&f);
    for (i, (extension, lines)) in [
        ("access", vec![]),
        ("access", vec!["device.camera", "auth.passkey"]),
        ("access", vec!["device.camera"]),
        ("other", vec!["device.camera"]),
        ("other", vec!["device.camera", "device.microphone"]),
    ]
    .into_iter()
    .enumerate()
    {
        let mut m = module(
            "exactMIDI",
            &serde_json::json!({"grants":lines}).to_string(),
        );
        m.declared = format!("variant{i}");
        m.extension = extension.into();
        f.modules.push(m);
        capture_uses(&f);
    }
}

fn capture_uses(f: &File) {
    let (data, tables, spans) = ported::capture(&f);
    let mut uses = vec![];
    for (kind, span, offset) in original::uses(&f) {
        let found = spans.iter().position(|v| *v == span).unwrap();
        uses.extend([kind, (found + 1) as u32, offset as u32]);
    }
    print!("uses\t{}", hex(&data));
    for table in &tables {
        print!("\t{}", words(table));
    }
    println!("\t{}", words(&uses));
    for name in [
        "exactMIDI",
        "sendMIDI",
        "requestMIDIAccess",
        "unknown",
        "exactMIDZ",
        "exact",
    ] {
        for commands in [false, true] {
            let id = original::source_use(&f, name, commands)
                .map_or(0, |s| spans.iter().position(|v| *v == s).unwrap() + 1);
            println!(
                "use\t{}\t{}\t{}\t{name}\t{}\t{id}",
                hex(&data),
                words(&tables[0]),
                words(&tables[1]),
                commands as u8
            );
        }
    }
}

fn warning_cases() {
    let dir = fixture();
    for ts in [true, false] {
        let name = if ts { "app.ts" } else { "app.rs" };
        for kind in 1..=6 {
            let mut file = if kind == 1 {
                contract_syntax::parse(RESOURCE).unwrap()
            } else if kind == 2 {
                contract_syntax::parse(&app("requestMIDIAccess()", "column")).unwrap()
            } else {
                contract_syntax::parse(&RESOURCE.replace("state", "sent")).unwrap()
            };
            let call = match kind {
                1 => "exactMIDI()",
                2 => "requestMIDIAccess",
                3 => "spawn",
                4 => "execFile",
                5 => "execPath",
                _ => "example",
            };
            if (3..=5).contains(&kind) {
                fs::write(
                    dir.join("package.json"),
                    r#"{"dependencies":{"@exact/child-process":"1"}}"#,
                )
                .unwrap();
                fs::write(
                    dir.join("child.ts"),
                    format!("import {{ {call} }} from '@exact/child-process';"),
                )
                .unwrap();
            }
            for last in [
                "device.camera",
                "device.unknown",
                "auth.passkey",
                "browser.automation",
                "payment.google-pay",
            ] {
                let mut lines = vec![];
                if kind == 6 {
                    lines = if last=="device.camera" {vec![last]} else {vec!["auth.passkey", last]};
                    file.modules = vec![module(
                        "exactMIDI",
                        &serde_json::json!({"grants":lines}).to_string(),
                    )];
                }
                for (text, table) in [
                    ("", ""),
                    ("", "purpose.midi"),
                    ("device.midi k", ""),
                    ("device.midi k", "k"),
                    ("device.midi k\\ndevice.midi a", "a"),
                    ("device.midi", ""),
                    ("process.spawn path:x", ""),
                    ("auth.passkey x", ""),
                    ("device.camera", ""),
                    ("device.camera k", ""),
                ] {
                    fs::write(dir.join(name), format!("\"{text}\"")).unwrap();
                    let mut t = Strings {
                        base: "nl".into(),
                        ..Default::default()
                    };
                    let keys = t.tables.entry(t.base.clone()).or_default();
                    if !table.is_empty() {
                        keys.insert(table.into(), "test".into());
                    }
                    let warnings = original::check(&file, &dir, Some(&t));
                    assert!(warnings.len() <= 1);
                    let msg = warnings.first().map_or("", |w| w.message.as_str());
                    println!(
                        "warning\t{kind}\t{call}\t{}\t{}\t{table}\t{}\t{}",
                        lines.join(","),
                        hex(text.as_bytes()),
                        ts as u8,
                        hex(msg.as_bytes())
                    );
                }
                if kind != 6 {
                    break;
                }
            }
            if (3..=5).contains(&kind) {
                fs::remove_file(dir.join("child.ts")).unwrap();
                fs::remove_file(dir.join("package.json")).unwrap();
            }
        }
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir_all(&dir).unwrap();
}

// Observe publication order on an app where no requested grant is present.
// Feed the schedule the use rows and the child discovery result separately.
fn schedule_cases() {
    let dir = fixture();
    let mut f = contract_syntax::parse(RESOURCE).unwrap();
    f.modules.push(module("exactMIDI", r#"{"grants":["device.camera"]}"#));
    let (_, _, spans) = ported::capture(&f);
    let mut uses = vec![];
    for (kind, span, offset) in original::uses(&f) {
        let p = spans.iter().position(|v| *v == span).unwrap();
        uses.extend([kind, p as u32 + 1, offset as u32]);
    }
    fs::write(dir.join("app.ts"), "").unwrap();
    fs::write(dir.join("package.json"), r#"{"dependencies":{"@exact/child-process":"1"}}"#).unwrap();
    for call in ["", "spawn", "execFile", "execPath"] {
        let js = format!("\n\nimport {{ {call} }} from '@exact/child-process';");
        fs::write(dir.join("child.ts"), &js).unwrap();
        let process = imported(&js);
        let mut state = [0; 10];
        if process != 0 {
            state[6] = 2 + process as u32;
            state[7] = 1;
            state[8] = (process >> 32) as u32;
        }
        for base in [None, Some("de"), Some("de-AT"), Some("en"), Some("β"), Some("")] {
            let strings = base.map(|name| {
                let mut t = Strings { base: name.into(), ..Default::default() };
                for locale in ["", "da", "de", "de-AT", "de-CH", "en", "β"] {
                    t.tables.entry(locale.into()).or_default();
                }
                t
            });
            let mut data = vec![];
            let mut names = vec![];
            let mut selected = 0;
            if let Some(t) = &strings {
                for (i, (name, table)) in t.tables.iter().enumerate() {
                    names.extend([data.len() as u32, name.len() as u32]);
                    data.extend(name.as_bytes());
                    if std::ptr::eq(table, t.base_table()) {
                        selected = i as u32 + 1;
                    }
                }
            }
            let mut expected = vec![selected];
            let warnings = original::check(&f, &dir, strings.as_ref());
            assert_eq!(warnings, ported::check(&f, &dir, strings.as_ref()));
            for warning in warnings {
                if warning.file.is_some() {
                    expected.extend([state[6], warning.span.line, state[7]]);
                } else {
                    let k = if warning.id == "grant-device-missing" { 1 } else { 6 };
                    expected.extend(uses.chunks_exact(3).find(|u| u[0] == k).unwrap());
                }
            }
            assert_eq!(expected.len(), 1 + uses.len() + 3 * usize::from(process != 0));
            println!("schedule\t{}\t{}\t{}\t{}\t{}\t{}\t{}", base.is_some() as u8,
                hex(base.unwrap_or("").as_bytes()), hex(&data), words(&names),
                words(&state), words(&uses), words(&expected));
        }
    }
    fs::remove_dir_all(&dir).unwrap();
}
