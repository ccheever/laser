// Compile the original selection and action loops with an exit at the
// point where they would start asking the source provider for proofs.
#[cfg(test)]
pub(super) fn compare_writers(plan: &Plan, record: Option<&mut Vec<serde_json::Value>>) {
    let (slots, delivered, bindings, actions, writes) = writer_loans(plan);
    let expected = writer_reference(plan);
    let mut dst = vec![0; expected.len()];
    let n = crate::web_k::web_bindings_writers(
        &plan.code, &slots, &delivered, &bindings, &actions, &writes, &mut dst,
    )
    .unwrap();
    assert_eq!(n, expected.len() as i64);
    assert_eq!(dst, expected);
    if let Some(out) = record {
        out.push(serde_json::json!([
            23,
            0,
            &plan.code,
            slots,
            expected,
            [delivered, bindings, actions, writes]
        ]));
    }
}

#[cfg(test)]
pub(super) fn writer_fixture() -> exact_plan::Plan {
    let source = include_str!("../tests/dimensions/sheet-stop.contract")
        .replace("height=sheetPx", "height=sheetPx width=turns");
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("app.contract");
    std::fs::write(&entry, source).unwrap();
    contract::compile_path_mapped_with_omissions(&entry, false)
        .unwrap()
        .0
}

#[cfg(test)]
pub(super) fn writer_case(
    raw: &mut exact_plan::Plan,
    offset: usize,
    x: u64,
    record: Option<&mut Vec<serde_json::Value>>,
) {
    let data = raw.code.to_mut();
    data.truncate(offset);
    let a = &mut raw.actions[0];
    for i in 0..(x % 5) {
        data.push(0);
        data.extend(x.rotate_right(i as u32).to_le_bytes());
        data.extend([34, ((x >> (9 + i)) & 1) as u8, 0, 0, 0]);
    }
    data.push(40);
    a.body = Code {
        offset: offset as u32,
        len: (data.len() - offset) as u32,
    };
    for (i, b) in raw.bindings.iter().enumerate() {
        if super::length(&b) && b.expr.len == 6 {
            let at = b.expr.offset as usize;
            data[at..at + 6].copy_from_slice(&[
                if x & 16 != 0 { 8 } else { 6 },
                ((x >> (i % 16)) & 1) as u8,
                0,
                0,
                0,
                40,
            ]);
        }
    }
    compare_writers(&Plan::new(raw), record);
}

// Feed the real for_binding a sorted proof table, including holes.
#[cfg(test)]
pub(super) fn lookup_case(
    raw: &mut exact_plan::Plan,
    offset: usize,
    x: u64,
    bits: u64,
    record: Option<&mut Vec<serde_json::Value>>,
) {
    let data = raw.code.to_mut();
    data.truncate(offset);
    let slot = (x % 7) as u8;
    data.extend([6, slot, 0, 0, 0, 40]);
    let code = Code {
        offset: offset as u32,
        len: 6,
    };
    let plan = Plan::new(raw);
    let continuous = x & 8 != 0;
    let values = [bits, (-0.0f64).to_bits()];
    let table = [1, 1, 0, 0, 3, 0, 0, 2, 5, 3, 2, 2];
    let stops = Stops(Rc::new(BTreeMap::from([
        (SlotsId(1), Err(Refusal::Writer)),
        (
            SlotsId(3),
            Ok(Rc::<[f64]>::from(values.map(f64::from_bits))),
        ),
        (SlotsId(5), Err(Refusal::Delivery)),
    ])));
    let result = stops.for_binding(&plan, code, continuous);
    let (status, answer) = match result {
        Ok(None) => (0, vec![]),
        Ok(Some(v)) => (v.len() as i32, v.iter().map(|v| v.to_bits()).collect()),
        Err(e) if e == Refusal::Writer.message() => (-1, vec![]),
        Err(e) if e == Refusal::Delivery.message() => (-3, vec![]),
        _ => panic!("unexpected lookup result"),
    };
    let mut dst = [0; 16];
    let n = crate::web_k::web_bindings_stop_lookup(
        plan.code(code),
        continuous,
        &[],
        &table,
        &values,
        &mut dst,
    )
    .unwrap();
    assert_eq!(n, status);
    assert_eq!(&dst[..answer.len()], answer.as_slice());
    if let Some(out) = record {
        out.push(serde_json::json!([
            24,
            continuous as u32,
            plan.code(code),
            table,
            status,
            values.map(|v| v.to_string()),
            answer.iter().map(|v| v.to_string()).collect::<Vec<_>>()
        ]));
    }
}
