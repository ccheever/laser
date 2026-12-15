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
