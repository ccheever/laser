// Child of stops in the probe copy. Record the input facts and call the
// original proof with an independent source cache.
#[cfg(test)]
pub(super) fn probe_proofs(out: &mut Vec<serde_json::Value>) {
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
    for source in cases {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("app.contract");
        std::fs::write(&entry, source).unwrap();
        let (compiled, map) = contract::compile_path_mapped_with_omissions(&entry, false).unwrap();
        let plan = Plan::new(&compiled);
        let mut stores = Vec::new();
        for (i, action) in plan.actions.iter().enumerate() {
            for op in instructions(plan.code(action.body)).map(Result::unwrap) {
                if op.op == Opcode::StoreSlot && op.args[0] == 0 {
                    stores.push(((i as u64) << 32) | op.pc as u64);
                }
            }
        }
        let slot = plan.slot(SlotsId(0));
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
