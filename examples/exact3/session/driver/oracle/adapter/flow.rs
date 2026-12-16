// This file runs inside driver.rs, so private paths are exercised as shipped.
fn observe(name: &str) -> String {
    use CompileMode::{Authored, Development};
    let path = Path::new(".");
    let client = Client::default();
    let faults = Faults::default();
    let mut test = TestDecl::default();
    match name {
        "ses_test_run" | "ses_driver_resume" => format!(
            "{:?}",
            run(path, Carrying, &test, Development, |_, _| Ok(7))
        ),
        "ses_driver_mode" => format!("{:?}", Development.compiled(path).err()),
        "ses_driver_start" => matches!(
            start_replay(path, path, Carrying, Development),
            Ok(Started::New(_))
        )
        .to_string(),
        "ses_driver_entry" => entry(path).display().to_string(),
        "ses_driver_dir" => Dir::fresh().is_ok().to_string(),
        "ses_test_parse" | "ses_driver_declared" | "ses_driver_source" => {
            format!("{:?}", parse(path, "", Authored).err())
        }
        "ses_driver_publish" | "ses_driver_failure" => {
            faults.lock().errors.push("error".into());
            format!("{:?}", drive(&client, &test, &faults, path))
        }
        "ses_driver_layout" | "ses_driver_measured" => format!(
            "{:?}",
            layout(
                &client,
                &Step::ExpectLayout {
                    target: "x".into(),
                    dimension: "width".into(),
                    comparison: 0,
                    value: LayoutOperand::Points(2.),
                    tolerance: None
                }
            )
        ),
        "ses_driver_event" | "ses_driver_replied" => {
            format!("{:?}", run_step(&client, &Step::Clock { arg: "+4".into() }))
        }
        "ses_driver_empty" => released(&[]),
        "ses_driver_pick" | "ses_driver_scalars" | "ses_driver_row" => {
            let mut cache = IdLoans::default();
            cache.extra.push("b".into());
            cache.state.loaded = 1;
            cache.hint(path, "a")
        }
        "ses_driver_order" => equal("x", "y").to_string(),
        "ses_driver_decimal" => format!(
            "{:?}",
            run_step(
                &client,
                &Step::Clock {
                    arg: format!("+{}1", "0".repeat(PAGE))
                }
            )
        ),
        "ses_settle" => {
            client.pending.set(true);
            settle(&client).unwrap();
            client.waits.get().to_string()
        }
        "ses_driver_add" | "ses_driver_load" | "ses_driver_suggest" => {
            IdLoans::default().hint(path, "detail")
        }
        "ses_driver_window" => {
            test.steps = (0..PAGE + 1)
                .map(|_| Step::At {
                    location: "/".into(),
                })
                .collect();
            test.steps.push(Step::ExpectTree {
                target: "a".into(),
                present: false,
            });
            format!("{:?}", drive(&client, &test, &faults, path))
        }
        "ses_driver_take" => {
            faults.lock().hits.push(Hit {
                work: Default::default(),
                reply: crate::Reply::Failed {},
            });
            format!("{:?}", take(&client, &faults, &mut Default::default()))
        }
        "ses_driver_http" => request_line(&("GET".into(), "/".into(), vec![])),
        "ses_driver_chunk" => request_line(&("GET".into(), "/".into(), vec![65; 65540])),
        "ses_driver_number" => number(0.25),
        "ses_driver_standalone" => format!("{:?}", standalone("app", &crate::CoreEngine(true))),
        "ses_driver_answer" => format!("{:?}", open(&client, "/")),
        "ses_driver_quote" => quote("ab"),
        "ses_driver_parts" => msg(32, &[]),
        _ => {
            test.steps.push(match name {
                "ses_driver_tree" | "ses_driver_begin" | "ses_driver_next" => Step::ExpectTree {
                    target: "a".into(),
                    present: false,
                },
                "ses_driver_hintable" => Step::Tap {
                    target: "detail".into(),
                    form: TapForm::Press,
                    modifiers: vec![],
                },
                "ses_driver_equal" => Step::ExpectText {
                    target: "x".into(),
                    value: "a".into(),
                },
                "ses_driver_request" => Step::ExpectRequest {
                    method: "GET".into(),
                    url: "/".into(),
                    body: None,
                },
                "ses_driver_no_requests" => Step::Empty,
                _ => panic!("missing adapter witness for {name}"),
            });
            let mut out = vec![];
            let result = lines(&client, &test, &faults, path, &mut out);
            format!("{result:?} {out:?}")
        }
    }
}
pub fn exercise() {
    boundaries();
    use crate::{Ordering::SeqCst, FLOW, REACHED};
    for (i, name) in k::ENTRIES.iter().enumerate() {
        let normal = observe(name);
        let slot = i + 1;
        REACHED.store(0, SeqCst);
        FLOW.store(slot, SeqCst);
        let changed = observe(name);
        FLOW.store(0, SeqCst);
        assert_eq!(REACHED.load(SeqCst), slot, "unreached {name}");
        assert!(normal != changed, "adapter ignored {name}");
        println!("{name}");
    }
}
use crate::ses_bindings;

