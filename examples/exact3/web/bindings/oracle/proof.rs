// Child of stops in the probe copy. Record the input facts and call the
// original proof with an independent source cache.
#[cfg(test)]
pub(super) fn probe_proofs(out: &mut Vec<serde_json::Value>) {
    let mut raw = writer_fixture();
    let offset = raw.code.len();
    for x in [0, 1, 2, 3, 4, 16, 1024, 4097, 1234567] {
        writer_case(&mut raw, offset, x, Some(out));
    }
    for x in 0..14 {
        lookup_case(&mut raw, offset, x, (-0.0f64).to_bits(), Some(out));
    }
    const SHEET: &str = include_str!("../tests/dimensions/sheet-stop.contract");
    const ASSIGN: &str = "sheetPx = sheetStop(height + velocity * 0.15)";
    let mut cases = vec![
        SHEET.to_owned(),
        SHEET.replace(ASSIGN, "sheetPx = height"),
        SHEET.replace("? 200 : 400", "? projected : 400"),
        SHEET.replace("state sheetPx = 400", "state sheetPx = 350"),
        SHEET.replace("state sheetPx = 400", "state sheetPx = 400 persist"),
        SHEET.replace("? 200 : 400", "? -0 : 0"),
        SHEET.replace("component Sheet:", "component Root:\n  view:\n    column:\n      for row in [0] key=row:\n        Sheet()\n\ncomponent Sheet:"),
    ];
    for limit in [15, 16, 17] {
        let mut prefix = String::new();
        let mut stores = String::new();
        for i in 0..limit - 2 {
            prefix += &format!(
                "fn stop{i}(height: number) -> number = height < 300 ? {} : 400\n",
                201 + i
            );
            stores += &format!("\n    sheetPx = stop{i}(height)");
        }
        cases.push(format!("{prefix}{SHEET}").replace(ASSIGN, &format!("{ASSIGN}{stores}")));
    }
    for (case, source) in cases.into_iter().enumerate() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("app.contract");
        std::fs::write(&entry, source).unwrap();
        let (compiled, map) = contract::compile_path_mapped_with_omissions(&entry, false).unwrap();
        let plan = Plan::new(&compiled);
        compare_writers(&plan, Some(out));
        let mut stores = Vec::new();
        for (i, action) in plan.actions.iter().enumerate() {
            for op in instructions(plan.code(action.body)).map(Result::unwrap) {
                if op.op == Opcode::StoreSlot && op.args[0] == 0 {
                    stores.push(((i as u64) << 32) | op.pc as u64);
                }
            }
        }
        let slot = plan.slot(SlotsId(0));
        if case == 0 {
            let mut session = contract::CompileSession::new();
            session.set_contract_overlays(map.compiled_sources().map(|(p,s)| (p.to_owned(),s.to_owned())).collect::<Vec<_>>());
            let raw = session.symbols_json(&entry,None).unwrap().replace(dir.path().to_str().unwrap(),"/fixture");
            let syms: Symbols = serde_json::from_str(&raw).unwrap();
            let call = syms.references.iter().find(|r| r.kind=="fn").unwrap();
            symbol_case(&raw, call.site.file.to_str().unwrap(),call.site.line,call.site.col,Some(out));
        }
        let mut sources = Sources::new(&map, &entry);
        for delivery in [false, true] {
            for writes in [&stores[..], &[][..]] {
                let delivered = if delivery {
                    BTreeSet::from([SlotsId(0)])
                } else {
                    BTreeSet::new()
                };
                let flags =
                    delivery as u32 + 2 * slot.owner.is_some() as u32 + 4 * slot.persist as u32;
                let initial = match super::constants::evaluate(&plan, slot.init) {
                    Some(Value::Number(n)) => n.to_bits(),
                    _ => f64::NAN.to_bits(),
                };
                let mut values = vec![initial.to_string()];
                for &w in writes {
                    match sources.arms(w) {
                        Ok([a, b]) => values.extend([
                            "0".into(),
                            a.to_bits().to_string(),
                            b.to_bits().to_string(),
                        ]),
                        Err(e) => {
                            values.extend([(1 + e as u32).to_string(), "0".into(), "0".into()])
                        }
                    }
                }
                let answer = prove(
                    &plan,
                    SlotsId(0),
                    &delivered,
                    writes,
                    &mut Sources::new(&map, &entry),
                );
                let (rc, bits) = match answer {
                    Ok(v) => (
                        0,
                        v.iter()
                            .map(|n| n.to_bits().to_string())
                            .collect::<Vec<_>>(),
                    ),
                    Err(e) => (1 + e as u32, vec![]),
                };
                out.push(serde_json::json!([6, flags, values, bits, rc]));
            }
        }
    }
}

#[cfg(test)]
pub(super) fn probe_refusals(out: &mut Vec<serde_json::Value>) {
    let mut base = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    base.code = vec![6, 0, 0, 0, 0, 40].into();
    let plan = Plan::new(&base);
    let code = Code { offset: 0, len: 6 };
    for refusal in [
        Refusal::Writer,
        Refusal::Arms,
        Refusal::Delivery,
        Refusal::Persisted,
        Refusal::Instance,
        Refusal::Initializer,
        Refusal::Limit,
    ] {
        let stops = Stops(Rc::new(BTreeMap::from([(SlotsId(0), Err(refusal))])));
        for continuous in [false, true] {
            let result = stops.for_binding(&plan, code, continuous);
            let target = result.err().unwrap_or_default();
            out.push(serde_json::json!([
                8,
                1 + refusal as u32,
                continuous,
                target,
                target.len()
            ]));
        }
    }
}

#[cfg(test)]
pub(super) fn probe_print(out: &mut Vec<serde_json::Value>) {
    let src="component App\n  state x = 1\n  action pressIt\n    x = x + 1\n  view\n    button press=pressIt\n      text `${x}`\n";
    let mut compiled = contract::compile(src).unwrap();
    let offset = compiled.code.len() as u32;
    let mut bytes = compiled.code.to_vec();
    bytes.extend([6, 0, 0, 0, 0, 40]);
    compiled.code = bytes.into();
    let plan = Plan::new(&compiled);
    let code = Code { offset, len: 6 };
    let scope = Scope::default();
    let slot = crate::expr::lower(&plan, code, &scope).unwrap();
    for stops in [
        vec![0.],
        vec![-0., 0., 3.5, -9.],
        vec![f64::MIN_POSITIVE, f64::MAX, 1.],
        (0..16).map(|i| i as f64 / 10.).collect(),
    ] {
        for fail in 0..=stops.len() {
            let mut calls = vec![];
            let mut css = String::new();
            let mut ends = vec![];
            let answer = print(&plan, code, &scope, &stops, &mut |value| {
                let Value::Number(n) = value else {
                    unreachable!()
                };
                let index = stops
                    .iter()
                    .position(|s| s.to_bits() == n.to_bits())
                    .unwrap();
                calls.push(index);
                if calls.len() > fail {
                    return Err("mapping refused".into());
                }
                let value = format!("css{index}π");
                css += &value;
                ends.push(css.len());
                Ok(value)
            });
            let bits = stops
                .iter()
                .map(|n| n.to_bits().to_string())
                .collect::<Vec<_>>();
            out.push(serde_json::json!([
                10,
                stops.len(),
                calls,
                [slot, bits, css, ends],
                answer
            ]));
        }
    }
}
