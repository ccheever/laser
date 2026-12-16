fn catalog_vectors() {
    let keys = [(7u32, 55u64), (3, 0), (7, 98), (0, 55)];
    for tag in [0, 3, 7, 8] {
        for fingerprint in [0, 55, 98, u64::MAX] {
            let mut b = vec![];
            for (t, f) in keys.into_iter().chain([(tag, fingerprint)]) {
                b.extend(t.to_le_bytes());
                b.extend(f.to_le_bytes());
            }
            b.push(keys.iter().position(|r| r.0 == tag).unwrap_or(keys.len()) as u8);
            b.push(
                keys.iter()
                    .position(|r| r.1 == fingerprint)
                    .unwrap_or(keys.len()) as u8,
            );
            vector("catalog", &b);
        }
    }
}

fn charge_vectors() {
    let top = u64::MAX;
    for (a, b) in [
        (0u64, 0u64),
        (17, 55),
        (top, 0),
        (top, 1),
        (top - 7, 0),
        (top - 14, 0),
        (top - 15, 0),
        (top - 30, 17),
    ] {
        for tagged in [false, true] {
            let mut bytes = a.to_le_bytes().to_vec();
            bytes.extend(b.to_le_bytes());
            bytes.push(tagged as u8);
            let total = [a, b].iter().fold(0u64, |total, n| {
                total
                    .saturating_add(if tagged { 7 } else { 0 })
                    .saturating_add(*n)
            });
            bytes.extend(total.to_le_bytes());
            vector("charges", &bytes);
        }
    }
}

fn confirmed_vectors() {
    for first in 0..=6u8 {
        for last in 0..=6u8 {
            let keys: Vec<_> = [1, 3, 5]
                .into_iter()
                .filter(|k| first <= *k && *k <= last)
                .collect();
            let mut bytes = vec![first, last, keys.len() as u8];
            bytes.extend(keys);
            vector("confirmed", &bytes);
        }
    }
}

fn distinct_vectors() {
    for a in 0u8..=2 {
        for b in 0u8..=2 {
            let mut bytes = vec![a, b, 0];
            if a < 2 && b < 2 {
                let mut names = vec![(0u8, 0u8), (1 - a, 1), (2 - a - b, 2)];
                names.dedup_by_key(|n| n.0);
                bytes[2] = names.len() as u8;
                bytes.extend(names.into_iter().map(|n| n.1));
            }
            vector("distinct", &bytes);
        }
    }
}

fn scalar_vectors() {
    use exact_game_core::Identity;
    use exact_game_data::{decode, encode, DecodeError};
    for (a, b) in [(0, 1), (u64::MAX, 0), (0x12345678, 0x456789abcdef)] {
        for tag in [1u8, 4, 5, 20, 23, 24, 25] {
            let data = match tag {
                1 => encode(&Identity {
                    logic: a,
                    content: b,
                }),
                4 => encode(&(a as u32)),
                _ => encode(&a),
            };
            for n in [0, data.len() - 1, data.len(), data.len() + 1] {
                let mut src = data.clone();
                src.resize(n, 0xff);
                let result = match tag {
                    1 => decode::<Identity>(&src).map(|i| (i.logic, i.content)),
                    4 => decode::<u32>(&src).map(|v| (u64::from(v), 0)),
                    _ => decode::<u64>(&src).map(|v| (v, 0)),
                };
                let (code, at, x, y) = match result {
                    Ok((x, y)) => (0, 0, x, y),
                    Err(DecodeError::End { at }) => (1, at, 0, 0),
                    Err(DecodeError::Invalid {
                        at,
                        what: "the end of the value",
                    }) => (2, at, 0, 0),
                    _ => unreachable!(),
                };
                let mut row = vec![tag, code, at as u8];
                row.extend(x.to_le_bytes());
                row.extend(y.to_le_bytes());
                row.extend(src);
                vector("scalar", &row);
            }
        }
    }
}

