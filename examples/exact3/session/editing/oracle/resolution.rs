use exact_plan::{Code, DerivesRow, Plan, StrId, TypesId};

fn derived(plan: &mut Plan, body: &[u8], unsettled: bool) -> Code {
    let code = Code {
        offset: plan.code.len().try_into().unwrap(),
        len: body.len().try_into().unwrap(),
    };
    plan.code.to_mut().extend(body);
    plan.derives.push(DerivesRow {
        name: StrId(0),
        ty: TypesId(0),
        body: code,
        owner: None,
        unsettled,
    });
    code
}

fn values(map: &contract::SourceMap) {
    for (count, settled, invalid) in [
        (0, false, false),
        (1, false, false),
        (2, false, false),
        (2, true, false),
        (3, false, true),
        (64, false, false),
        (65, false, false),
    ] {
        let mut plan = Plan::default();
        for i in 0..count {
            let mut next = vec![Opcode::LoadDerive as u8];
            next.extend(((i + 1) as u32).to_le_bytes());
            next.push(Opcode::Return as u8);
            derived(&mut plan, &next, !(settled && i == 1));
        }
        let string = [Opcode::Str as u8, 4, 0, 0, 0, Opcode::Return as u8];
        derived(&mut plan, if invalid { &[255] } else { &string[..] }, true);
        let expr = derived(
            &mut plan,
            &[Opcode::LoadDerive as u8, 0, 0, 0, 0, Opcode::Return as u8],
            false,
        );
        let compiled = Compiled { plan: &plan, map };
        let answer = compiled.value_instruction(expr).map(|ins| {
            [
                ins.pc as u64,
                ins.op as u64,
                ins.args[0],
                ins.args[1],
                ins.args[2],
                ins.number.to_bits(),
            ]
        });
        let rows: Vec<_> = plan
            .derives
            .iter()
            .flat_map(|r| {
                [
                    r.body.offset,
                    r.body.len,
                    u32::MAX,
                    u32::from(r.unsettled),
                    r.ty.0,
                ]
            })
            .collect();
        println!(
            "{}",
            serde_json::json!(["value", rows, &*plan.code, plan.code(expr), answer])
        );
    }
}

fn mapped_records() {
    let root = tempfile::tempdir().unwrap();
    let entry = root.path().join("app.contract");
    let source = fixture(3);
    std::fs::write(&entry, &source).unwrap();
    let entry = entry.canonicalize().unwrap();
    let (plan, map) = contract::compile_path_mapped(&entry).unwrap();
    values(&map);
    let compiled = Compiled {
        plan: &plan,
        map: &map,
    };
    let mut queries = vec![Span::point(1, 1), Span::point(900, 1)];
    let mut rows = Vec::new();
    let mut text = Vec::new();
    let normalized = b"/root/app.contract";
    for i in 0..plan.nodes.len() {
        if let Some((path, (at, _))) = map.node(i) {
            assert_eq!(path, entry);
            rows.extend([text.len() as u32, normalized.len() as u32, at.line, at.col]);
            text.extend_from_slice(normalized);
            queries.push(at);
        } else {
            rows.extend([u32::MAX, 0, 0, 0]);
        }
    }
    for (path, name) in [
        (entry.as_path(), &normalized[..]),
        (Path::new("other"), &b"other"[..]),
    ] {
        for at in &queries {
            let matches = compiled.nodes_at(path, *at).collect::<Vec<_>>();
            println!(
                "{}",
                serde_json::json!(["mapped", rows, text, name, at.line, at.col, matches])
            );
        }
    }
}
