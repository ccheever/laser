fn encode_value(v: &exact_plan::Value, dst: &mut Vec<u8>) {
    use exact_plan::Value;
    match v {
        Value::Number(n) => {
            dst.push(0);
            dst.extend(n.to_bits().to_le_bytes())
        }
        Value::Bool(b) => dst.extend([1, *b as u8]),
        Value::Unit => dst.push(4),
        Value::Option(None) => dst.push(3),
        Value::Option(Some(v)) => {
            dst.push(5);
            encode_value(v, dst)
        }
        Value::Record(xs) | Value::List(xs) => {
            dst.push(if matches!(v, Value::Record(_)) {
                13
            } else {
                14
            });
            dst.extend((xs.len() as u32).to_le_bytes());
            for x in xs.iter() {
                encode_value(x, dst)
            }
        }
        _ => {
            let s = v.as_str().unwrap();
            dst.push(2);
            dst.extend((s.len() as u32).to_le_bytes());
            dst.extend(s.as_bytes())
        }
    }
}
fn probe_constants(out: &mut Vec<serde_json::Value>) {
    let mut base = contract::compile(
        "component App\n  state x = 1\n  derive twice = x + x\n  view\n    text `${twice}`\n",
    )
    .unwrap();
    let mut record = |base: &exact_plan::Plan, root| {
        let plan = Plan::new(base);
        let (p, rows) = constant_inputs(&plan, root);
        let mut bytes = vec![];
        if let Some(v) = constants::evaluate(&plan, root) {
            encode_value(&v, &mut bytes);
        }
        out.push(serde_json::json!([11, 0, &plan.code, p, bytes, rows]));
    };
    for b in base.bindings.iter() {
        record(&base, b.expr);
    }
    for s in &base.slots {
        record(&base, s.init);
    }
    for d in &base.derives {
        record(&base, d.body);
    }
    let mut samples = vec![
        vec![4, 40],
        vec![3, 5, 40],
        vec![1, 1, 40],
        vec![2, 0, 0, 0, 0, 40],
        vec![1, 1, 27, 40],
        vec![8, 0, 0, 0, 0, 40],
        vec![0],
        vec![255],
        vec![33, 0, 40],
        vec![4, 33, 2, 40],
        vec![4, 4, 21, 40],
        vec![4, 4, 14, 2, 0, 0, 0, 40],
    ];
    for x in [0.0_f64, -0.0, 1.25, 1e-300, f64::INFINITY] {
        let mut data = vec![0];
        data.extend(x.to_le_bytes());
        data.push(40);
        samples.push(data);
    }
    let mut nested = vec![0, 124, 185, 38, 151, 16, 109, 251, 133];
    nested.extend([5; 28]);
    nested.push(40);
    samples.push(nested);
    samples.push(vec![40]);
    for v in samples {
        let root = Code {
            offset: base.code.len() as u32,
            len: v.len() as u32,
        };
        base.code.to_mut().extend(v);
        record(&base, root);
    }
    let slot = base.slots[0].clone();
    for count in [1, 2, 63, 64] {
        let mut bytes = vec![];
        base.slots.clear();
        for i in 0..=count {
            let offset = bytes.len() as u32;
            let mut row = slot.clone();
            if i < count {
                bytes.push(6);
                bytes.extend((i as u32 + 1).to_le_bytes())
            } else {
                bytes.push(0);
                bytes.extend(3.25_f64.to_le_bytes())
            }
            bytes.push(40);
            row.init = Code {
                offset,
                len: bytes.len() as u32 - offset,
            };
            base.slots.push(row);
        }
        base.code = bytes.into();
        record(&base, base.slots[0].init);
        base.slots[count].init = base.slots[0].init;
        record(&base, base.slots[0].init);
    }
}
