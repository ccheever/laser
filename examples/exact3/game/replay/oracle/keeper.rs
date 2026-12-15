use exact_game_core::{Identity, Sim, Tick};
#[allow(dead_code)]
#[path = "original.rs"]
mod original;
fn pins() {
    let mut sim = Sim::new::<cases::Still>(1, 9, Identity::default()).unwrap();
    for (start, spacing, cap, end) in [
        (0, 64, 256, 4000),
        (0, 64, 256, 64000),
        (0, 64, 64, 16384),
        (0, 126, 64, 131072),
        (9, 3, 4, 201),
    ] {
        let mut k = original::Keeper::new(Tick(start), sim.checkpoint(), spacing, cap);
        let mut row = vec![start, spacing, cap as u64, end];
        for t in (start + spacing..=end).step_by(spacing as usize) {
            k.offer(Tick(t), || sim.checkpoint());
        }
        row.extend([k.spacing, k.list.len() as u64]);
        row.extend(k.list.iter().map(|p| p.0 .0));
        for t in [0, start, start + 1, end - 1, end, u64::MAX] {
            row.extend([t, k.before(Tick(t)).0 .0]);
        }
        vector(
            "pins",
            &row.into_iter()
                .flat_map(u64::to_le_bytes)
                .collect::<Vec<_>>(),
        );
    }
}
