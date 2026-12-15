fn site_views() {
    use exact_plan::{EventKind, NodesId};
    for (trace, contract, name, fixed, declaration) in [
        (
            "site_static",
            include_str!(concat!(
                env!("RUST_TREE"),
                "/engine/core-plan/tests/fixtures/display-first.contract"
            )),
            "apply",
            4,
            0,
        ),
        (
            "site_repeated",
            include_str!(concat!(
                env!("RUST_TREE"),
                "/engine/core-plan/tests/fixtures/each.contract"
            )),
            "row",
            0,
            2,
        ),
        (
            "site_conditional",
            include_str!(concat!(
                env!("RUST_TREE"),
                "/engine/core-plan/tests/fixtures/when.contract"
            )),
            "answer",
            0,
            3,
        ),
    ] {
        let p = Plan::decode(&contract::compile(contract).unwrap().encode()).unwrap();
        let s = launch(trace, &p, 0., true).unwrap();
        let mut ids = Vec::new();
        s.for_each_test_identifier(|id, identifier| {
            assert_eq!(identifier, name);
            ids.push(id);
        });
        assert_eq!(Some(ids[0]), s.target(name));
        for id in ids {
            for stale in [false, true] {
                let id = SlotId {
                    generation: id.generation + u32::from(stale),
                    ..id
                };
                let (fixed, declaration) = if stale { (0, 0) } else { (fixed, declaration) };
                let node = |value: Option<NodesId>| value.map_or(0, |v| v.0 as u64 + 1);
                for (mode, actual) in [
                    node(s.node_site(id)),
                    node(s.site_of(id)),
                    s.is_live_slot(id) as u64,
                ]
                .into_iter()
                .enumerate()
                {
                    record(
                        trace,
                        54,
                        "",
                        &[],
                        &[mode as u64, 0, fixed, declaration],
                        0,
                        &[actual],
                    );
                }
                let role = s.role(id);
                assert_eq!(role.and_then(|r| r.1), (!stale).then_some(name));
                let source = if stale {
                    0
                } else if fixed != 0 {
                    1
                } else {
                    2
                };
                record(
                    trace,
                    55,
                    "",
                    &[],
                    &[(fixed != 0) as u64, 2 * (declaration != 0) as u64, 0],
                    0,
                    &[source, role.is_some_and(|r| r.0) as u64],
                );
                for kind in [EventKind::Press, EventKind::Input] {
                    let chosen = fixed + declaration;
                    let range = chosen
                        .checked_sub(1)
                        .map(|i| p.nodes.get(i as usize).unwrap().handlers)
                        .unwrap_or_default();
                    let events: Vec<_> = range.iter().map(|i| p.handler(i).event as u8).collect();
                    let actual = s.handler_row(id, kind);
                    let result = actual.map_or(0, |h| {
                        assert_eq!(h.event, kind);
                        range
                            .iter()
                            .find(|&i| {
                                p.handler(i).event == h.event && p.handler(i).action == h.action
                            })
                            .unwrap()
                            .0 as u64
                            + 1
                    });
                    record(
                        trace,
                        54,
                        "",
                        &[],
                        &[3, 0, fixed, declaration],
                        0,
                        &[chosen],
                    );
                    record(
                        trace,
                        56,
                        std::str::from_utf8(&events).unwrap(),
                        &[],
                        &[
                            chosen,
                            p.nodes.len() as u64,
                            range.start as u64,
                            kind as u64,
                        ],
                        0,
                        &[result],
                    );
                }
            }
        }
    }
}

fn delivered_args() {
    use exact_plan::EventKind::{
        Change, Input, Pointerdown, Pointermove, Pointerup, Press, Reorderdrop,
    };
    let extras = [
        Value::str("extra"),
        Value::str("second"),
        Value::str("record"),
    ];
    for (n, params, expr) in [
        (0, "", "\"called\""),
        (1, "(a: string)", "a"),
        (2, "(a: string, b: string)", "b"),
        (3, "(a: string, b: string, c: string)", "c"),
        (4, "(a: string, b: string, c: string, d: string)", "d"),
    ] {
        let call = if n == 0 {
            "fire".to_owned()
        } else {
            format!("fire({})", vec!["result"; n].join(","))
        };
        let source = format!(
            "component App\n  state result = \"initial\"\n  action fire{params}\n    result = {expr}\n  view\n    button \"Go\" press={call} testId=\"go\"\n"
        );
        let p = contract::compile(&source).unwrap();
        let portable = [
            (0, Press, 1),
            (1, Change, 2),
            (1, Input, 2),
            (2, Reorderdrop, 3),
        ];
        let pointer = [(0, Pointerdown, 2), (0, Pointerup, 1), (0, Pointermove, 3)];
        let cases: &[_] = if cfg!(cp_appkit) { &pointer } else { &portable };
        for &(mode, kind, available) in cases {
            for bound in 0..=n {
                let mut p = p.clone();
                p.handlers[0].event = kind;
                // Preserve the compiled arguments as a prefix and supply the
                // remaining parameters through the real delivery code.
                p.handlers[0].args.len = bound as u32;
                let name = format!("deliver_{n}_{bound}_{}", kind as u8);
                let mut s = launch(&name, &p, 0., true).unwrap();
                let id = s.target("go").unwrap();
                let supplied = &extras[..available];
                let out = match mode {
                    0 => s.dispatch_at_args(id, kind, supplied, Some(18.)),
                    1 => s.dispatch_control_event(
                        id,
                        kind,
                        extras[0].clone(),
                        extras[1].clone(),
                        Some(18.),
                    ),
                    _ => s.dispatch_reorder_drop(
                        id,
                        extras[0].clone(),
                        extras[1].clone(),
                        extras[2].clone(),
                        Some(18.),
                    ),
                };
                let taken = match out {
                    Ok(changed) => {
                        assert_eq!(changed.len(), usize::from(n == 0 || n > bound));
                        let expected = if n == 0 {
                            Value::str("called")
                        } else {
                            if n == bound {
                                Value::str("initial")
                            } else {
                                extras[n - bound - 1].clone()
                            }
                        };
                        assert_eq!(s.slot(SlotsId(0)), Some(&expected));
                        assert_eq!(s.now(), 18.);
                        n
                    }
                    Err(ActionError::Arity {
                        expected, actual, ..
                    }) => {
                        assert_eq!(expected, n);
                        assert_eq!(s.now(), 0.);
                        actual
                    }
                    Err(e) => panic!("{name} {e:?}"),
                };
                record(
                    &name,
                    57,
                    "",
                    &[],
                    &[mode, kind as u64, bound as u64, n as u64, available as u64],
                    0,
                    &[(taken - bound) as u64],
                );
            }
        }
    }
}
