// Feed requests to the original private Scope implementation. Use numeric
// payloads to reveal the identity returned by item, bound and slot.
pub fn lexical_vectors(plan: &Plan) {
    use DevFrame::*;
    let snap = project_static_snapshot(plan, &[]).unwrap();
    let slots = |n| HashMap::from([(4, Value::Number(n))]);
    let frames = [
        Rc::new(Row {
            region: 1,
            index: 0,
            item: Value::Number(11.),
            key: "x".into(),
            key_value: Value::Unit,
            slots: slots(3.),
        }),
        Rc::new(ComponentUse {
            carrier_region: 2,
            args: HashMap::from([(1, Code { offset: 17, len: 2 })]),
            values: HashMap::from([(1, Value::Number(23.))]),
            slots: slots(8.),
        }),
        Rc::new(When {
            region: 3,
            arm: 1,
            slots: HashMap::new(),
        }),
        Rc::new(Bound {
            region: 4,
            arm: 0,
            value: Value::Number(77.),
            slots: HashMap::new(),
        }),
    ];
    let wire = [
        1, 0, 1, 0, 0, 0, 0, 3, 1, 2, 0, 0, 0, 0, 0, 2, 3, 1, 0, 0, 0, 2, 3, 4, 0, 0, 0, 0,
    ];
    let payloads = [11, 0, 0, 77];
    let bindings = [1, 4, 4, 3, 2, 4, 4, 8, 2, 5, 1, 17, 2, 6, 1, 23];
    let num = |v: Option<&Value>| match v {
        Some(Value::Number(n)) => *n as i32,
        _ => -1,
    };
    for n in 0..=frames.len() {
        let mut extra = HashMap::new();
        let scope = DevScope {
            plan,
            state: &snap.eval,
            frames: &frames[..n],
            extra_derives: &mut extra,
            tracked_reads: None,
        };
        let mut results = vec![];
        for key in 0..=5 {
            let depth = key as u16;
            results.extend(
                [
                    scope.cut(Some(key)).map_or(-1, i32::from),
                    num(scope.item(depth, 0).ok().as_ref()),
                    num(scope.index(depth, 0).ok().as_ref()),
                    num(scope.bound(depth, 0).ok().as_ref()),
                    num(scope.frame_slot_val(key)),
                    scope.component_arg(key).map_or(-1, |c| c.offset as i32),
                    num(scope.component_arg_val(key)),
                ]
                .map(|v| (v + 1) as u32),
            );
        }
        println!(
            "{}",
            serde_json::json!([
                "scope",
                wire,
                payloads,
                bindings,
                n,
                results,
                scope.cut(None).unwrap()
            ])
        );
    }
}

pub fn resource_vectors(plan: &Plan) {
    use ResourcePart::*;
    let mut snap = project_static_snapshot(plan, &[]).unwrap();
    snap.eval.resources = vec![Some(exact_plan::Value::Number(4.)), None];
    snap.eval.pending_resources = vec![true, false];
    snap.eval.failed_resources = vec![None, Some("offline".into())];
    snap.eval.current_resources = vec![false, true];
    snap.eval.tail.insert(
        0,
        std::array::from_fn(|i| exact_plan::Value::Number((i + 5) as f64)),
    );
    snap.eval.pending_mutations = vec![false, true];
    snap.eval.mutation_failures = vec![
        exact_plan::Value::some(exact_plan::Value::Unit),
        exact_plan::Value::NONE,
    ];
    for (i, inputs) in [[1, 1, 0, 0, 1, 0, 1, 0], [0, 0, 1, 1, 0, 1, 1, 1], [0; 8]]
        .into_iter()
        .enumerate()
    {
        let mut extra = HashMap::new();
        let mut reads = vec![];
        let mut scope = DevScope {
            plan,
            state: &snap.eval,
            frames: &[],
            extra_derives: &mut extra,
            tracked_reads: Some(&mut reads),
        };
        let mut values = vec![];
        for part in [
            Value,
            Pending,
            Failed,
            Current,
            HasMore,
            Capped,
            PendingMore,
            FailedMore,
            FailureMore,
        ] {
            values.push(match scope.resource(i as u32, part, 0).unwrap() {
                exact_plan::Value::Unit => 0,
                exact_plan::Value::Bool(b) => 1 + u32::from(b),
                exact_plan::Value::Option(None) => 3,
                exact_plan::Value::Number(n) => n as u32,
                _ => unreachable!(),
            });
        }
        for failed in [false, true] {
            values.push(u32::from(
                scope.mutation(i, failed, 0).unwrap() == exact_plan::Value::Bool(true),
            ));
        }
        values.push(
            if scope.mutation_failure(i, 0).unwrap() == exact_plan::Value::NONE {
                2
            } else {
                3
            },
        );
        let opcodes: Vec<_> = reads.into_iter().map(|(op, _)| op as u32).collect();
        println!(
            "{}",
            serde_json::json!(["resource_scope", inputs, values, opcodes])
        );
    }
}
