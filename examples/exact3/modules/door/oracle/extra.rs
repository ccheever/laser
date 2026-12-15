// These full public values are compared across both Rust builds. Include
// trace spelling, nested fields and the predicate that consumed the lease.
fn observe<T: std::fmt::Debug>(v: T) {
    println!("observe {v:?}");
}
fn extra() {
    use exact_engine_api::{DurableCompletion, Recovery};
    use exact_grants::{Origin, PathPrefix};
    use exact_module_door::views::{PublishedSnapshots, ViewCommandGate, ViewIncarnation};
    let (mut d, mut reg) = fixture();
    for (name, origin) in [("bad", CallOrigin::Tool), ("innerAllowed", CallOrigin::App)] {
        observe(d.admit_call(
            &mut reg,
            "@exact/demo",
            name,
            &BTreeMap::new(),
            0,
            origin,
            false,
            false,
            false,
            None,
            None,
        ));
    }
    observe(d.bind_package(
        "@exact/demo",
        "default",
        Binding::Real,
        BTreeSet::new(),
        true,
        PermissionState::Prompt,
    ));
    observe(d.availability("@exact/demo", "missing", &BTreeMap::new()));
    observe(d.availability("unknown", "core", &BTreeMap::new()));
    observe(d.trace());
    let mut granted = SessionGrants::default();
    granted.allow_capability("demo.use");
    granted.allow_url_origin("net", Origin::new("http", "a.example", 80));
    granted.allow_path_prefix("file", PathPrefix::new("doc:/safe").unwrap());
    for name in [
        "http://a.example",
        "ws://a.example",
        "http://a.example:80?",
        "http://a.example:0",
        "http://a.example:65535",
        "http://a.example:65536",
        "doc:/safe",
        "doc:/safeX",
        "doc:/safe//nested",
        "doc:/safe/../x",
    ] {
        for spec in [
            GrantSpec::UrlOrigin {
                capability: "net".into(),
                arg: "x".into(),
            },
            GrantSpec::PathPrefix {
                capability: "file".into(),
                arg: "x".into(),
            },
        ] {
            observe(granted.check_spec(&spec, &BTreeMap::from([("x".into(), json!(name))])));
            observe(granted.check_spec(&spec, &BTreeMap::new()));
        }
    }
    let mut schema = door_test_schema();
    let mut op = schema.operations[1].clone();
    op.name = "inspect".into();
    op.args = vec![FieldDecl {
        name: "record".into(),
        ty: TypeRef::Named { name: "Row".into() },
        optional: false,
        doc: "".into(),
    }];
    op.result = op.args[0].ty.clone();
    schema.shapes.push(ShapeDecl {
        name: "Row".into(),
        fields: vec![
            ("bool", TypeRef::Bool),
            (
                "signed",
                TypeRef::Int {
                    min: Some(-4),
                    max: Some(5),
                },
            ),
            (
                "number",
                TypeRef::Float {
                    min: Some(-2.5),
                    max: Some(3.75),
                },
            ),
            (
                "maybe",
                TypeRef::Option {
                    inner: Box::new(TypeRef::String { max_bytes: Some(4) }),
                },
            ),
            ("bytes", TypeRef::Bytes { max_bytes: Some(2) }),
            (
                "items",
                TypeRef::List {
                    item: Box::new(TypeRef::Named {
                        name: "Quality".into(),
                    }),
                    max_len: Some(2),
                },
            ),
            (
                "handle",
                TypeRef::Handle {
                    handle_kind: "photo".into(),
                    borrowed: true,
                },
            ),
        ]
        .into_iter()
        .map(|(name, ty)| FieldDecl {
            name: name.into(),
            ty,
            optional: name != "bool",
            doc: "".into(),
        })
        .collect(),
        doc: "".into(),
    });
    schema.operations.push(op);
    let mut d = ModuleDoor::new(1, 1, Target::Ios, vec![schema], granted, false).unwrap();
    d.bind_package(
        "@exact/demo",
        "default",
        Binding::Double,
        BTreeSet::from(["core".into()]),
        true,
        PermissionState::Prompt,
    )
    .unwrap();
    for value in [
        json!({}),
        json!(true),
        json!({"bool":5}),
        json!({"bool":true,"signed":-5}),
        json!({"bool":true,"signed":6}),
        json!({"bool":true,"signed":u64::MAX}),
        json!({"bool":true,"number":-3}),
        json!({"bool":true,"number":"bad"}),
        json!({"bool":true,"number":4.5}),
        json!({"bool":true,"maybe":0}),
        json!({"bool":true,"maybe":"éé!"}),
        json!({"bool":true,"bytes":[1,2,3]}),
        json!({"bool":true,"bytes":{}}),
        json!({"bool":true,"items":{}}),
        json!({"bool":true,"items":["bad"]}),
        json!({"bool":true,"items":[1]}),
        json!({"bool":true,"items":[1,2,3]}),
        json!({"bool":true,"handle":-1}),
        json!({"bool":false,"signed":-4,"number":3.75,"maybe":"éé","bytes":[0,null],"items":["low","high"],"handle":u64::MAX}),
    ] {
        let result = d.admit_call(
            &mut reg,
            "@exact/demo",
            "inspect",
            &BTreeMap::from([("record".into(), value)]),
            7,
            CallOrigin::App,
            true,
            true,
            false,
            None,
            Some(0),
        );
        observe(&result);
        if let Ok((ctx, _)) = result {
            observe(d.pending_call(ctx.request_id));
            observe(d.deliver_reply(
                &mut reg,
                ctx.request_id,
                &Ok(json!({"bool":false,"items":[5]})),
            ));
            observe(d.deliver_reply(&mut reg, ctx.request_id, &Ok(json!({"bool":true}))));
        }
    }
    observe(d.trace());
    for i in [1, 2] {
        d.settle_durable(
            i,
            "key",
            DurableCompletion {
                operation: 7,
                attempt: i,
                recovery: Recovery::Unknown,
                outcome: Ok(vec![0, i as u8]),
            },
        );
        observe(d.lookup_durable("key"));
    }
    observe(d.lookup_durable("absent"));
    let mut snap = PublishedSnapshots::default();
    snap.publish(
        "a",
        "z",
        json!({"nested":[1,"two",false,null,{"three":4.5}]}),
    );
    snap.publish("a", "a", json!(-100));
    observe(snap.read("a", "z"));
    snap.freeze_turn();
    observe(snap.snapshot_map());
    let mut gate = ViewCommandGate::default();
    let target = ViewIncarnation {
        session_id: 1,
        generation: 1,
        view_id: 0,
        incarnation: 1,
    };
    for t in [
        target,
        ViewIncarnation {
            generation: 2,
            ..target
        },
        ViewIncarnation {
            view_id: 1,
            ..target
        },
    ] {
        observe(gate.record_on_commit(
            true,
            t,
            1,
            "zoom",
            json!(t.incarnation),
            ViewReplayPolicy::CoalesceLatest,
        ));
    }
    observe(gate.retire_incarnation(target));
    observe(gate.record_on_commit(true, target, 1, "zoom", Json::Null, ViewReplayPolicy::Once));
    observe(gate.on_plan_reload());
    observe(gate.discarded());
    observe(gate.replay_for_restore(target));
    let (mut d, mut reg) = fixture();
    for (i, (cmp, admission)) in [
        (PredicateOp::Lt, false),
        (PredicateOp::Eq, true),
        (PredicateOp::Ne, true),
    ]
    .into_iter()
    .enumerate()
    {
        d.register_response_predicates(
            "@exact/demo",
            vec![ResponsePredicate {
                name: format!("check{i}"),
                operation: "outerRetained".into(),
                lhs: PredicateTerm::RequestField {
                    field: "rate".into(),
                },
                op: cmp,
                rhs: PredicateTerm::IntLit { value: 10 },
                admission,
            }],
        );
    }
    for _ in 0..2 {
        observe(d.admit_call(
            &mut reg,
            "@exact/demo",
            "outerRetained",
            &BTreeMap::from([("rate".into(), json!(10))]),
            1,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        ));
    }
    observe(d.deliver_reply_waking(&mut reg, 1, &Ok(json!(true))));
    observe(d.deliver_reply_waking(&mut reg, 1, &Ok(json!(true))));
    observe(d.deliver_reply_waking(&mut reg, 2, &Err("gone".into())));
    observe(d.trace());
}
