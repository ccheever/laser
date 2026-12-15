mod claim {
    use exact_game_core::data::{self, Reader, Shape, Writer};
    use exact_game_core::Data;
    include!("original_pause.rs");
    pub fn sample() {
        let shape = Args::shape();
        let mut w = Writer::new();
        shape.encode(&mut w);
        let base = Args {
            count: 12,
            write: 3,
            paused: false,
        };
        let was = data::encode(&base);
        let mut invalid = was.clone();
        *invalid.last_mut().unwrap() = 2;
        for now in [
            was.clone(),
            data::encode(&Args {
                paused: true,
                ..base
            }),
            data::encode(&Args { count: 11, ..base }),
            data::encode(&Args { write: 2, ..base }),
            was[..8].to_vec(),
            [&was[..], &[0]].concat(),
            invalid,
        ] {
            for index in [0, 1, 2, 3] {
                let mut buf = Writer::new();
                buf.u32(index);
                buf.bool(pause_only(&shape, Some(index), &was, &now));
                buf.bytes(w.as_bytes());
                buf.bytes(&was);
                buf.raw(&now);
                super::vector("pause", buf.as_bytes());
            }
        }
    }
}

mod sampled_rules {
    use super::claim::Args;
    use super::{refusal, Error};
    use exact_game_core::{Game, Input, InputEvent, InputKind, Registration, Sim, Tick, World};
    use exact_game_data::{Data, Reader, Shape};
    macro_rules! fault {
        ($v:expr,StaleCursor) => {
            $v.stale
        };
    }
    struct Cursor {
        seen: usize,
        queued: Vec<(Tick, InputEvent)>,
        stale: bool,
    }
    include!("original_rule.rs");
    struct Field;
    impl Game for Field {
        type Args = Args;
        fn registration() -> Registration {
            Registration::new().pause("paused")
        }
        fn setup(_: &mut World, _: &Args) {}
        fn tick(_: &mut World, _: &Input, _: &Args) {}
    }
    pub fn sample() {
        let shape = Args::shape();
        let policy = Policy::claim::<Field>(Some("paused"));
        let Policy::Claim { pause: Some(at) } = policy else {
            panic!()
        };
        let mut labels = exact_game_data::Writer::new();
        let Shape::Record(r) = &shape else { panic!() };
        for f in &r.fields {
            labels.str(f.name);
            labels.bool(f.shape == Shape::Bool);
        }
        let mut w = exact_game_data::Writer::new();
        w.u32(at);
        w.raw(labels.as_bytes());
        super::vector("field", w.as_bytes());
        let args = |n| {
            exact_game_data::encode(&Args {
                count: n,
                write: 3,
                paused: false,
            })
        };
        for note in [true, false] {
            for seed in [true, false] {
                let mut rule = Rule::new(policy, args(1), shape.clone());
                let e = InputEvent {
                    kind: InputKind::Arguments(args(2)),
                    ..super::press(0)
                };
                let err = rule
                    .check(&e, 0, note, seed)
                    .err()
                    .map_or(0, |e| e.0.data.code[1..].parse().unwrap());
                let mut w = exact_game_data::Writer::new();
                w.bool(note);
                w.bool(seed);
                w.u32(err);
                w.u32(at);
                let mut schema = exact_game_data::Writer::new();
                shape.encode(&mut schema);
                w.bytes(schema.as_bytes());
                w.bytes(&args(1));
                w.bytes(&args(2));
                w.raw(&rule.args);
                super::vector("noted", w.as_bytes());
            }
        }
        let mut sim = super::still();
        let _rec = super::Recorder::start(&sim, 1).unwrap();
        sim.input(super::press(0)).unwrap();
        for seen in [0, sim.input_cursor(), 900] {
            for stale in [false, true] {
                let mut cursor = Cursor {
                    seen,
                    queued: vec![],
                    stale,
                };
                let err = cursor
                    .take(&sim)
                    .err()
                    .map_or(0, |e| e.0.data.code[1..].parse().unwrap());
                super::words(
                    "cursor",
                    &[
                        seen as u64,
                        stale as u64,
                        err,
                        cursor.queued.len() as u64,
                        cursor.seen as u64,
                        sim.input_cursor() as u64,
                    ],
                );
            }
        }
    }
}
