use crate::{clock, Cmp, StopOn::*, StopReason};
pub fn run() {
    let mut cases = vec![
        Ticks(0),
        Ticks(6001),
        Any(vec![]),
        Ticks(1),
        Ticks(2),
        Ticks(5),
        PausedIs(false),
        PausedIs(true),
        FactChanged("ticks".into()),
        FactChanged("missing".into()),
        Event("ping".into()),
        Event("none".into()),
        Any(vec![Ticks(1), Event("ping".into())]),
        Any(vec![Event("ping".into()), Ticks(1)]),
        Any(vec![Ticks(3), Any(vec![FactChanged("ticks".into())])]),
    ];
    let mut deep = Ticks(1);
    for _ in 0..=MAX_STOP_DEPTH {
        deep = Any(vec![deep]);
        cases.push(deep.clone());
    }
    for cmp in [Cmp::Lt, Cmp::Le, Cmp::Eq, Cmp::Ne, Cmp::Ge, Cmp::Gt] {
        for value in [
            FactValue::Int(-1),
            FactValue::Int(0),
            FactValue::Int(1),
            FactValue::Int(2),
            FactValue::Milli(1),
            FactValue::Bool(true),
        ] {
            cases.push(FactThreshold {
                key: "ticks".into(),
                cmp,
                value,
            });
        }
    }
    for stop in cases {
        let mut s = new_session();
        let mut buf = Vec::new();
        let mut rows = Vec::new();
        clock::nodes(&stop, &mut buf, &mut rows, 0);
        let mut row = Vec::new();
        clock::field(&mut row, &buf);
        let mut sim = new_session();
        let outcome = s.run_until(&stop, 3);
        match outcome {
            Err(e) => {
                row.push(match e {
                    PlaytestError::BudgetExceeded { .. } => 3,
                    PlaytestError::InvalidStopCondition(m) if m.contains("nesting") => 1,
                    PlaytestError::InvalidStopCondition(m) if m.contains("Ticks") => 2,
                    PlaytestError::InvalidStopCondition(m) if m.contains("FactThreshold") => 4,
                    PlaytestError::InvalidStopCondition(_) => 5,
                    _ => panic!("{e}"),
                });
            }
            Ok(out) => {
                row.push(0);
                let tag = match out.stopped_by {
                    StopReason::BudgetReached { .. } => 3,
                    StopReason::Paused => 2,
                    StopReason::Event { .. } => 11,
                    StopReason::CompletedSteps => 10,
                    StopReason::PausedBecame(_) => 12,
                    StopReason::FactChanged { .. } => 13,
                    StopReason::FactThreshold { .. } => 14,
                };
                row.extend([u8::try_from(out.ticks_run).unwrap(), tag]);
                for i in 0..=out.ticks_run {
                    if i > 0 {
                        sim.step(1).unwrap();
                    }
                    let obs = sim.observe(
                        ObserveMask::EVENTS.union(ObserveMask::FACTS),
                        &LookFilter::default(),
                        ViewId(0),
                    );
                    let mut m = OrderedMap::new();
                    for (k, v) in obs.facts.unwrap() {
                        m.insert(k, v);
                    }
                    clock::field(&mut row, &clock::facts(&m));
                    let mut events = vec![];
                    for (_, name) in obs.events.unwrap() {
                        clock::field(&mut events, name.as_bytes());
                        clock::field(&mut events, &[]);
                    }
                    clock::field(&mut row, &events);
                }
            }
        }
        crate::emit("clock", &row);
    }
    for n in [0u64, 1, 511, 512, 513, 540] {
        let mut s = new_session();
        if n > 0 {
            s.step(n).unwrap();
        }
        let obs = s.observe(ObserveMask::EVENTS, &LookFilter::default(), ViewId(0));
        let mut row = n.to_le_bytes().to_vec();
        row.extend(obs.dropped_events.to_le_bytes());
        let events = obs.events.unwrap();
        row.extend((u32::try_from(events.len()).unwrap()).to_le_bytes());
        for (tick, _) in events {
            row.extend((tick.0 as u16).to_le_bytes());
        }
        crate::emit("ring", &row);
    }
}
pub fn directory() {
    use crate::{clock::field, emit};
    for limit in [1usize, 2, 4, 8] {
        let mut s = new_session();
        s.set_max_checkpoints(limit).unwrap();
        let mut row = vec![limit as u8];
        for (i, key) in ["b", "β", "a", "aa", "b", "", "a", "x", "β"].iter().enumerate() {
            s.reset_input(Player(0)).unwrap();
            let id = format!("g{i}");
            s.press_leased(Player(0), "run", Some(&id)).unwrap();
            s.step(1).unwrap();
            field(&mut row, key.as_bytes());
            field(&mut row, id.as_bytes());
            row.extend(s.tick().0.to_le_bytes());
            let saved = s.save_checkpoint(*key);
            row.push(saved.is_ok() as u8);
            let obs = s.observe(ObserveMask::STATE, &LookFilter::default(), ViewId(0));
            row.push(u8::try_from(obs.checkpoints.len()).unwrap());
            for name in obs.checkpoints {
                field(&mut row, name.as_bytes());
            }
        }
        for key in ["β", "missing", "a", "", "b", "aa"] {
            field(&mut row, key.as_bytes());
            match s.restore_checkpoint(key) {
                Ok(t) => {
                    row.push(1);
                    row.extend(t.0.to_le_bytes());
                    field(&mut row, s.active_gesture(Player(0)).unwrap().as_bytes());
                }
                Err(PlaytestError::UnknownCheckpoint(_)) => row.push(0),
                _ => panic!(),
            }
        }
        emit("directory", &row);
    }
}
pub fn schedules() {
    use exact_game_core::InputKind;
    for kind in 0u32..8 {
        for (hold, x) in [
            (0u64, 0f32),
            (1, 1.),
            (6000, f32::INFINITY),
            (6001, f32::NAN),
            (5, -1.),
        ] {
            let mut s = new_session();
            let p = Player(2);
            if kind == 2 || kind == 3 {
                for name in ["z", "a"] {
                    s.press(p, name).unwrap();
                }
                for i in [3, 0] {
                    s.pointer(p, ViewId(i), PointerPhase::Down, 1., 2., [20, 20], 1.)
                        .unwrap();
                }
            }
            s.step(1).unwrap();
            let before: RecordedDrive =
                exact_game_data::decode(&s.export_drive_bytes().unwrap()).unwrap();
            let mut row = kind.to_le_bytes().to_vec();
            row.extend(hold.to_le_bytes());
            row.extend(x.to_le_bytes());
            row.extend(
                u32::try_from(s.observe(ObserveMask::STATE, &LookFilter::default(), ViewId(0))
                    .held_actions
                    .len()).unwrap()
                    .to_le_bytes(),
            );
            let r = match kind {
                0 => s.press(p, "a"),
                1 => s.release(p, "a"),
                2 => s.release_all(p).map(|_| ()),
                3 => s.reset_input(p).map(|_| ()),
                4 => s.tap(p, "a", hold),
                5 => s.axis(p, "a", [x, 1.]),
                6 => s.message(p, "a", vec![42]),
                _ => s.set_args(&TestArgs::default()),
            };
            match r {
                Ok(()) => {
                    row.push(0);
                    let drive: RecordedDrive =
                        exact_game_data::decode(&s.export_drive_bytes().unwrap()).unwrap();
                    for entry in drive.inputs.into_iter().skip(before.inputs.len()) {
                        let e = entry.event;
                        let (tag, index) = match e.kind {
                            InputKind::Pressed(_) => (0u64, 0u64),
                            InputKind::Released(name) => (1, (name == "z") as u64),
                            InputKind::Pointer(ptr) => {
                                assert_eq!(ptr.phase, PointerPhase::Cancel);
                                (3, (ptr.view == 3) as u64)
                            }
                            InputKind::Axis(..) => (5, 0),
                            InputKind::Message(_) => (6, 0),
                            InputKind::Arguments(_) => (7, 0),
                            _ => unreachable!(),
                        };
                        for v in [tag, e.at.0, index, e.player.0 as u64] {
                            row.extend(v.to_le_bytes());
                        }
                    }
                }
                Err(PlaytestError::BudgetExceeded { .. }) => row.push(1),
                Err(PlaytestError::NonFiniteInput(_)) => row.push(2),
                Err(e) => panic!("{e}"),
            }
            crate::emit("schedule", &row);
        }
    }
}
pub fn dispatch() {
    let handlers = include_str!(concat!(env!("PLAYTEST"), "/src/json.rs"));
    let fields = include_str!(concat!(env!("PLAYTEST"), "/src/json/parse.rs"));
    for (domain, (file, start)) in [
        (handlers, "match op {"),
        (handlers, "match kind {"),
        (fields, "match item.as_str(\"mask[]\")? {"),
        (fields, "match s {"),
        (fields, "match req(to, \"cmp\")?.as_str(\"cmp\")? {"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = file.split_once(start).unwrap().1;
        let mut n = 0u8;
        for line in text.lines() {
            if line.len() - line.trim_start().len() != [8, 8, 12, 8, 12][domain] {
                continue;
            }
            let line = line.trim();
            if line.starts_with("other =>") || line.starts_with("_ =>") {
                break;
            }
            if !line.starts_with('"') || !line.contains("\" =>") {
                continue;
            }
            let key = line.split('"').nth(1).unwrap();
            n += 1;
            let mut row = vec![domain as u8, n];
            row.extend(key.as_bytes());
            crate::emit("dispatch", &row);
        }
        assert_eq!(n, [13, 13, 7, 4, 6][domain]);
        crate::emit("dispatch", &[domain as u8, 0, b'_']);
    }
    for mask in [0u32, 1, 2, 4, 8, 16, 32, 64, 127, 128, u32::MAX] {
        let m = ObserveMask(mask);
        let mut s = new_session();
        let obs = s.observe(m, &LookFilter::default(), ViewId(0));
        let mut row = mask.to_le_bytes().to_vec();
        row.push(m.is_destructive() as u8);
        row.push(m.contains(ObserveMask::FACTS) as u8);
        row.extend(m.union(ObserveMask::AUDIO).0.to_le_bytes());
        row.push((obs.facts.is_some() || obs.facts_delta.is_some()) as u8);
        crate::emit("mask", &row);
    }
}
