use exact_plan::{builder::PlanBuilder, Code, TypeKind, Value};
use exact_plan_analysis::viewport::Viewport;
mod helpers;
include!("viewport.rs");

fn key_vectors() {
    for address in [
        "",
        "/1/002",
        ":9:s:abcdefg",
        ":10:s:abcdefgh",
        ":10:s:abcdefg",
        ":10:s:abcdefghi",
        ":0010:s:abcdefgh:+12:s:abcdefghij",
        ":16:s:abcdefghijklmn",
        ":20:b:abcdefghijklmnopqr",
        ":1:é",
        ":4:😀",
        ":1:u:2:u0:3:d1:",
        ":18446744073709551617:a",
        "/0:2:12:3:u44",
        ":3:s:a:4:n:-0",
        ":5:s:雪:6:b:true",
        ":8:d012:s:A",
        ":+3:s:x:0::1:u",
        ":4:n:xx",
        ":6:n:2.50",
        ":5:n:inf",
        ":5:n:NaN",
        ":6:n:1e-7",
        ":4:d:s:",
        ":3:d5:",
        ":7:s:\"\n\t\\\0",
        ":",
        ":-2:ab",
        "/a",
        "/1:",
        ":4:bad",
        ":2:雪",
        "x",
        ":3:s:a/3:4:bad",
        ":18446744073709551616:x",
        ":3:u1x",
        ":2:s:",
        ":2:b:",
    ] {
        let keys = helpers::parse_for_oracle(address);
        let mut combined = String::new();
        let mut ends = Vec::new();
        for k in keys.iter().flatten() {
            combined.push_str(k);
            ends.push(combined.len());
        }
        println!(
            "{}",
            json!(["keys", address, keys.is_some() as u32, combined, ends])
        );
    }
}

fn viewport_vectors() {
    let mut b = PlanBuilder::new(0, 0);
    let number = b.primitive(TypeKind::Number);
    let flag = b.primitive(TypeKind::Bool);
    let fields: Vec<_> = exact_plan_analysis::viewport::FIELDS
        .iter()
        .map(|s| (*s, number))
        .collect();
    let wide = b.record("Wide", &fields);
    let small = b.record("Small", &[("accessibilityTextSize", flag)]);
    let bad = b.record("Odd", &[("other", number)]);
    let mut v = Viewport::sized(740.25, 139.5);
    v.device_pixel_ratio = Some(2.);
    v.keyboard_height = 48.;
    for (ty, vp) in [
        (wide, Viewport::default()),
        (wide, v),
        (small, v),
        (bad, v),
        (number, v),
    ] {
        let (kind, names, kinds) = fields_for(b.plan(), ty);
        let value = helpers::viewport_record(b.plan(), ty, vp)
            .map(|x| x.to_bytes())
            .unwrap_or_default();
        println!(
            "{}",
            json!(["viewport", kind, names, kinds, viewport_bytes(vp), value])
        );
    }
    let x = Value::Number(9.);
    b.resource("display", "exactViewport", &[], small, Some(&x));
    b.resource("a", "test", &[], number, Some(&x));
    b.resource("b", "test", &[], number, None);
    b.resource("c", "test", &[], number, None);
    b.resource("missing", "test", &[], number, None);
    b.resource("self", "test", &[], number, None);
    b.resource("bad viewport", "exactViewport", &[], bad, Some(&x));
    b.resource("record", "test", &[], small, None);
    b.resource("literal", "test", &[], number, None);
    b.resource("chain", "test", &[], number, None);
    let mut p = b.plan().clone();
    p.resources[3].placeholder = Some(exact_plan::ResourcesId(1));
    p.resources[4].placeholder = Some(exact_plan::ResourcesId(41));
    p.resources[5].placeholder = Some(exact_plan::ResourcesId(5));
    p.resources[8].placeholder_value = p.resources[1].initial;
    p.resources[9].placeholder = Some(exact_plan::ResourcesId(3));
    let (values, flags) = helpers::static_resources(&p);
    for (r, expected) in p.resources.iter().zip(&values) {
        if r.placeholder.is_some() {
            continue;
        }
        let (kind, names, kinds) = fields_for(&p, r.ty);
        println!(
            "{}",
            json!([
                "candidate",
                snapshot_types(&p),
                r.ty.0,
                kind,
                p.str(r.source),
                names,
                kinds,
                viewport_bytes(Viewport::default()),
                p.bytes(r.initial),
                p.bytes(r.placeholder_value),
                expected.as_ref().map(|v| v.to_bytes()).unwrap_or_default()
            ])
        );
    }
    let mut pool = Vec::<Value>::new();
    let mut intern = |value: Option<Value>| {
        let Some(v) = value else { return 0 };
        if let Some(i) = pool.iter().position(|x| *x == v) {
            return i + 1;
        }
        pool.push(v);
        pool.len()
    };
    let mut input = vec![];
    for r in &p.resources {
        let viewport = (p.str(r.source) == "exactViewport")
            .then(|| helpers::viewport_record(&p, r.ty, Viewport::default()))
            .flatten();
        let initial = Value::from_bytes(p.bytes(r.initial)).ok();
        input.extend([
            intern(viewport),
            intern(initial),
            r.placeholder.map_or(0, |s| s.0 as usize + 1),
            intern(exact_plan_analysis::resource_placeholder(&p, r, &[], false)),
        ]);
    }
    let expected: Vec<_> = values.into_iter().map(intern).collect();
    println!(
        "{}",
        json!([
            "resources",
            input,
            expected,
            flags.into_iter().map(u32::from).collect::<Vec<_>>()
        ])
    );
}

