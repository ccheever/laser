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
    for axis in 0..3 {
        let mut shape = [1.; 3];
        let mut gravity = [0.; 3];
        shape[axis] = f32::NAN;
        gravity[axis] = f32::NAN;
        for e in [
            valid.box_shape(shape),
            valid.gravity(gravity),
            valid.box_shape(shape).gravity(gravity),
        ] {
            add(Named::new("component", e.definition()), 60);
        }
    }
    // Overlapping failures pin the first refusal and its public remedy.
    let mut invalid = valid.life_ticks(0.).jitter(-1.).drag(-1.).picture(1, 0);
    invalid.gravity = [f32::INFINITY; 3];
    for i in (0..=10).rev() {
        let x = f32::NAN;
        match i {
            0 => invalid.rate = x,
            1 => invalid.life = x,
            2 => invalid.jitter = x,
            3 => invalid.speed[1] = x,
            4 => invalid.spread = x,
            5 => invalid.drag = x,
            6 => invalid.size[0] = x,
            7 => invalid.spin = x,
            8 => invalid.stretch = x,
            9 => invalid.shape.extents[1] = x,
            _ => {}
        }
        add(Named::new("order", invalid.definition()), 60);
    }
    add(Named::new("clock first", invalid.definition()), 0);
    for e in [
        valid.life_ticks(0.).jitter(-1.).drag(-1.),
        valid.life(3602).jitter(-1.).drag(-1.),
        valid.life(3601).drag(-1.),
        valid.drag(-1.).picture(0, 0),
        valid.life_ticks(f32::from_bits(1f32.to_bits() - 1)),
        valid.life(1).spread(std::f32::consts::PI),
        valid.spread(f32::from_bits(std::f32::consts::PI.to_bits() + 1)),
        valid.life(3600).jitter(0.001),
        valid.size(-1., 1.),
        valid.size(1., -1.),
        valid.speed(1., 0.),
        valid.picture(u32::MAX, 1),
        valid.picture(1, u32::MAX),
        Effect::burst(16384),
        Effect::burst(16385),
        Effect::burst(16385).speed(1., f32::MAX),
        Effect::rate(0.).picture(0, 0),
        Effect::rate(60. * 256. / 16777216.),
        Effect::rate(f32::from_bits((60f32 * 256. / 16777216.).to_bits() + 1)),
        Effect::rate(512. * 60.).life(1),
        Effect::rate(f32::from_bits((512f32 * 60.).to_bits() + 1)).life(1),
    ] {
        add(Named::new("limits", e.definition()), 60);
    }
    for t in [
        TrailEffect::points(1).picture(2, false),
        TrailEffect::points(2).spacing(f32::from_bits(1)),
        TrailEffect::points(256),
        TrailEffect::points(257),
    ] {
        add(Named::new("trails", t.definition()), 60);
    }
    assert_eq!(nr * 56, data.len());
    std::fs::write("content.bin", data).unwrap();
}
pub fn hash(s: &[u8]) -> u32 {
    s.iter()
        .fold(0x811c9dc5, |h, b| (h ^ *b as u32).wrapping_mul(0x01000193))
}
