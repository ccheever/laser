fn cr_rows(p: &Plan) -> Vec<u32> {
    let [defs, parents, uses, frames, captured, slots] = cr_tables(p);
    let mut rows = vec![0; p.component_uses.len()];
    let mut work = vec![0; crate::extent(parents.len(), 2, crate::count32(defs.len()).unwrap()).expect("component table exceeds K capacity") as usize];
    assert!(regions_k::ffi::cr_component_scopes(
        &defs, &parents, &uses, &frames, &captured, &slots, &mut rows, &mut work
    )
    .unwrap());
    rows
}

pub fn component_scopes(p: &Plan) -> Vec<ComponentScope> {
    cr_rows(p)
        .into_iter()
        .map(|tag| ComponentScope {
            captured: tag != 0,
            slot_arm: tag.checked_sub(2).map(exact_plan::ArmsId),
        })
        .collect()
}

pub fn component_fills(
    p: &Plan,
) -> impl Iterator<Item = (&exact_plan::ComponentUsesRow, exact_plan::ArmsId)> {
    let rows = cr_rows(p);
    let mut start = 0;
    core::iter::from_fn(move || {
        let pair = regions_k::ffi::cr_component_fills(&rows, start).unwrap();
        if pair == 0 {
            return None;
        }
        let index = u32::try_from(pair >> 32).unwrap();
        start = index + 1;
        Some((
            &p.component_uses[index as usize],
            exact_plan::ArmsId(u32::try_from(pair & 0xffff_ffff).unwrap() - 2),
        ))
    })
}