fn code_vectors(plan: &Plan) {
    let idx = index::PlanIndex::new(Arc::new(plan.clone()));
    step_vectors(plan, &idx);
    let mut data = vec![];
    let mut meta = vec![];
    for d in &plan.derives {
        meta.extend([d.owner.is_some() as usize, data.len(), d.body.len as usize]);
        data.extend_from_slice(plan.code(d.body));
    }
    let flags: Vec<_> = idx.is_const_derive.iter().map(|&x| u32::from(x)).collect();
    println!("{}", json!(["constants", meta, data, flags]));
    for (&(offset, len), pk) in &idx.pk_finds {
        let raw = plan.code(Code { offset, len });
        let mut cases = vec![raw.to_vec()];
        let target = u32::from_le_bytes(raw[6..10].try_into().unwrap()) as usize;
        let eq = target - if raw[target - 1] == 40 { 2 } else { 1 };
        let mut reverse = raw.to_vec();
        reverse[10..eq].rotate_left(6);
        cases.push(reverse);
        let mut returned = raw.to_vec();
        returned.insert(target, 40);
        returned[6..10].copy_from_slice(&((target + 1) as u32).to_le_bytes());
        cases.push(returned);
        for i in 0..raw.len() {
            let mut m = raw.to_vec();
            m[i] = 255;
            cases.push(m);
        }
        let mut extra = raw.to_vec();
        extra.push(40);
        cases.push(extra);
        let mut nested = raw.to_vec();
        nested[16] = 40;
        nested[17..21].fill(4);
        cases.push(nested);
        for (k, c) in cases.iter().enumerate() {
            let mut p = plan.clone();
            p.code = c.clone().into();
            let find = index::detect_for_oracle(
                &p,
                Code {
                    offset: 0,
                    len: c.len() as u32,
                },
                &idx.is_const_derive,
            );
            let mut expected = vec![];
            let mut steps = vec![];
            if let Some(f) = find {
                let end = if k == 1 { eq - 6 } else { eq };
                expected = vec![
                    f.list_derive_id,
                    f.field_idx,
                    if k == 1 { 10 } else { 16 },
                    end as u32,
                    f.key_steps.len() as u32,
                ];
                let mut key = c[expected[2] as usize..end].to_vec();
                key.push(exact_plan::Opcode::Return as u8);
                steps = packed_steps(&key, &f.key_steps);
            }
            println!("{}", json!(["find", c, flags, expected, steps]));
        }
        let items = idx.plan.derives[pk.list_derive_id as usize].name;
        let view = exact_core_engine::project_static_snapshot_at(
            plan,
            "/articles/layout-solvers",
            None,
            &[],
        )
        .unwrap();
        let list = view.derive(plan.str(items)).unwrap();
        let Value::List(rows) = &list else { panic!() };
        let keys: Vec<_> = rows
            .iter()
            .map(|r| {
                let Value::Record(fields) = r else { panic!() };
                fields[pk.field_idx as usize].as_str().unwrap()
            })
            .collect();
        let key = "layout-solvers";
        let answer = idx
            .try_pk_lookup(pk.list_derive_id, pk.field_idx, &list, key)
            .unwrap();
        let found = rows
            .iter()
            .position(|v| Value::some(v.clone()) == answer)
            .unwrap()
            + 1;
        let ids: Vec<_> = keys
            .iter()
            .map(|k| keys.iter().position(|s| s == k).unwrap() + 1)
            .collect();
        println!("{}", json!(["lookup", ids, ids[found - 1], found]));
    }
}

// A native Step retains a handler pointer, not an opcode. Recover the
// source tag from the Rust PC and verify its handler before serializing.
fn packed_steps(bytes: &[u8], steps: &[exact_core_eval::Step]) -> Vec<u32> {
    use exact_plan::{Opcode, Stdlib};
    let mut result = Vec::new();
    for step in steps {
        let pc = step.pc;
        let op = Opcode::from_wire(bytes[pc]).unwrap();
        let mut dispatch = bytes[pc] as u32;
        let handler = if op == Opcode::Call {
            dispatch |= (bytes[pc + 1] as u32) << 8;
            exact_core_eval::calls::handler(Stdlib::from_wire(bytes[pc + 1]).unwrap())
        } else {
            exact_core_eval::handler(op)
        }
        .unwrap();
        assert!(std::ptr::fn_addr_eq(handler, step.run));
        result.extend([
            dispatch,
            pc as u32,
            step.operand as u32,
            (step.operand >> 32) as u32,
        ]);
    }
    result
}

