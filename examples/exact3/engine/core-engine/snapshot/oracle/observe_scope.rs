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
