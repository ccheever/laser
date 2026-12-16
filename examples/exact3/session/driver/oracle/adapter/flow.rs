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
        "ses_driver_grow" => text(|b| {
            if b.len() < 200 {
                Ok(-1)
            } else {
                Ok(b.len() as i64)
            }
        })
        .len()
        .to_string(),
        "ses_settle" => {
            client.pending.set(true);
            settle(&client).unwrap();
            client.waits.get().to_string()
        }
        "ses_driver_add" | "ses_driver_load" | "ses_driver_suggest" => {
            IdLoans::default().hint(path, "detail")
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
