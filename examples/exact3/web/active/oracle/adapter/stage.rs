// Expr and Stage stay in lowering. Translate the dependency sets once per
// handler. The K decision controls both the staging and the commit pass.
fn stage_plan(
    handler: &Handler,
    slots: &mut PageSession,
    guards: &[DeriveGuard],
) -> (Vec<String>, Vec<u32>, i64) {
    let (mut ids, mut flags, mut ends, mut reads) = (vec![], vec![], vec![], vec![]);
    for (id, value) in &handler.writes {
        ids.push(*id);
        let mut deps = BTreeSet::new();
        value.slots(&mut deps);
        reads.extend(deps);
        ends.push(narrow(reads.len()));
        flags.push(
            u32::try_from(slots.lookup(0, 3, *id, 0).unwrap()).unwrap()
                | (value.arithmetic() as u32) << 1
                | (value.finite_by_construction() as u32) << 2
                | (matches!(value, Expr::Slot(slot) if slot == id) as u32) << 3,
        );
    }
    let checks: Vec<_> = handler
        .derives
        .iter()
        .map(|&id| {
            let guard = &guards[id];
            (!guard.staging.is_empty()) as u32
                | ((!guard.value.finite_by_construction()) as u32) << 1
        })
        .collect();
    let named = handler.argument.as_ref().is_some_and(|a| a.name.is_some());
    let stages = handler.argument.as_ref().map_or(0, |a| a.staging.len());
    let mut choices = vec![0; ids.len()];
    let bits = k::web_active_stage_plan(
        &ids,
        &flags,
        &ends,
        &reads,
        &checks,
        narrow(handler.temporaries.len()),
        named as u32,
        narrow(stages),
        &mut choices,
    )
    .unwrap();
    assert!(bits >= 0);
    let names = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| k::text(|d| k::web_active_slot_name(id, narrow(i), choices[i], d)))
        .collect();
    (names, choices, bits)
}
