fn queries(rows: &mut Vec<Value>, state: &mut State<exact_core_engine::CoreEngine>) {
    use exact_engine_api::ScrollMotion;
    let first = state.record(&Range::Last).unwrap().pop().unwrap();
    write_queries(rows, state, &first);
    for &v in Verdict::ALL {
        let mut t = state.engine.turns(0).remove(0);
        t.verdict = v;
        t.cause = Cause::Deliver(0);
        let r = state.recorded(0, &t, 0);
        let tag = match r.commit {
            Commit::Accepted => 0,
            Commit::Refused { .. } => 1,
            Commit::ReplyRefused { .. } => 2,
            Commit::Door { .. } => 3,
        };
        rows.push(json!(["commit", v as u32, tag, r.completed.is_some()]));
    }
    for (cause, event, c) in [
        (0, 0, Cause::Open("/".into())),
        (2, 0, Cause::Deliver(999)),
        (3, 0, Cause::Edit("brand".into())),
        (1, 0, Cause::Event(Event::Press { node: 1 })),
        (
            1,
            1,
            Cause::Event(Event::Text {
                node: 1,
                text: "Draft".into(),
            }),
        ),
        (1, 2, Cause::Event(Event::Back)),
        (
            1,
            3,
            Cause::Event(Event::DismissModal {
                modal_root_visit: 1,
            }),
        ),
        (
            1,
            4,
            Cause::Event(Event::Scroll {
                node: 1,
                motion: ScrollMotion::End,
                position: None,
            }),
        ),
        (1, 5, Cause::Event(Event::Clock { by_ms: Some(299.) })),
        (
            1,
            7,
            Cause::Event(Event::Shown {
                revision: 1,
                generation: 1,
                input: Box::new(Event::Back),
            }),
        ),
    ] {
        for action in [false, true] {
            let detail = Detail {
                handler: action.then(|| "early".into()),
                ..Default::default()
            };
            let (input, handler) = state.input(0, &c, &detail);
            let tag = match input {
                Input::Scroll { .. } => 1,
                Input::Clock { .. } => 2,
                Input::Open { .. } => 3,
                Input::Press { .. } => 4,
                Input::Type { .. } => 5,
                Input::Back => 6,
                Input::Deliver { .. } => 7,
                Input::Edit { .. } => 8,
                Input::Other { .. } => 10,
                _ => unreachable!(),
            };
            let kind = match handler {
                Handler::Action { .. } => 0,
                Handler::Lands { .. } => 1,
                Handler::Router => 2,
                Handler::Absent => 3,
            };
            rows.push(json!(["input", cause, event, action, tag, kind]));
        }
    }
    for case in 0..12 {
        let ticket = if case == 11 { u64::MAX } else { 2 };
        let mut all = vec![];
        let mut facts = vec![];
        for i in 0..4u64 {
            let mut r = first.clone();
            r.turn = i;
            r.issued.clear();
            r.cancelled.clear();
            r.url = if i >= 2 && [1, 2, 3].contains(&case) {
                "/notes/2"
            } else {
                "/"
            }
            .into();
            let issue = |ticket, target: &str| Issued {
                ticket,
                method: "GET".into(),
                url: "/".into(),
                target: target.into(),
            };
            if i == 0 && case != 0 {
                r.issued.push(issue(7, "detail"));
                r.issued.push(issue(ticket, "list"));
                r.cancelled.push(ticket);
            }
            if i == 2 && (case <= 4 || case == 11) {
                r.cancelled.extend([9, ticket]);
                r.issued.push(issue(3, "last"));
                if case == 4 {
                    r.issued.push(issue(6, "lis"));
                }
                if case < 3 {
                    r.issued.extend([issue(4, "list"), issue(5, "list")])
                }
                if case == 1 {
                    r.commit = Commit::Refused {
                        cause: "bad".into(),
                    }
                }
            }
            if (i == 1 && [1, 6, 7, 8].contains(&case)) || (i == 2 && [4, 6, 8, 9].contains(&case))
            {
                r.input = Input::Deliver {
                    ticket,
                    reply: "called".into(),
                };
                r.commit = if i == 1 || case == 8 {
                    Commit::Door {
                        verdict: "Consumed".into(),
                    }
                } else if case == 9 {
                    Commit::ReplyRefused {
                        cause: "wrong kind".into(),
                    }
                } else {
                    Commit::Accepted
                };
            }
            if i == 3 {
                r.cancelled.push(99);
            }
            let kind = match r.commit {
                Commit::Accepted => 0,
                Commit::Refused { .. } => 1,
                Commit::ReplyRefused { .. } => 2,
                Commit::Door { .. } => 3,
            };
            facts.push(json!([0, i, kind, r.url]));
            for w in &r.issued {
                facts.push(json!([1, i, w.ticket, w.target]))
            }
            for t in &r.cancelled {
                facts.push(json!([2, i, t, ""]))
            }
            if let Input::Deliver { ticket, .. } = r.input {
                facts.push(json!([3, i, ticket, ""]))
            }
            all.push(r);
        }
        let result = match request(&all, ticket, |_| None) {
            Ok(Why::Request(w)) => json!([
                w.issued.turn,
                w.settled.map(|s| (s.by.turn, s.how, s.because))
            ]),
            Err(e) => json!({"error":e}),
            _ => unreachable!(),
        };
        rows.push(json!(["request", ticket, facts, result]));
    }

    for s in [
        "draft",
        "order",
        "nothing-declares-this",
        "node 0",
        "node +42",
        "node 4294967295",
        "node 4294967296",
        "node -0",
        "node -1",
        "other/2",
        "here/1",
        "1",
        "+0",
        "1@2",
        "here/002@+03",
        "away/0@0",
        "1@",
        "/1",
        "1/2/3",
        "18446744073709551615@18446744073709551615",
        "18446744073709551616",
        "0@18446744073709551616",
        "1@2@3",
        " 1",
        "é",
        "",
    ] {
        let (start, part) = s.split_once('/').map_or((0, s), |(a, b)| (a.len() + 1, b));
        let parsed = if let Some((a, b)) = part.split_once('@') {
            a.parse::<u64>()
                .ok()
                .zip(b.parse::<u64>().ok())
                .map(|(a, b)| (2, a, b))
        } else {
            part.parse::<u64>().ok().map(|id| (1, id, 0))
        };
        let (kind, id, g) = parsed
            .or_else(|| {
                s.strip_prefix("node ")?
                    .parse::<u32>()
                    .ok()
                    .map(|v| (3, u64::from(v), 0))
            })
            .unwrap_or_default();
        let result = state.why(s).map(|w| match w {
            Why::State(_) => 9,
            Why::Node(_) => 1,
            Why::Absent(_) => 10,
            _ => 0,
        });
        rows.push(json!(["subject", s, kind, id, g, start, result]));
    }
    let mut checkpoint = state.checkpoint();
    for op in [None, Some(2), Some(4), Some(3), Some(0)] {
        if let Some(op) = op {
            let call = match op {
                0 => Between::ResetPresentation,
                2 => Between::Call {
                    op: Op::Sync(Question::SetToken {
                        name: "brand".into(),
                        value: "red".into(),
                    }),
                    edit: None,
                    source: None,
                },
                3 => Between::Call {
                    op: Op::SetStyle {
                        test_id: "order".into(),
                        property: "width".into(),
                        value: exact_session_host::StyleChange::Remove,
                    },
                    edit: None,
                    source: None,
                },
                _ => Between::Call {
                    op: Op::TakeRevision,
                    edit: None,
                    source: None,
                },
            };
            state.between.push((state.turns() as usize, call));
        }
        let entries: Vec<_> = state
            .between
            .iter()
            .map(|(at, e)| {
                (
                    *at,
                    match e.call() {
                        Some(Op::Sync(_)) => 2,
                        Some(Op::SetStyle { .. }) => 3,
                        None => 0,
                        _ => 4,
                    },
                )
            })
            .collect();
        let (n, c, _) = state.located(&checkpoint).unwrap();
        let len = state.turns();
        for (tag, at, cursor, range) in [
            (0, len as usize, entries.len(), Range::Last),
            (1, n, c, Range::At(checkpoint.clone())),
            (2, 0, 0, Range::Since(None)),
            (2, n, c, Range::Since(Some(checkpoint.clone()))),
        ] {
            let records = state.record(&range).unwrap();
            let got: Vec<_> = records
                .iter()
                .map(|r| {
                    let kind = match r.input {
                        Input::Edit { .. } => 8,
                        Input::Style { .. } => 9,
                        _ => 11,
                    };
                    // A trailing ResetPresentation aliases the preceding checkpoint.
                    // Recover the writer position by comparing actual reference checkpoints.
                    let cursor = (0..=entries.len())
                        .find(|&k| {
                            state.checkpoint_at(r.turn as usize + usize::from(kind == 11), k)
                                == r.checkpoint
                        })
                        .unwrap();
                    (r.turn, cursor, kind)
                })
                .collect();
            rows.push(json!(["record", tag, at, cursor, len, entries, got]));
        }
        checkpoint = state.checkpoint();
    }
}

