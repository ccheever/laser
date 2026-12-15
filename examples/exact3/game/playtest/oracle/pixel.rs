include!(concat!(env!("WORK"), "/pixel.rs"));
pub fn run() {
    compare();
    input::run();
    let session =
        PlaytestSession::<CounterGame, _>::new(CounterArgs { start: 5 }, 7, id_v1(), CounterAdapter)
            .unwrap();
    let (mut scene, table) = CounterAdapter
        .build_id_scene(&session.sim().world(), ViewId(0))
        .unwrap();
    let item = &scene.items[0];
    let mut row = vec![];
    for v in &item.vertices {
        for x in v.position.into_iter().chain(v.uv) {
            row.extend(x.to_le_bytes());
        }
    }
    for x in item.mvp.as_flattened() {
        row.extend(x.to_le_bytes());
    }
    for i in &item.indices {
        row.extend(i.to_le_bytes());
    }
    for y in 0..=scene.height {
        for x in 0..=scene.width {
            match session.pick_pixel(x, y, ViewId(0)) {
                Ok(r) => row.push(r.id.unwrap_or_default() as u8),
                Err(crate::PlaytestError::InputRefused(_)) => row.push(255),
                Err(e) => panic!("{e}"),
            }
        }
    }
    crate::emit("pixel", &row);
    scene.width = 8;
    scene.height = 8;
    for (z, w_scale) in [(0.0, 3e38), (10.0, 3e38), (10.0, 0.)] {
        let item = &mut scene.items[0];
        item.vertices = [[0., 0.9, z], [-0.9, -0.9, 0.], [0.9, -0.9, 0.]]
            .map(|position| IdVertex { position, uv: [0., 0.] }).to_vec();
        item.indices = vec![0, 1, 2];
        item.mvp[2][3] = w_scale;
        let mut row = vec![];
        for v in &item.vertices {
            for x in v.position.into_iter().chain(v.uv) { row.extend(x.to_le_bytes()); }
        }
        for x in item.mvp.as_flattened() { row.extend(x.to_le_bytes()); }
        let buf = exact_game_id_pass::rasterize_geometry_id(&scene).unwrap();
        for y in 0..8 {
            for x in 0..8 {
                row.push(u8::try_from(buf.pick(x, y, &table).unwrap().map_or(0, |h| h.id)).unwrap());
            }
        }
        crate::emit("projection", &row);
    }
}

pub fn compare() {
    use exact_game_core::{Player, Tick};
    use exact_game_replay::{Capsule, Probe, Replay};
    for duration in [1u64, 5, 16] {
        for different in [None, Some(0), Some(duration / 2), Some(duration - 1)] {
            let record = |candidate: bool| {
                let mut s = PlaytestSession::<CounterGame, _>::new(
                    CounterArgs::default(),
                    7,
                    id_v1(),
                    CounterAdapter,
                )
                .unwrap();
                for t in 0..duration {
                    if different == Some(t) {
                        s.press(Player(0), if candidate { "right" } else { "left" })
                            .unwrap();
                    }
                    s.step(1).unwrap();
                }
                s.export_capsule_bytes().unwrap()
            };
            let left = record(false);
            let right = record(true);
            let s = PlaytestSession::<CounterGame, _>::new(
                CounterArgs::default(),
                7,
                id_v1(),
                CounterAdapter,
            )
            .unwrap();
            let report = s.compare_capsule_bytes(&left, &right).unwrap();
            let mut row = duration.to_le_bytes().to_vec();
            row.extend(report.first_divergence_tick.unwrap_or(u64::MAX).to_le_bytes());
            for bytes in [left, right] {
                let c = Capsule::decode(&bytes).unwrap();
                let mut probe = Replay::open::<CounterGame>(&c, id_v1()).unwrap();
                for i in 0..duration {
                    row.extend(probe.chain(Tick(i)).unwrap().to_le_bytes());
                }
            }
            crate::emit("search", &row);
        }
    }
}

mod input {
    use crate::{clock::field, emit};
    use exact_game_core::{Difference, InputEvent, InputKind, Player, Section, Tick};
    use exact_game_replay::Frame;
    include!(concat!(env!("WORK"), "/difference.rs"));
    include!(concat!(env!("WORK"), "/changed.rs"));
    include!(concat!(env!("WORK"), "/pack.rs"));
    pub fn run() {
        let make = |ordinal, names: &[&str]| Frame::Player {
            tick: Tick(0),
            ordinal,
            player: Player(0),
            events: names
                .iter()
                .map(|n| InputEvent {
                    at: Tick(2),
                    player: Player(0),
                    kind: InputKind::Pressed(n.to_string()),
                })
                .collect(),
        };
        let same = vec![make(1, &["same"])];
        let (a,b) = changed_frames(same.clone(),same.clone(),|x,y| x==y);
        assert!(input_difference(&a, &b).is_none());
        let mut row = vec![];
        field(&mut row, &pack_frames(&same));
        field(&mut row, &pack_frames(&same));
        emit("frames", &row);
        for (a, b) in [
            (vec![make(1, &["x"])], vec![]),
            (vec![], vec![make(2, &["z"])]),
            (vec![make(4, &["x"])], vec![make(2, &["z"])]),
            (vec![make(4, &["x", "z"])], vec![make(2, &["x", "y"])]),
            (vec![make(2, &["x"])], vec![make(4, &["z"])]),
            (vec![make(0, &["x", "y"])], vec![make(0, &["x", "z"])]),
            (vec![make(1, &["x", "y"])], vec![make(1, &["x"])]),
            (vec![make(1, &["x"])], vec![make(1, &["x", "y"])]),
        ] {
            let expected = input_difference(&a, &b).unwrap();
            let mut row = vec![];
            for head in [vec![], vec![make(0, &["same"])]] {
                let mut left = head.clone();
                left.extend(a.clone());
                let mut right = head.clone();
                right.extend(b.clone());
                row.clear();
                field(&mut row, &pack_frames(&left));
                field(&mut row, &pack_frames(&right));
                let (ordinal, index) = expected
                    .strip_prefix("Input frame ")
                    .unwrap()
                    .split_once(", event ")
                    .unwrap();
                row.extend(ordinal.parse::<u64>().unwrap().to_le_bytes());
                row.extend(
                    index
                        .split('.')
                        .next()
                        .unwrap()
                        .parse::<u64>()
                        .unwrap()
                        .to_le_bytes(),
                );
                row.push(u8::try_from(head.len()).unwrap());
                emit("frames", &row);
                if ordinal == "0" {
                    break;
                }
            }
        }
    }
}
