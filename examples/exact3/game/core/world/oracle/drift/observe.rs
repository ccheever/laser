
fn body_snapshot(sim: &Sim, tag: u32) {
    use std::io::Write;
    let read = sim.world();
    let mut trace = std::fs::OpenOptions::new().create(true).append(true)
        .open("drift.bin").unwrap();
    let mut words = vec![tag, sim.tick().0 as u32, read.dt().to_bits(), 0];
    for e in bodies(sim) {
        let b = read.get::<Body>(e).unwrap();
        let phase = read.get::<exact_game_drift::Drifter>(e);
        words.extend([e.index, e.generation, phase.is_some() as u32,
            phase.map_or(0, |d| d.phase.to_bits()), b.position.x.to_bits(),
            b.position.y.to_bits(), b.velocity.x.to_bits(), b.velocity.y.to_bits()]);
        words[3] += 1;
    }
    for word in words { trace.write_all(&word.to_le_bytes()).unwrap(); }
}
