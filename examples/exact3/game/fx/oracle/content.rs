use super::*;
use fields::*;
pub fn status(r: &Refusal) -> u32 {
    for line in include_str!("../refusals.tsv").lines() {
        let v: Vec<_> = line.split('\t').collect();
        if v[1..] == [r.code, r.field, r.fix] {
            return v[0].parse().unwrap();
        }
    }
    panic!("unknown refusal {r:?}");
}
pub fn cases() {
    // Identical definitions share input bytes across atlas sizes.
    let mut data = Vec::new();
    let mut nr = 0;
    let mut add = |row: Named, hz: u32| {
        let w = raw(row.definition);
        for x in w {
            data.extend(x.to_le_bytes());
        }
        data.extend(hz.to_le_bytes());
        let frames = match row.definition {
            Definition::Framed(_, f) => f,
            _ => &[][..],
        };
        for i in 0..3 {
            let code = match frames.get(i) {
                Some(Frame::Cell(n)) => *n as u32,
                _ => u32::MAX,
            };
            data.extend(code.to_le_bytes());
        }
        for cells in [0, 1, 4, 8] {
            let mut result = [0u32; 5];
            match Table::build(&[row], hz, cells) {
                Ok(table) => {
                    let c = &table.rows()[0].1;
                    result[1] = hash(&c.payload());
                    for (i, x) in c.reach(-8.).iter().enumerate() {
                        result[i + 2] = x.to_bits();
                    }
                }
                Err(e) => {
                    assert_eq!(e.effect, row.name);
                    result[0] = status(&e);
                }
            }
            for w in result {
                data.extend(w.to_le_bytes());
            }
            nr += 1;
        }
    };
    for hz in [30, 60, 120, 144] {
        for row in corpus::definitions(hz) {
            add(row, hz);
        }
    }
    let valid = Effect::burst(1);
    add(
        Named::new("edge", valid.frames(&[Frame::Cell(1)]).definition()),
        60,
    );
    add(Named::new("zero", valid.definition()), 0);
    add(Named::new("empty", valid.frames(&[]).definition()), 60);
    for e in [
        valid.life_ticks(f32::NAN),
        valid.jitter(f32::INFINITY),
        Effect::rate(f32::NAN),
        valid.speed(f32::NEG_INFINITY, 0.),
        valid.spread(f32::NAN),
        valid.size(1., f32::NAN),
        valid.spin(f32::NAN),
        valid.stretch(f32::NAN),
        valid.sphere(f32::NAN),
        valid.gravity([0., f32::NAN, 0.]),
        valid.stretch(-1.),
        valid.spread(-0.1),
        valid.spread(3.2),
        valid.box_shape([1., 1., -1.]),
        valid.life(3600).speed(1., f32::MAX),
        Effect {
            shape: Shape {
                kind: 4,
                extents: [0.; 3],
            },
            ..valid
        },
        Effect::rate(f32::from_bits(1)),
        valid.life(3600).speed(-1., 1.).stretch(2.),
        Effect::rate(3.)
            .life_ticks(3.25)
            .cone(2., 3.)
            .spin(-1.)
            .world(),
    ] {
        add(Named::new("boundary", e.definition()), 60);
    }
    for t in [
        TrailEffect::points(3).spacing(f32::NAN),
        TrailEffect::points(3).spacing(-1.),
    ] {
        add(Named::new("bad", t.definition()), 60);
    }
    assert_eq!(nr * 56, data.len());
    std::fs::write("content.bin", data).unwrap();
}
pub fn hash(s: &[u8]) -> u32 {
    s.iter()
        .fold(0x811c9dc5, |h, b| (h ^ *b as u32).wrapping_mul(0x01000193))
}
