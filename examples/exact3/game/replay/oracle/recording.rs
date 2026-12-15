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

fn confirm_vectors() {
    for n in [0, 1, 4] {
        let mut r = Rollback::recording(still(), 8, 1).unwrap();
        for _ in 0..n {
            r.advance([]).unwrap();
        }
        let mut end = 0;
        for tick in [0, 0, 2, 3, 4] {
            let result = r.confirm(Tick(tick));
            let least = (0..=n).find(|i| r.checkpoint(Tick(*i)).is_some()).unwrap();
            words("confirm", &[n, end, tick, status(&result), least]);
            if result.is_ok() {
                end = least;
            }
        }
    }
}

mod contracts {
    use super::{cause, refusal, Error};
    use exact_game_core::data::{refusal::Argument, variant_id, Data, Field, Shape, Writer};
    include!("original_same.rs");
    pub fn sample() {
        let base = exact_game_core::InputEvent::shape();
        let mut old = base.clone();
        mutate(&mut old, false);
        let mut reordered = base.clone();
        mutate(&mut reordered, true);
        for (a, b) in [
            (&base, &base),
            (&old, &base),
            (&base, &old),
            (&reordered, &base),
            (&base, &reordered),
        ] {
            let at = match b {
                Shape::Record(r) => (r.id, r.name),
                _ => (0, ""),
            };
            let (code, id) = match same(a, b, at) {
                Ok(_) => (0, 0),
                Err(e) => {
                    let Argument::Unsigned(id) = e.0.data.arguments[0] else {
                        panic!()
                    };
                    (e.0.data.code[1..].parse().unwrap(), id)
                }
            };
            let mut w = Writer::new();
            let mut saved = Writer::new();
            a.encode(&mut saved);
            w.u32(code);
            w.u64(id);
            w.bytes(saved.as_bytes());
            b.encode(&mut w);
            super::vector("shape", w.as_bytes());
        }
    }
}
