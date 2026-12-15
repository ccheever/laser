fn queue_vectors() {
    for players in [
        vec![],
        vec![1],
        vec![0, 0, 1, 1, 0],
        vec![0, 1, 2, 3, 3, 3, 2],
    ] {
        let mut sim = still();
        let mut r = Recorder::start(&sim, 1).unwrap();
        for &id in &players {
            sim.input(InputEvent {
                player: Player(id),
                ..press(0)
            })
            .unwrap();
        }
        sim.step(1);
        r.observe(&sim).unwrap();
        let c = r.finish().unwrap();
        let frames = &c.records()[0].frames;
        let mut row = vec![players.len() as u64, frames.len() as u64];
        row.extend(players.into_iter().map(u64::from));
        for f in frames {
            row.extend([f.ordinal(), f.events().len() as u64]);
        }
        words("queued", &row);
    }
    for poison in [false, true] {
        for other in [false, true] {
            let mut sim = still();
            let mut r = Recorder::start(&sim, 1).unwrap();
            r.detach((!poison).then_some(&sim));
            let before = status(&r.before(&mut sim));
            let alt = still();
            let attach = status(&r.attach(if other { &alt } else { &sim }));
            let after = status(&r.before(&mut sim));
            words("log", &[poison as u64, other as u64, before, attach, after]);
        }
    }
}
