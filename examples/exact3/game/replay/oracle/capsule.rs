fn view_vectors() {
    use exact_game_data::Writer;
    for sim in [
        still(),
        Sim::new::<example_game::Legacy>(1, 9, Identity::default()).unwrap(),
    ] {
        let info = Sim::inspect(&sim.save()).unwrap();
        let d = info.description;
        let mut w = Writer::new();
        let mut args = Writer::new();
        d.arguments.encode(&mut args);
        w.bytes(args.as_bytes());
        for entries in [&d.columns, &d.resources] {
            let mut data = Writer::new();
            for (id, shape) in entries {
                data.u64(*id);
                shape.encode(&mut data);
            }
            w.len(entries.len());
            w.bytes(data.as_bytes());
        }
        w.len(d.content.len());
        for id in &d.content {
            w.u64(*id);
        }
        w.raw(
            &Recorder::start(&sim, 1)
                .unwrap()
                .finish()
                .unwrap()
                .header()
                .schema,
        );
        vector("schema", w.as_bytes());
    }
    for (n, every, change) in [(0, 1, 0), (1, 1, 1), (5, 3, 0), (12, 2, 5), (64, 8, 10)] {
        let c = quiet(n, every, change, 9);
        let encoded = c.encode();
        let cap = Capsule::decode(&encoded).unwrap();
        let mut row = vec![n, every, cap.records().len() as u64];
        for r in cap.records() {
            row.extend([
                r.tick.0,
                r.frames.len() as u64,
                r.hash.is_some() as u64,
                r.emitted.is_some() as u64,
                r.chain,
            ]);
        }
        for i in 0..=n {
            row.push(
                cap.records()
                    .iter()
                    .position(|r| r.tick.0 == i)
                    .map_or(u32::MAX, |t| t as u32) as u64,
            );
        }
        words("lookup", &row);
    }
}
