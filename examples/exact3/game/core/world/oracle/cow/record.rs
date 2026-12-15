// Appended to a temporary copy of the test with observation calls after
// the original steps and reset. The fixture and crate assertions still run.
fn observe(sim: &Sim, n: u32, rows: u32, held: bool, action: &str) {
    use std::io::Write;
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("cow.txt").unwrap();
    let audit = sim.copy_audit();
    let mut hot = 0xcbf2_9ce4_8422_2325u64;
    for (entity, row) in sim.world().query::<&cow_game::Hot>().iter() {
        hot = (hot ^ u64::from(entity.index)).wrapping_mul(0x100_0000_01b3);
        for word in row.vals {
            hot = (hot ^ u64::from(word.to_bits())).wrapping_mul(0x100_0000_01b3);
        }
    }
    writeln!(trace, "{action} {n} {rows} {} {hot}", held as u8).unwrap();
    for name in ["llp1183_020.Hot", "llp1183_020.Cold", "llp1183_020.Rare", "llp1183_020.Mover"] {
        let c = audit.columns.iter().find(|c| c.name == name).unwrap();
        let mut findings = 0;
        for f in &audit.findings {
            match f {
                CopyFinding::HighCopyAmplification { component, .. } if *component == name => findings |= 1,
                CopyFinding::SparseColumn { component, .. } if *component == name => findings |= 2,
                _ => {}
            }
        }
        writeln!(trace, "{name} {} {} {} {} {} {} {} {} {} {} {} {findings}", c.row_bytes,
                 c.live_rows, c.allocated_pages, c.page_slots, c.pages_copied, c.bytes_copied,
                 c.rows_written, c.copied_subpages_64, c.occupancy().to_bits(),
                 c.copy_amplification().to_bits(), c.projected_64_row_bytes().unwrap_or(u64::MAX)).unwrap();
    }
}

fn probe<const R: usize>(n: u32, held: bool) {
    let mut sim = Sim::new::<cow_game::G<R>>(n, 1, Identity::default()).unwrap();
    sim.hold_confirmation();
    let before = sim.hash();
    let snapshot = held.then(|| sim.checkpoint());
    sim.reset_counters();
    sim.step(1);
    observe(&sim, n, R as u32, held, "step");
    sim.step(1);
    observe(&sim, n, R as u32, held, "again");
    sim.reset_counters();
    observe(&sim, n, R as u32, held, "reset");
    if let Some(cp) = snapshot {
        sim.restore(&cp).unwrap();
        assert_eq!(sim.hash(), before);
        sim.reset_counters();
        sim.step(1);
        observe(&sim, n, R as u32, held, "restored");
    }
}

#[test]
fn seeded_copy_stats() {
    for n in [0, 7, 8, 63, 64, 65, 512, 513, 519, 520, 1544, 2048, 2049] {
        probe::<64>(n, true);
        probe::<512>(n, true);
    }
    let mut seed = 0x7a35_1b8c_u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        if seed & 2 == 0 { probe::<64>(seed % 4096, seed & 1 == 1); }
        else { probe::<512>(seed % 4096, seed & 1 == 1); }
    }
}
