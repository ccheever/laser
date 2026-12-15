fn codec_rows() {
    use exact_game_data::Writer;
    for (ticks, hash, step, crash) in [
        (0, 1, 0, false),
        (1, 1, 0, false),
        (5, 2, 2, false),
        (8, 2, 2, true),
    ] {
        let mut sim = still();
        let mut recorder = Recorder::start(&sim, hash).unwrap();
        recorder.checkpoints_every(step);
        for i in 0..ticks {
            if i % 2 == 0 {
                sim.input(press(i)).unwrap();
            }
            sim.step(1);
            recorder.observe(&sim).unwrap();
        }
        let capsule = if crash {
            sim.input(press(ticks)).unwrap();
            recorder.before(&mut sim).unwrap();
            recorder.crashed().unwrap()
        } else {
            recorder.finish().unwrap()
        };
        let bytes = capsule.encode();
        let mut r = exact_game_data::Reader::new(&bytes[8..]);
        let mut fields = vec![];
        let mut count = 0;
        while !r.is_empty() {
            let tag = r.u16().unwrap();
            let required = r.bool().unwrap();
            r.bytes().unwrap();
            if tag == 30 {
                count += 1;
            }
            if tag != 255 {
                fields.extend([tag as u64, required as u64]);
            }
        }
        let mut row = vec![
            capsule.records().len() as u64,
            count,
            capsule.crashed() as u64,
            capsule.pending().len() as u64,
        ];
        for record in capsule.records() {
            row.extend([
                record.frames.len() as u64,
                record.hash.is_some() as u64,
                record.emitted.is_some() as u64,
            ]);
        }
        row.extend(fields);
        words("emit", &row);
    }
    let mut sim = still();
    let mut saves = vec![];
    let mut recorder = Recorder::start(&sim, 2).unwrap();
    for _ in 0..8 {
        sim.step(1);
        recorder.observe(&sim).unwrap();
        saves.push(sim.save());
    }
    let bytes = recorder.finish().unwrap().encode();
    for order in [
        vec![],
        vec![0],
        vec![7, 3, 2, 4, 5, 6, 1, 0],
        vec![4, 0, 6, 2, 5],
        vec![4, 4],
        vec![7, 6, 1, 7, 0],
    ] {
        let mut w = Writer::new();
        w.raw(&bytes[..bytes.len() - 15]);
        for i in &order {
            w.u16(30);
            w.bool(false);
            w.bytes(&saves[*i]);
        }
        let h = digest(w.as_bytes());
        w.u16(255);
        w.bool(true);
        w.u32(8);
        w.u64(h);
        let result = Capsule::decode(w.as_bytes());
        let mut row = vec![status(&result), order.len() as u64];
        row.extend(order.iter().map(|i| *i as u64 + 1));
        words("checkpoint", &row);
    }
}