// Include repeated writes to a single slot in the same turn. Turn numbers
// identify citation order. New values identify the precise write chosen.
fn write_queries(
    rows: &mut Vec<Value>,
    state: &State<exact_core_engine::CoreEngine>,
    first: &Recorded,
) {
    let mut seed = 37u32;
    for case in 0..22 {
        let mut all = Vec::new();
        let mut facts = Vec::new();
        let name = if case == 0 { "é" } else { "missing-slot" };
        for rank in 0..5 {
            let mut r = first.clone();
            r.turn = rank;
            r.writes.clear();
            for pos in 0..3 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let path = if case == 1 || seed % 7 == 2 {
                    "other"
                } else {
                    name
                };
                let old = case == 2 || seed % 3 != 0;
                let new = facts.len().to_string();
                r.writes.push(Written {
                    path: path.into(),
                    old: old.then(|| "was".into()),
                    new,
                    at: None,
                });
                facts.push(json!([rank, pos, path, old]));
            }
            all.push(r);
        }
        let result = match state.state(&all, name) {
            Ok(Why::State(s)) => {
                let earlier = s.earlier.iter().map(|c| c.turn).collect::<Vec<_>>();
                let value = s.written.map(|(by, w)| (by.turn, w.new));
                json!([value, s.launched, earlier])
            }
            Err(e) => json!({"error":e}),
            _ => unreachable!(),
        };
        rows.push(json!(["writes", name, facts, result]));
    }
}