fn synthetic_codes() {
    // Both programs begin with Unit. Repeat each slice on the reverse pass.
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    for len in [1, 2, 4] {
        b.derive(&len.to_string(), ty, Code { offset: 0, len });
    }
    let mut shared = b.plan().clone();
    shared.code = vec![4, 40, 33, 24].into();
    step_vectors(&shared, &index::PlanIndex::new(Arc::new(shared.clone())));

    for bytes in [
        vec![],
        vec![4, 40],
        vec![33, 24, 40],
        vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 40],
        vec![4, 255],
        vec![33, 255],
        vec![33, 25],
        vec![41, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0],
        vec![29, 0, 0, 0, 0],
        vec![29, 255, 255, 255, 255],
        vec![29, 5, 0, 0, 0],
    ] {
        let mut p = PlanBuilder::new(0, 0).plan().clone();
        p.code = bytes.clone().into();
        let index = index::PlanIndex::new(Arc::new(p));
        let code = Code {
            offset: 0,
            len: bytes.len() as u32,
        };
        let (size, err) = match index.steps(code) {
            Ok(steps) => (packed_steps(&bytes, &steps), String::new()),
            Err(e) => (vec![], e),
        };
        println!("{}", json!(["uncached", bytes, size, err]));
    }

    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::Number);
    let mut data = vec![];
    let mut meta = vec![];
    let mut bodies = vec![
        vec![7, 1, 0, 0, 0],
        vec![4],
        vec![7, 3, 0, 0, 0],
        vec![7, 2, 0, 0, 0],
        vec![7, 44, 0, 0, 0],
        vec![255],
        vec![33, 0],
        vec![33, 1],
        vec![7, 0, 0, 0, 0],
    ];
    for op in [
        6, 8, 9, 10, 11, 35, 43, 44, 45, 46, 47, 50, 51, 52, 53, 56, 57, 58, 59, 60,
    ] {
        let mut row = vec![op];
        let opcode = exact_plan::Opcode::from_wire(op).unwrap();
        for arg in opcode.operands() {
            row.resize(
                row.len()
                    + match arg {
                        exact_plan::Operand::U16 => 2,
                        _ => 4,
                    },
                0,
            );
        }
        bodies.push(row);
    }
    for (i, body) in bodies.iter().enumerate() {
        let code = Code {
            offset: data.len() as u32,
            len: body.len() as u32,
        };
        b.derive(&i.to_string(), ty, code);
        meta.extend([0, code.offset, code.len]);
        data.extend_from_slice(body);
    }
    let mut plan = b.plan().clone();
    plan.code = data.clone().into();
    let idx = index::PlanIndex::new(Arc::new(plan));
    let flags: Vec<_> = idx.is_const_derive.iter().map(|&x| u32::from(x)).collect();
    println!("{}", json!(["constants", meta, data, flags]));
    for (i, (ids, key)) in [
        (vec![1, 258, 1], 1),
        (vec![1, 258, 1], 258),
        (vec![2, 2], 3),
        (vec![1, 0], 1),
        (vec![], 1),
    ]
    .into_iter()
    .enumerate()
    {
        let rows: Vec<_> = ids
            .iter()
            .enumerate()
            .map(|(j, &v)| {
                Value::record(vec![
                    if v == 0 {
                        Value::Unit
                    } else {
                        Value::str(&v.to_string())
                    },
                    Value::Number(j as f64),
                ])
            })
            .collect();
        let result = idx.try_pk_lookup(i as u32, 0, &Value::list(rows.clone()), &key.to_string());
        let pos = match result {
            None => u32::MAX,
            Some(val) => rows
                .iter()
                .position(|v| Value::some(v.clone()) == val)
                .map_or(0, |i| i as u32 + 1),
        };
        println!("{}", json!(["lookup", ids, key, pos]));
    }
}

fn step_vectors(plan: &Plan, index: &index::PlanIndex) {
    let programs = plan
        .derives
        .iter()
        .map(|d| d.body)
        .chain(plan.slots.iter().map(|s| s.init))
        .chain(plan.regions.iter().flat_map(|r| [r.subject, r.key]))
        .chain(plan.bindings.iter().map(|b| b.expr))
        .chain(plan.args.iter().map(|a| a.expr))
        .collect::<Vec<_>>();
    let mut requests = vec![];
    let mut outputs = vec![];
    let mut handles = std::collections::HashMap::new();
    for code in programs.iter().chain(programs.iter().rev()) {
        let key = (code.offset, code.len);
        requests.extend([key.0, key.1]);
        let Some(s) = index.steps_by_code.get(&key) else {
            outputs.push(0);
            continue;
        };
        let next = handles.len() as u32 + 1;
        outputs.extend([*handles.entry(key).or_insert(next), s.len() as u32]);
        outputs.extend(packed_steps(plan.code(*code), s));
    }
    println!(
        "{}",
        json!(["cache", plan.code.as_ref(), requests, outputs])
    );
}
