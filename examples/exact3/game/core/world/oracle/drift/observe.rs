
fn body_snapshot(sim: &Sim, tag: u32) {
    use std::io::Write;
    let cached = sim.hash();
    let fresh = sim.hash_uncached();
    assert_eq!(cached, fresh);
    writeln!(std::fs::OpenOptions::new().create(true).append(true)
        .open("hashes.txt").unwrap(), "{tag} {cached} {fresh}").unwrap();
    if tag == 7 {
        std::fs::write("narrow.save", sim.save_uncompressed()).unwrap();
        std::fs::write("compact.save", sim.save()).unwrap();
        let mut writer = exact_game_core::data::Writer::new();
        Args { bodies: 150, movers: 2, ..Args::default() }.encode(&mut writer);
        std::fs::write("args.bin", writer.as_bytes()).unwrap();
        writer.clear();
        exact_game_drift::script().encode(&mut writer);
        std::fs::write("script.bin", writer.as_bytes()).unwrap();
    }
    let read = sim.world();
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("drift.bin").unwrap();
    let mut cache = std::fs::OpenOptions::new().create(true).append(true)
        .open("reach.bin").unwrap();
    let mut words = vec![tag, sim.tick().0 as u32, read.dt().to_bits(), 0];
    for e in bodies(sim) {
        let b = read.get::<Body>(e).unwrap();
        let reach = read.require::<exact_game_drift::Reach>(e);
        cache.write_all(&reach.distance.to_bits().to_le_bytes()).unwrap();
        let phase = read.get::<exact_game_drift::Drifter>(e);
        words.extend([e.index, e.generation, phase.is_some() as u32,
            phase.map_or(0, |d| d.phase.to_bits()), b.position.x.to_bits(),
            b.position.y.to_bits(), b.velocity.x.to_bits(), b.velocity.y.to_bits()]);
        words[3] += 1;
    }
    for word in words { trace.write_all(&word.to_le_bytes()).unwrap(); }
}

fn published(sim: &Sim, report: &PresentReport) {
    let looks = sim.looks();
    let mut words = vec![report.added, report.changed, report.removed, report.kept,
        report.scopes_rerun, report.scopes_always, report.outside_changed as u64,
        report.outside_read.is_some() as u64, looks.serial(), looks.reset_serial(),
        looks.len() as u64, looks.breaks().len() as u64];
    for e in looks.breaks() {
        words.extend([e.index as u64, e.generation as u64]);
    }
    let bytes: Vec<_> = words.into_iter().flat_map(u64::to_le_bytes).collect();
    std::fs::write("published.bin", bytes).unwrap();
}
