// The same plan loan is supplied to the oracle and to the linked ABI.
pub(super) fn constant_inputs(plan: &Plan, code: Code) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = Vec::new();
    for n in [
        plan.strings.len(),
        plan.slots.len(),
        plan.derives.len(),
        plan.types.len(),
        plan.resources.len(),
        plan.mutations.len(),
    ] {
        bytes.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    for ty in &plan.types {
        bytes.extend(ty.fields.len.to_le_bytes());
    }
    let mut rows = vec![code.offset, code.len, 1];
    for (i, s) in plan.slots.iter().enumerate() {
        rows.extend([s.init.offset, s.init.len, fixed_slot(plan, i as u32) as u32]);
    }
    for d in &plan.derives {
        rows.extend([
            d.body.offset,
            d.body.len,
            if d.owner.is_some() {
                0
            } else {
                1 + d.unsettled as u32
            },
        ]);
    }
    for s in plan.strings.iter() {
        let start = bytes.len();
        bytes.push(2);
        bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        bytes.extend(s.as_bytes());
        rows.extend([
            start.try_into().unwrap(),
            (bytes.len() - start).try_into().unwrap(),
            1,
        ]);
    }
    (bytes, rows)
}
