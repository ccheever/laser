#[cfg(test)]
fn largest_unit_costs<'a>(
    attempts: impl Iterator<Item = (&'a str, UnitCost)>,
) -> impl Iterator<Item = (&'a str, UnitCost)> {
    let mut rows = vec![];
    let ranked: Vec<_> = stock_rank(attempts.inspect(|(s, c)| {
        rows.push((
            *s,
            c.total_ms,
            c.prerequisite_steps_ms,
            c.estimated_waiting_ms,
        ));
    }))
    .collect();
    let answer: Vec<_> = ranked
        .iter()
        .map(|(s, c)| {
            (
                rows.iter().position(|r| r.0 == *s).unwrap(),
                c.total_ms,
                c.prerequisite_steps_ms,
                c.estimated_waiting_ms,
            )
        })
        .collect();
    println!("RANK {}", serde_json::to_string(&(rows, answer)).unwrap());
    ranked.into_iter()
}

#[test]
fn cli_boundaries() {
    let mut seed = 87123u64;
    for n in 0..=14 {
        let _ = largest_unit_costs((0..n).map(|i| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let name = ["", "a", "aa", "z", "δ", "a\n"][(seed >> 32) as usize % 6];
            (
                name,
                UnitCost {
                    total_ms: seed % 3,
                    prerequisite_steps_ms: i,
                    estimated_waiting_ms: seed % 71,
                },
            )
        }))
        .count();
    }
}
