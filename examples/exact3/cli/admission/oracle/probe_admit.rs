pub(super) fn probe_admit(cwd: &Path, keys: &[&str]) {
    use serde_json::json;
    let (plan, map) = contract::CompileSession::new()
        .compile_path_mapped(&cwd.join("app.contract"))
        .unwrap();
    let ctx = AdmissionContext {
        plan: &plan,
        map: &map,
        cwd,
        target: "app.contract",
        host: "ios",
    };
    for &key in keys {
        for (requested, count) in [
            (None, 1),
            (Some("from target"), 2),
            (Some(""), 0),
            (None, usize::MAX),
        ] {
            let mut errors = 0;
            let mut findings = Vec::new();
            let mut lines = Vec::new();
            let calls = std::cell::Cell::new(0);
            push_admission_missing(
                &ctx,
                &[(key.to_string(), count)].into(),
                &Sites::new(),
                |_| {
                    calls.set(calls.get() + 1);
                    requested.map(str::to_string)
                },
                &mut findings,
                &mut lines,
                &mut errors,
            );
            assert_eq!(errors, 1);
            assert_eq!(findings.len(), 1);
            let diag = &findings[0];
            println!(
                "{}",
                json!([
                    "missing",
                    key,
                    requested,
                    count.to_string(),
                    diag.range.is_some(),
                    false,
                    calls.get(),
                    diag.expected,
                    diag.message
                ])
            );
        }
    }
    let mut sites = Sites::new();
    #[cfg(typed)]
    sites.add("regions.container",Some(AdmissionSite::Node(exact_plan::NodesId(0))));
    #[cfg(not(typed))]
    sites.insert(
        "regions.container".into(),
        [AdmissionSite::Node(exact_plan::NodesId(0))].into(),
    );
    for explicit in [false, true] {
        let mut errors = 0;
        let mut findings = Vec::new();
        let mut lines = Vec::new();
        let calls = std::cell::Cell::new(0);
        push_admission_missing(
            &ctx,
            &[("regions.container".into(), 2)].into(),
            &if explicit {
                sites.clone()
            } else {
                Sites::new()
            },
            |_| {
                calls.set(calls.get() + 1);
                Some("host".into())
            },
            &mut findings,
            &mut lines,
            &mut errors,
        );
        let diag = &findings[0];
        println!(
            "{}",
            json!([
                "missing",
                "regions.container",
                "host",
                "2",
                diag.range.is_some(),
                explicit,
                calls.get(),
                diag.expected,
                diag.message
            ])
        );
    }
    for key in [
        "host.ios.node.0.style.",
        "host.ios.node.003.style.foo",
        "host.ios.node.+4.style.💡",
        "host.ios.node.18446744073709551615.style.x",
        "host.ios.node.18446744073709551616.style.x",
        "host.ios.node.99999999999999999999999.style.a",
        "host.ios.node..style.name",
        "host.ios.node.-1.style.foo",
        "host.ios.node.+.style.",
        "host.ios.node.1.prop.name",
        "host.ios.node.7.style.x.style.y",
        "host.macos.node.3.style.foo",
        "",
    ] {
        println!(
            "{}",
            json!([
                "style",
                key,
                host_style(key).map(|(i, name)| (i.to_string(), name))
            ])
        );
    }
    let site = |file: &str, lo: usize, hi: usize| Range::in_text(file, "ab\ncdé東\nxy", lo, hi);
    let anchor = site("a", 0, 1);
    for old in [
        "style.x",
        "value.style.x",
        "style.X",
        "prop.x",
        "value.value.style.x",
        "x",
        "",
    ] {
        for (key, num, related) in [
            ("host.ios.node.4.style.x", 1, false),
            ("host.ios.node.4.style.x", 1, true),
            ("host.ios.node.4.style.x", 2, false),
            ("host.ios.node.4.style.x", 0, false),
            ("host.ios.node..style.x", 1, false),
        ] {
            for other in [anchor.clone(), site("a", 0, 2), site("b", 0, 1)] {
                let mut prev = Diagnostic::new(ids::CHECK_FINDING, "message");
                prev.actual = Some(old.into());
                if related {
                    prev = prev.related(other.clone(), "another".to_owned())
                } else {
                    prev = prev.range(other.clone())
                }
                let wanted = vec![("a".into(), anchor.clone()); num];
                println!(
                    "{}",
                    json!([
                        "duplicate",
                        key,
                        old,
                        num,
                        anchor,
                        other,
                        related,
                        reported_host_style(&[prev], Some(key), &wanted)
                    ])
                );
            }
        }
    }
    for key in [None, Some(""), Some("style.a"), Some("node.💡")] {
        let mut rows = Vec::new();
        for (name, lo, hi) in [
            ("z", 0, 1),
            ("a", 4, 8),
            ("a", 1, 8),
            ("🐣", 2, 3),
            ("a", 1, 2),
            ("b", 4, 4),
            ("A", 0, 1),
            ("a", 0, 1),
            ("", 0, 0),
        ] {
            let mut lines = Vec::new();
            let diag = host_finding(
                &ctx,
                "message".into(),
                key.map(str::to_string),
                None,
                rows.clone(),
                &mut lines,
            );
            let output = diag
                .range
                .iter()
                .chain(diag.related.iter().map(|x| &x.range))
                .collect::<Vec<_>>();
            let notes = diag.related.iter().map(|x| &x.note).collect::<Vec<_>>();
            println!("{}", json!(["finding", key, rows, lines, output, notes]));
            rows.push((name.into(), site(name, lo, hi)));
        }
    }
}

pub(super) fn time_admit(cwd: &Path) {
    use std::{
        hint::black_box,
        time::{Duration, Instant},
    };
    let (plan, map) = contract::CompileSession::new()
        .compile_path_mapped(&cwd.join("app.contract"))
        .unwrap();
    let ctx = AdmissionContext {
        plan: &plan,
        map: &map,
        cwd,
        target: "app.contract",
        host: "ios",
    };
    let rows = (0..128)
        .map(|i| {
            let file = format!("src/{}.contract", (i * 13) % 17);
            let lo = (i * 43) % 128;
            let range = Range {
                file: file.clone(),
                start: lo,
                end: lo + 1,
                line: lo + 1,
                column: 3,
            };
            (file, range)
        })
        .collect::<Vec<_>>();
    let mut elapsed = Duration::ZERO;
    for _ in 0..128 {
        let inputs = black_box(rows.clone());
        let mut lines = Vec::new();
        let message = "message".to_string();
        let key = Some("style.field_sizing".to_string());
        let start = Instant::now();
        let result = black_box(host_finding(&ctx, message, key, None, inputs, &mut lines));
        elapsed += start.elapsed();
        assert_eq!(lines.len(), 128);
        assert_eq!(lines[0], "src/0.contract:1:3: message");
        assert_eq!(result.related.len(), 127);
        assert_eq!(result.range.as_ref().unwrap().start, 0);
        assert!(result.related.windows(2).all(|w| {
            let (a, b) = (&w[0].range, &w[1].range);
            (&a.file, a.start, a.end) <= (&b.file, b.start, b.end)
        }));
    }
    println!("{} 128", elapsed.as_nanos());
}
