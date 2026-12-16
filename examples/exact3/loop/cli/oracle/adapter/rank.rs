fn largest_unit_costs<'a>(
    attempts: impl Iterator<Item = (&'a str, UnitCost)>,
) -> impl Iterator<Item = (&'a str, UnitCost)> {
    let mut names = Vec::new();
    let mut text = Vec::new();
    let mut rows = Vec::new();
    for (name, c) in attempts {
        names.push(name);
        let span = (u64::from(u32::try_from(text.len()).unwrap()) << 32)
            | u64::from(u32::try_from(name.len()).unwrap());
        text.extend(name.as_bytes());
        rows.extend([
            span,
            c.total_ms,
            c.prerequisite_steps_ms,
            c.estimated_waiting_ms,
        ]);
    }
    let n = names.len();
    let mut dst = [0; 12];
    let count = k::lo_cli_rank(
        &text,
        &rows,
        cfg!(cli_checked),
        &mut vec![0; n * 2],
        &mut vec![0; n * 3],
        &mut dst,
    )
    .unwrap();
    assert!(count <= 3, "rank refused or overflowed");
    (0..count as usize).map(move |i| {
        let j = i * 4;
        (
            names[dst[j] as usize],
            UnitCost {
                total_ms: dst[j + 1],
                prerequisite_steps_ms: dst[j + 2],
                estimated_waiting_ms: dst[j + 3],
            },
        )
    })
}
