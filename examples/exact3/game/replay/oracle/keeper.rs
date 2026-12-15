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

// Out-of-order insertion, hit, miss, saturation, multiple release rounds
// and the no-thinning test hook all use genuine core checkpoints.
fn slots() {
    let mut sim = Sim::new::<cases::Still>(1, 9, Identity::default()).unwrap();
    for (spacing, cap, thins, offers) in [
        (1, 3, true, vec![4, 2, 2, 3, 6, 8, 10, 6, 12, 16, 24, 32]),
        (2, 2, false, vec![8, 4, 6, 2, 10, 1, 5, 4]),
        (1 << 63, 2, true, vec![1 << 63, 2, 3, 0]),
        (1, 2, true, vec![64, 128, 192, 256, 256, 384]),
    ] {
        let mut k = original::Keeper::new(Tick(0), sim.checkpoint(), spacing, cap);
        k.thins = thins;
        let mut row = vec![spacing, cap as u64, u64::from(thins), offers.len() as u64];
        for tick in offers {
            let found = k.find(Tick(tick));
            let index = match found {
                Ok(i) => i as u64,
                Err(i) => (1 << 32) + i as u64,
            };
            row.extend([tick, index, u64::from(k.due(Tick(tick)))]);
            if let Err(i) = found {
                k.keep(i, Tick(tick), sim.checkpoint());
            }
            row.extend([k.spacing, k.list.len() as u64]);
            row.extend(k.list.iter().map(|(t, _)| t.0));
        }
        words("slots", &row);
    }
}