fn pack_vectors() {
    use exact_game_core::{
        Inbound, InputEvent, InputKind, Player, Pointer, PointerPhase, Ray, Tick,
    };
    use exact_game_data::encode;
    let sample = |kind, a: u64, b: u64, ray: u8| {
        let item = InputEvent {
            at: Tick(77),
            player: Player(9),
            kind,
        };
        let mut bytes = a.to_le_bytes().to_vec();
        bytes.extend(b.to_le_bytes());
        bytes.push(ray);
        bytes.extend(encode(&item));
        vector("pack", &bytes);
    };
    sample(InputKind::Pressed("xy".into()), 0, 0, 0);
    sample(InputKind::Released("xy".into()), 0, 0, 0);
    let edge = [
        0u32, 0x80000000, 0x7f800000, 0xff800000, 0x7f800001, 0xffc00009, 1, 0x807fffff, 0x3f800000,
    ];
    for a in edge {
        for b in edge {
            sample(
                InputKind::Axis("xy".into(), [a, b].map(f32::from_bits)),
                a.into(),
                b.into(),
                0,
            );
        }
    }
    for ray in [0u8, 1] {
        sample(
            InputKind::Pointer(Pointer {
                position: [-11, 12],
                view_size: [13, 14],
                view: 15,
                phase: PointerPhase::Up,
                ray: (ray == 1).then_some(Ray {
                    origin: [-21, 22, 23],
                    direction: [24, 25, -26],
                }),
            }),
            0,
            0,
            ray,
        );
    }
    sample(InputKind::Arguments(vec![255, 1]), 0, 0, 0);
    sample(
        InputKind::Message(Inbound {
            topic: "xy".into(),
            payload: vec![255, 1],
        }),
        0,
        0,
        0,
    );
    sample(
        InputKind::Content {
            resource: 33,
            digest: 55,
        },
        33,
        55,
        0,
    );
}

fn inspection_vectors() {
    let mut sim = still();
    sim.step(2);
    let bytes = sim.save();
    let sample = |src: &[u8]| {
        let mut row = vec![];
        match Sim::inspect(src) {
            Ok(header) => {
                row.push(1);
                row.extend(header.tick.0.to_le_bytes());
                row.extend((header.arguments.len() as u32).to_le_bytes());
                row.extend(header.arguments);
            }
            Err(_) => {
                row.resize(13, 0);
            }
        }
        row.extend(src);
        vector("inspection", &row);
    };
    sample(&bytes);
    for n in [0, 7, 8, 11, 12, 27, 28, 39, 40, bytes.len() - 1] {
        sample(&bytes[..n]);
    }
    let mut wrong = bytes.clone();
    wrong[32] ^= 1;
    sample(&wrong);
    wrong = bytes;
    wrong.push(0);
    sample(&wrong);
}

fn block_vectors() {
    for tag in [None, Some(0u16), Some(511), Some(u16::MAX)] {
        for bytes in [&[][..], b"xy", b"\xff\x00"] {
            let mut w = exact_game_data::Writer::new();
            if let Some(tag) = tag {
                w.u16(tag);
            }
            w.bytes(bytes);
            let mut row = vec![tag.is_some() as u8];
            row.extend(tag.unwrap_or_default().to_le_bytes());
            row.push(bytes.len() as u8);
            row.extend(bytes);
            row.extend(w.as_bytes());
            vector("block", &row);
        }
    }
}

fn line_state_vectors() {
    for (tag, format) in [(3u8, 2u8), (20, 2), (20, 4), (23, 4)] {
        for active in [0, 1] {
            let mut row = vec![tag, format, active];
            let tick = tag == 20 && format == 4;
            row.extend([
                if tick { 7 } else { 9 },
                if tick { 1 } else { active },
                (tag == 3) as u8,
            ]);
            vector("line_state", &row);
        }
    }
}
