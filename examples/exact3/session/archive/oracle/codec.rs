fn codec_vectors() {
    use exact_studio::api as st;
    let inputs = vec![
        Input::Scroll {
            target: "pane".into(),
            offset: Some("1".into()),
        },
        Input::Clock { by_ms: None },
        Input::Open {
            url: "\u{0}\n\r\t\u{1b}\\\"🚂".into(),
        },
        Input::Press {
            target: "go".into(),
        },
        Input::Type {
            target: "input".into(),
            text: "hello".into(),
        },
        Input::Back,
        Input::Deliver {
            ticket: u64::MAX,
            reply: "reply".into(),
        },
        Input::Edit { token: "t".into() },
        Input::Style {
            target: "a".into(),
            property: "b".into(),
            value: exact_session_host::StyleChange::Remove,
        },
        Input::Style {
            target: "b".into(),
            property: "a".into(),
            value: "c".into(),
        },
        Input::Other { kind: "end".into() },
        Input::Studio(st::Op::Declare(vec![st::Scenario {
            name: "x".into(),
            host: "web".into(),
            url: "/".into(),
            prefix: vec![
                st::Input::Press("p".into()),
                st::Input::Type {
                    test_id: "id".into(),
                    text: "".into(),
                },
                st::Input::Back,
            ],
            fixture: vec![
                st::Answer {
                    method: "get".into(),
                    url: "x".into(),
                    reply: st::Reply::Response {
                        status: 65535,
                        body: "z".into(),
                    },
                },
                st::Answer {
                    method: "put".into(),
                    url: "y".into(),
                    reply: st::Reply::Failed("f".into()),
                },
            ],
            reads: vec![
                st::Read::Texts("txt".into()),
                st::Read::Style {
                    test_id: "t".into(),
                    property: "c".into(),
                },
            ],
            cached: Some(st::Made {
                design: "d".into(),
                preview: st::Preview {
                    url: "".into(),
                    seen: vec![
                        st::Seen::Texts {
                            test_id: "i".into(),
                            texts: vec!["a".into(), "b".into()],
                        },
                        st::Seen::Style {
                            test_id: "i".into(),
                            property: "p".into(),
                            value: None,
                        },
                    ],
                },
            }),
        }])),
        Input::Studio(st::Op::Input {
            scenario: "a".into(),
            input: st::Input::Back,
        }),
        Input::Studio(st::Op::Tick { wait_ms: u64::MAX }),
        Input::Studio(st::Op::Edit {
            token: "a".into(),
            value: "b".into(),
        }),
        Input::Studio(st::Op::Select("x".into())),
        Input::Studio(st::Op::Deselect("y".into())),
        Input::Studio(st::Op::Read),
    ];
    for (i, input) in inputs.into_iter().enumerate() {
        let mut e = make_entry(i as u64, u64::MAX, "");
        e.why.issued.input = input;
        e.why.handler = [
            Handler::Action {
                name: "a".into(),
                at: None,
            },
            Handler::Lands {
                target: "b".into(),
                at: Some("".into()),
            },
            Handler::Router,
            Handler::Absent,
        ][i % 4]
            .clone();
        if i % 2 == 1 {
            e.why.from = None;
        }
        if i % 4 == 0 {
            e.why.settled = None;
        }
        if let Some(q) = &mut e.why.settled {
            q.how = [How::Cancelled, How::Completed, How::RefusedAtDoor][i % 3];
        }
        e.capability.kind = [
            Kind::OneShot,
            Kind::Subscription,
            Kind::Durable(Recovery::Idempotent),
            Kind::Durable(Recovery::Unknown),
        ][i % 4];
        let tape = values::Tape::from_entry(&e, u64::MAX);
        let full = serde_json::to_vec(&(&e.capability, Some(&e.why), u64::MAX)).unwrap();
        let short =
            serde_json::to_vec(&(&e.capability, Option::<Requested>::None, u64::MAX)).unwrap();
        let literal = |s: &[u8]| s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>();
        if let Some(at) = tape.words.iter().position(|v| *v == u16::MAX as u64) {
            let line = std::str::from_utf8(&full).unwrap();
            assert!(line.contains("\"status\":65535"));
            println!("pub fn test_ses_archive_wire_status() -> bool:");
            println!("\tvar w: FixedArray[u64,{}]=fixed_new()", tape.words.len());
            println!("\tvar dst: FixedArray[u8,2048]=fixed_new()");
            for (k, v) in tape.words.iter().enumerate() {
                println!("\tw[{k}]={v}");
            }
            for n in [0u64, 65534, 65535, 65536, 65537] {
                let input = line.replace("\"status\":65535", &format!("\"status\":{n}"));
                let valid = serde_json::from_str::<SpillRecord>(&input).is_ok();
                let expected = if valid { input.len() as i64 + 1 } else { -2 };
                println!("\tif not ses_archive_wire_number(s: b\"{}\", token: b\"{n}\", t: 4, valid: {valid}): return false",literal(input.as_bytes()));
                println!("\tw[{at}]={n}");
                println!("\tif ses_archive_write(words: w.as_slice(), text: b\"{}\", tomb: false, edit dst: dst.as_mut_slice())!={expected}: return false",literal(&tape.text));
            }
            println!("\treturn true");
        }
        println!("pub fn test_ses_archive_wire_{i}() -> bool:");
        println!("\tvar w: FixedArray[u64,{}]=fixed_new()", tape.words.len());
        for (k, v) in tape.words.iter().enumerate() {
            println!("\tw[{k}]={v}");
        }
        println!("\treturn ses_archive_wire_test(w: w.as_slice(), text: b\"{}\", full: b\"{}\", small: b\"{}\")",literal(&tape.text),literal(&full),literal(&short));
    }
    println!("pub fn test_ses_archive_wire_zero() -> bool:");
    for token in [
        "0",
        "00",
        "02",
        "2",
        "20",
        "18446744073709551615",
        "18446744073709551616",
    ] {
        let line = format!(
            r#"[{{"ticket":0,"session":{token},"generation":0,"owner":0,"kind":"OneShot"}},null,1]"#
        );
        let valid = serde_json::from_str::<SpillRecord>(&line).is_ok();
        println!("\tif not ses_archive_wire_number(s: b\"{}\", token: b\"{token}\", t: 3, valid: {valid}): return false",line.escape_default());
    }
    println!("\treturn true");
}
