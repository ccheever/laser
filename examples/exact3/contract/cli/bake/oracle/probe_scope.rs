pub fn scope_case(
    session: &BakedSession,
    seed: u32,
    n: u32,
    op: u32,
    key: u32,
) -> (Vec<u8>, Vec<u8>) {
    let mut frames = vec![];
    for i in 0..n {
        let v = Value::Number(i as f64);
        let region = (seed.wrapping_add(i)) % 5;
        let mut slots = HashMap::new();
        slots.insert(region % 3, v.clone());
        frames.push(match seed.wrapping_add(i) % 4 {
            0 => BakeFrame::When { region, slots },
            1 => BakeFrame::Row {
                region,
                index: (seed ^ i) as usize,
                item: v,
                slots,
            },
            2 => BakeFrame::Bound {
                region,
                value: v,
                slots,
            },
            _ => BakeFrame::ComponentUse {
                def_id: 0,
                carrier_region: region,
                slot_arm: None,
                args: HashMap::from([(region % 3, Code { offset: 0, len: 0 })]),
                values: HashMap::new(),
                slots,
            },
        });
    }
    let scope = BakeScope {
        plan: &session.plan,
        state: &session.eval,
        frames: &frames,
        depth: 0,
    };
    fn val(result: Result<Value, Trap>) -> Option<u32> {
        match result {
            Ok(Value::Number(x)) => Some(x as u32),
            Err(Trap::BadScope { .. }) => None,
            _ => panic!("unexpected scope result"),
        }
    }
    let result = match op {
        0 => scope.cut(Some(key)).map(u32::from),
        1 => scope.cut(None).map(u32::from),
        2 => val(scope.item(key as u16, 17)),
        3 => val(scope.index(key as u16, 17)),
        4 => val(scope.bound(key as u16, 17)),
        5 => scope.owner_slot(key).and_then(|v| val(Ok(v.clone()))),
        6 => scope.component_arg(key).map(|t| t.0 as u32),
        _ => unreachable!(),
    };
    (
        crate::scope_loan::pack(&frames, op, key),
        result.into_iter().flat_map(u32::to_le_bytes).collect(),
    )
}
