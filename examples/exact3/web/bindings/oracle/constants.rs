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
        // Exercise the actual adapter's 256-word loans and retries on these same plans.
        let mut actual = vec![];
        if let Some(v) = adapter_constants::evaluate(&plan, root) {
            encode_value(&v, &mut actual);
        }
        assert_eq!(actual, bytes, "constant at {root:?}");
        // Each lowered step occupies two K words. Record the boundary for large roots.
        let words = if root.len > 1000 {
            assert!(!bytes.is_empty());
            2 * exact_core_eval::lower(plan.code(root)).unwrap().len()
        } else {
            0
        };
        out.push(serde_json::json!([11, words, &plan.code, p, bytes, rows]));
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
    for expr in [
        r#""""#,
        r#""a""#,
        r#""abc".split("").length"#,
        r#""abc".split("b").length"#,
    ]
    .into_iter()
    .map(String::from)
    .chain([125, 126, 400].map(|n| format!("[{}].length", vec!["0.5"; n].join(","))))
    {
        let source =
            format!("component App\n  derive value = {expr}\n  view\n    text `${{value}}`\n");
        let compiled = contract::compile(&source).unwrap();
        record(&compiled, compiled.derives[0].body);
    }
    // The constant evaluator must preserve the sign and payload of a
    // quiet NaN and set the quiet bit when consuming a signaling NaN.
    let q = 0xfffc224d919a8a2d_u64;
    let s = 0x7ff0000000000001_u64;
    let finite = 0x5145bfff8449b233_u64;
    let mut arithmetic = vec![];
    for op in 15..=19 {
        for (a, b) in [(finite, q), (s, finite), (q, finite), (finite, s)] {
            let mut bytes = vec![0];
            bytes.extend(a.to_le_bytes());
            bytes.push(0);
            bytes.extend(b.to_le_bytes());
            bytes.extend([op, 40]);
            arithmetic.push(bytes);
        }
    }
    // Both operands NaN, an infinity boundary and a subnormal.
    // (q,s) lives in target-pairs.json because the expected bytes differ.
    // The native 405-pair matrix still compares it through the real adapter.
    for (a, b) in [(s, q), (q, q ^ 1), (s, s ^ 2),
                   (f64::INFINITY.to_bits(), 1), (f64::NEG_INFINITY.to_bits(), 0x8000000000000000)] {
        let mut bytes = vec![0];
        bytes.extend(a.to_le_bytes());
        bytes.push(0);
        bytes.extend(b.to_le_bytes());
        bytes.extend([15, 40]);
        arithmetic.push(bytes);
    }
    // Map a list item through the same binary operator in a child frame.
    let mut mapped = vec![0];
    mapped.extend(q.to_le_bytes());
    mapped.extend([14, 1, 0, 0, 0, 48, 32, 0, 0, 0, 38, 0, 0, 0]);
    mapped.extend(finite.to_le_bytes());
    mapped.extend([15, 40]);
    arithmetic.push(mapped);
    for bytes in arithmetic {
        let offset = base.code.len();
        let root = Code { offset: offset as u32, len: bytes.len() as u32 };
        base.code.to_mut().extend(bytes);
        record(&base, root);
        base.code.to_mut().truncate(offset);
    }
    let mut samples = vec![
        vec![0, 0, 0, 0, 0, 0, 0, 0x14, 0x40, 5, 32, 40],
        vec![3, 32, 40],
        vec![4, 32, 40],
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
    // Prime a Unit slot, then request it again just below and at the depth limit.
    for count in [62, 63] {
        let mut bytes = vec![6, 0, 0, 0, 0, 36, 6, 1, 0, 0, 0, 40];
        base.slots.clear();
        for i in 0..=count {
            let offset = bytes.len() as u32;
            if i == 0 {
                bytes.push(4);
            } else {
                bytes.push(6);
                bytes.extend((if i == count { 0 } else { i + 1_u32 }).to_le_bytes());
            }
            bytes.push(40);
            let mut row = slot.clone();
            row.init = Code {
                offset,
                len: bytes.len() as u32 - offset,
            };
            base.slots.push(row);
        }
        base.code = bytes.into();
        record(&base, Code { offset: 0, len: 12 });
    }
}
