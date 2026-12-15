fn decode_tuple_modes(plan: &Plan, tuple: u32) -> Vec<(String, String)> {
    let domains: Vec<Vec<_>> = plan
        .axes
        .iter()
        .map(|a| plan.str(a.values).split('|').collect())
        .collect();
    let counts: Vec<_> = domains.iter().map(|v| v.len() as u32).collect();
    let mut picks = vec![0; counts.len()];
    assert_eq!(
        snapshot_abi::snapshot::ce_dev_style_snapshot_modes_of_view(tuple, &counts, &mut picks,)
            .unwrap(),
        0
    );
    plan.axes
        .iter()
        .enumerate()
        .map(|(i, a)| {
            (
                plan.str(a.name).to_owned(),
                domains[i][picks[i] as usize].to_owned(),
            )
        })
        .collect()
}
