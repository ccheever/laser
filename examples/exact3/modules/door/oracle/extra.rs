// These full public values are compared across both Rust builds. Include
// trace spelling, nested fields and the predicate that consumed the lease.
fn observe<T: std::fmt::Debug>(v: T) {
    println!("observe {v:?}");
}
fn extra() {
    integer_edges();
    use exact_engine_api::{DurableCompletion, Recovery};
    use exact_grants::{Origin, PathPrefix};
    use exact_module_door::views::{PublishedSnapshots, ViewCommandGate, ViewIncarnation};
    let mut invalid = door_test_schema();
    invalid.package_id = "no namespace".into();
    invalid.operations.push(invalid.operations[0].clone());
    observe(
        ModuleDoor::new(
            1,
            1,
            Target::Ios,
            vec![invalid],
            SessionGrants::default(),
            false,
        )
        .err(),
    );
    // Generation is public. Verify both the refusal and the state
    // left by unwind against Rust, then exercise the same steps in K.
    let (mut counter, _) = fixture();
    counter.generation = u64::MAX - 1;
    start("generation");
    step(80, &[counter.session_id, counter.generation], 1);
    counter.advance_generation();
    step(107, &[], counter.generation);
    let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        counter.advance_generation()
    }))
    .unwrap_err();
    let message = error
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| error.downcast_ref::<String>().map(String::as_str))
        .unwrap();
    observe(message);
    step(107, &[], 0);
    field(1, 1, counter.generation);
    let (mut swapped, mut registry) = fixture();
    swapped.leases = Default::default();
    swapped.generation = 17;
    swapped.session_id = 29;
    observe(swapped.binding_of("@exact/demo"));
    observe(swapped.admit_call(
        &mut registry,
        "@exact/demo",
        "innerAllowed",
        &BTreeMap::new(),
        0,
        CallOrigin::App,
        false,
        false,
        false,
        None,
        None,
    ));
    let active = std::mem::take(&mut swapped.leases);
    observe(swapped.pending_call_count());
    observe(swapped.issue_callback_authority(1));
    swapped.leases = active;
    observe(swapped.cancel_call(&mut registry, 1));
    observe(swapped.trace());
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
    granted.allow_capability("demo.use");
    granted.allow_path_prefix("file", PathPrefix::new("doc:/safe").unwrap());
    granted.allow_url_origin("net", Origin::new("http", "a.example", 80));
    observe(&granted);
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
    for (idx,value) in [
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
        json!({"bool":true,"signed":5,"number":-2.5,"maybe":null,"items":[]}),
    ].into_iter().enumerate() {
        let result = d.admit_call(
            &mut reg,
            "@exact/demo",
            "inspect",
            &BTreeMap::from([("record".into(), value.clone())]),
            7,
            CallOrigin::App,
            true,
            true,
            false,
            None,
            Some(0),
        );
        record_steps(idx,&value,result.as_ref().err());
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
    d.settle_durable(
        3,
        "key",
        DurableCompletion {
            operation: 8,
            attempt: 1,
            recovery: Recovery::Idempotent,
            outcome: Err(exact_engine_api::DurableFailure {
                kind: exact_engine_api::DurableFailureKind::RecoveryRequired,
                message: "offline ↑".into(),
            }),
        },
    );
    observe(d.lookup_durable("key"));
    observe(d.trace());
    let mut original = LosslessStream::new(2);
    original.push(5).unwrap();
    let mut copied = original.clone();
    observe(original == copied);
    observe(copied.drain_batch(1, |_| Ok(())));
    observe(original == copied);
    copied.push(5).unwrap();
    observe(original == copied);
    let mut gap = LossTolerantStream::new(1);
    gap.push("a");
    gap.push("b");
    let mut same = gap.clone();
    observe(gap == same);
    observe(same.drain_batch(1, |_| Ok(())));
    observe(gap == same);
    let mut h = HandleTable::default();
    let id = h.allocate("k\n", "pkg", "provider", Binding::Fixture, 5, 9);
    let mut second = h.clone();
    observe(second.validate_for_consumer(id, "k", 5, 9, Binding::Real, false));
    observe(second.validate_for_consumer(id, "k", 5, 10, Binding::Real, false));
    observe(second.validate_for_consumer(id, "k\n", 5, 9, Binding::Real, false));
    observe(second.release(id));
    observe(h.active_count());
    let mut snap = PublishedSnapshots::default();
    snap.publish(
        "a",
        "z",
        json!({"nested":[1,"two",false,null,{"three":4.5}]}),
    );
    snap.publish("a", "a", json!(-100));
    observe(snap.read("a", "z"));
    let saved = snap.clone();
    observe(saved == snap);
    snap.freeze_turn();
    observe(saved == snap);
    observe(saved.snapshot_map());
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

// Encode the same record as the public inspect call. Keys are stable
// dictionary slots in this fixture. Rust determines the error independently.
fn record_steps(index: usize, value: &Json, refuse: Option<&DoorError>) {
    start(&format!("record{index}"));
    step(71, &[9, 0, 0, 0, 40, 1], 1);
    step(77, &[1, 40], 2);
    step(76, &[1, 41], 3);
    step(78, &[3, 42], 4);
    step(78, &[3, 43], 5);
    step(71, &[1], 6);
    step(71, &[2, (-4i64) as u64, 5, 3], 7);
    step(71, &[3, (-2.5f64).to_bits(), 3.75f64.to_bits(), 3], 8);
    step(71, &[4, 4], 9);
    step(71, &[6, 0, 0, 0, 9], 10);
    step(71, &[5, 2], 11);
    step(71, &[9, 0, 0, 0, 41, 1], 12);
    step(71, &[7, 2, 0, 0, 12], 13);
    step(71, &[8], 14);
    for (i, ty) in [6, 7, 8, 10, 11, 13, 14].into_iter().enumerate() {
        step(72, &[2, 10 + i as u64, ty, (i != 0) as u64], 15 + i as u64);
    }
    fn emit(next: &mut u64, parent: u64, key: u64, v: &Json) {
        let p = *next;
        *next += 1;
        let (tag, data, len) = match v {
            Json::Null => (0, 0, 0),
            Json::Bool(b) => (1, *b as u64, 0),
            Json::Number(m) if m.is_u64() => (3, m.as_u64().unwrap(), 0),
            Json::Number(m) if m.is_i64() => (2, m.as_i64().unwrap() as u64, 0),
            Json::Number(m) => (4, m.as_f64().unwrap().to_bits(), 0),
            Json::Array(a) => (6, 0, a.len()),
            Json::Object(o) => (7, 0, o.len()),
            Json::String(s) => (
                5,
                match s.as_str() {
                    "low" => 42,
                    "high" => 43,
                    _ => 44,
                },
                s.len(),
            ),
        };
        step(
            73,
            &[
                parent,
                key,
                tag,
                data,
                len as u64,
                v.as_f64().unwrap_or_default().to_bits(),
            ],
            p,
        );
        if let Some(fields) = v.as_object() {
            for (i, name) in [
                "bool", "signed", "number", "maybe", "bytes", "items", "handle",
            ]
            .into_iter()
            .enumerate()
            {
                if let Some(child) = fields.get(name) {
                    emit(next, p, 10 + i as u64, child);
                }
            }
        }
        if let Some(a) = v.as_array() {
            for (i, child) in a.iter().enumerate() {
                emit(next, p, i as u64, child);
            }
        }
    }
    emit(&mut 22, 0, 50, value);
    let status = match refuse {
        None => 0,
        Some(DoorError::InvalidArgument { reason, .. }) => {
            [
                ("missing required field", 4),
                ("expected bool", 5),
                ("expected integer", 6),
                ("below minimum", 7),
                ("above maximum", 8),
                ("expected finite number", 9),
                ("expected string", 11),
                ("string length", 12),
                ("expected byte array", 13),
                ("byte length", 14),
                ("expected list", 15),
                ("list length", 16),
                ("expected handle id", 17),
                ("expected enum", 18),
                ("not a member", 19),
                ("expected object", 20),
            ]
            .into_iter()
            .find(|(needle, _)| reason.contains(needle))
            .unwrap()
            .1
        }
        other => panic!("{other:?}"),
    };
    step(75, &[1, 22, 50], status);
}
fn integer_edges() {
    let mut schema = door_test_schema();
    let mut op = schema.operations[1].clone();
    op.name = "intEdge".into();
    op.resources.clear();
    op.args = vec![FieldDecl {
        name: "i".into(),
        ty: TypeRef::Int {
            min: Some(i64::MIN),
            max: Some(i64::MAX),
        },
        optional: false,
        doc: "".into(),
    }];
    schema.operations.push(op);
    let mut grants = SessionGrants::default();
    grants.allow_capability("demo.use");
    let mut d = ModuleDoor::new(1, 1, Target::Ios, vec![schema], grants, false).unwrap();
    d.bind_package(
        "@exact/demo",
        "default",
        Binding::Real,
        BTreeSet::from(["core".into()]),
        true,
        PermissionState::Granted,
    )
    .unwrap();
    let mut reg = HostCoordinatorRegistry::default();
    start("integer_edges");
    step(71, &[2, i64::MIN as u64, i64::MAX as u64, 3], 1);
    for (i, v) in [
        json!(i64::MIN),
        json!(-1),
        json!(i64::MAX - 1),
        json!(i64::MAX),
        json!(1u64 << 63),
        json!(u64::MAX),
        json!(1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let got = d.admit_call(
            &mut reg,
            "@exact/demo",
            "intEdge",
            &BTreeMap::from([("i".into(), v.clone())]),
            7,
            CallOrigin::App,
            true,
            true,
            false,
            None,
            None,
        );
        observe(&got);
        let status = match got {
            Ok((context, _)) => {
                d.complete_call(&mut reg, context.request_id, false)
                    .unwrap();
                0
            }
            Err(DoorError::InvalidArgument { field, reason })
                if field == "i" && reason == "expected integer" =>
            {
                6
            }
            other => panic!("{other:?}"),
        };
        let (tag, data) = if let Some(n) = v.as_u64() {
            (3, n)
        } else if let Some(n) = v.as_i64() {
            (2, n as u64)
        } else {
            (4, v.as_f64().unwrap().to_bits())
        };
        let row = 2 + i as u64;
        step(73, &[0, 1, tag, data], row);
        step(75, &[1, row, 1], status);
    }
}