// Test the shipped loan boundaries separately from the tiny forced pages
// used by the million-input differential.
fn boundaries() {
    let mut names = IdLoans::default();
    names.state.loaded = 1;
    let long = format!("{}é", "Q".repeat(PAGE - 1));
    let other = long.to_ascii_lowercase();
    names.add("wrong");
    names.add(&long);
    assert_eq!(
        names.hint(Path::new("."), &other),
        format!(" (did you mean {long:?}?)")
    );
    assert_eq!(
        names.hint(Path::new("."), "wrung"),
        " (did you mean \"wrong\"?)"
    );
    assert_eq!(distance("Q", &long), PAGE as u64 - 1);
    assert_eq!(distance(&long, "Q"), PAGE as u64 - 1);
    assert!(hintable(
        0,
        &format!("{}found no field", ".".repeat(PAGE - 3))
    ));
    assert!(declared(&long, [&long].into_iter()));
    assert!(!declared(&long, [&other].into_iter()));
    assert_eq!(
        request_fields(&long, &other),
        (b"".as_slice(), b"x".as_slice())
    );
    assert_eq!(
        request_fields(&long, &long),
        (b"".as_slice(), b"".as_slice())
    );
    for x in [
        format!("+{}1", "0".repeat(PAGE)),
        format!("+1{}e-{}", "0".repeat(PAGE), PAGE),
        format!("+-0.{}1", "0".repeat(PAGE)),
        format!("+1{}e-{}x", "0".repeat(PAGE), PAGE),
        format!("+0.{}4", "0".repeat(PAGE)),
        format!("+1.{}9", "2".repeat(PAGE)),
        format!("+1e{}1", "0".repeat(PAGE)),
        format!("+1e-{}", "9".repeat(PAGE)),
    ] {
        let mut buf = [0; 824];
        let loan = clock_loan(x.as_bytes(), &mut buf);
        let expected = x[1..]
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 0.)
            .map(f64::to_bits);
        let c = Client::default();
        let result = run_step(&c, &Step::Clock { arg: x.clone() })
            .ok()
            .map(|_| c.clock.get());
        assert_eq!(
            result,
            expected,
            "normalized {:?}",
            String::from_utf8_lossy(loan)
        );
    }
    for n in [
        0,
        1,
        7,
        8,
        15,
        16,
        31,
        32,
        63,
        64,
        255,
        256,
        299,
        300,
        PAGE - 1,
        PAGE,
        PAGE + 1,
    ] {
        let a = "x".repeat(n);
        for j in [
            0,
            1,
            7,
            8,
            15,
            16,
            31,
            32,
            63,
            64,
            255,
            256,
            299,
            n.saturating_sub(1),
            n,
        ] {
            let mut b = a.clone();
            if j < n {
                b.replace_range(j..j + 1, "y")
            }
            assert_eq!(declared(&a, [&b].into_iter()), a == b);
            assert_eq!(equal(&a, &b), a == b);
        }
    }
    let quoted = format!("{}🙂\n\u{301}", "a".repeat((1 << 20) - 1));
    assert_eq!(quote(&quoted), format!("{quoted:?}"));
    for cp in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = format!("a{cp}");
        assert_eq!(quote(&s), format!("{s:?}"));
    }
}
