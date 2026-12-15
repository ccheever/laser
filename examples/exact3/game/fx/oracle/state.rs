use super::*;
use content::{hash, status};
use exact_game_core::{
    math::{Pose, Vec3},
    Entity, Owner,
};
use std::fs::write;
fn words(data: &mut Vec<u8>, src: &[u32]) {
    for w in src {
        data.extend(w.to_le_bytes());
    }
}
fn pair(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}
pub fn histories() {
    let mut ring = Ring::with_depth(6, 2);
    let mut trail = TrailPoints::with_depth(TrailEffect::points(3).life(6).spacing(1.), 2);
    let mut data = Vec::new();
    let mut step = |op: u32, t: u64, x: f32, d: u32, broke: bool| {
        let p = Pose {
            translation: Vec3::new(x, 0., 0.),
            ..Pose::IDENTITY
        };
        let (r, s) = if op < 2 {
            if op == 0 {
                ring.sample(Tick(t), Tick(0), p, d, broke)
            } else {
                ring.sample_density(Tick(t), d)
            }
            (
                true,
                trail.sample(Tick(t), if op == 0 { p } else { Pose::IDENTITY }, broke),
            )
        } else {
            let target = (op == 2).then_some(Tick(t));
            (
                ring.restore(target) == Restored::Retained,
                trail.restore(target) == Restored::Retained,
            )
        };
        words(
            &mut data,
            &[op, x.to_bits(), d, broke as u32, r as u32, s as u32],
        );
        for n in [
            t,
            ring.earliest_restore().0,
            trail.earliest_restore().0,
            trail.deadline().map_or(0, |t| t.0),
        ] {
            words(&mut data, &pair(n));
        }
        words(
            &mut data,
            &[
                hash(ring.payload().as_flattened()),
                hash(trail.payload().as_flattened()),
            ],
        );
        for delta in [0, 1, 3, 7] {
            let (place, density) = ring.birth(Tick(t.saturating_sub(delta)), 128, p, d);
            words(&mut data, &[place.translation.x.to_bits(), density]);
        }
    };
    for (op, t, x, d, b) in [
        (0, 1, 1., 65536, false),
        (0, 2, 1., 65536, false),
        (0, 6, 6., 16384, false),
        (2, 4, 0., 0, false),
        (0, 4, 4., 1, false),
        (0, 4, 4., 1, true),
        (0, 5, 4.5, 1, false),
        (0, 10, 9., 0, true),
        (2, 8, 0., 0, false),
        (0, 8, 9., 0, false),
        (2, 7, 0., 0, false),
        (0, 100, 10., 65536, true),
        (3, 0, 0., 0, false),
    ] {
        step(op, t, x, d, b);
    }
    for i in 0..38 {
        step(0, i, 1., 7, false);
    }
    step(0, 1000, 1000., 0, false);
    step(2, 999, 0., 0, false);
    step(0, 999, 1., 7, false);
    step(3, 0, 0., 0, false);
    for t in 0..22 {
        step(1, t, 0., (t as u32 % 4) * 16384, false);
    }
    step(3, 0, 0., 0, false);
    let mut seed = 0x3852c15u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        step(
            0,
            (1u64 << 40) + i,
            (seed % 20) as f32,
            seed % 65537,
            seed % 7 == 0,
        );
    }
    step(0, u64::MAX, 123., 1, false);
    step(2, u64::MAX - 2, 0., 0, false);
    write("history.bin", data).unwrap();
}

pub fn particles() {
    let mut data = vec![];
    let who = Owner::Instance {
        scope: (7, 3),
        key: vec![0, 255, 1].into(),
    };
    let pose = Pose {
        translation: Vec3::new(1., 2., 3.),
        scale: Vec3::new(2., 3., 4.),
        ..Pose::IDENTITY
    };
    let mut case = |e: Effect, g: Generation, dimensions: u32, slot: u32, tick: u64, phase: u8| {
        let table = Table::build(&[Named::new("row", e.definition())], 60, 8).unwrap();
        let c = table.effect(Id(0)).unwrap();
        let p = Particles {
            effect: c,
            look: &g,
            owner: &who,
            pose,
            ring: None,
            dimensions,
        };
        let mut payload = [0u32; 16];
        let result = match p.at(
            slot,
            Time {
                tick: Tick(tick),
                phase,
            },
        ) {
            Ok(None) => 0,
            Err(e) => status(&e),
            Ok(Some(p)) => {
                let t = p.position;
                let v = p.velocity;
                payload = [
                    p.slot,
                    p.birth.0 as u32,
                    (p.birth.0 >> 32) as u32,
                    p.phase.into(),
                    p.generation,
                    t.x.to_bits(),
                    t.y.to_bits(),
                    t.z.to_bits(),
                    v.x.to_bits(),
                    v.y.to_bits(),
                    v.z.to_bits(),
                    p.size.to_bits(),
                    u32::from_le_bytes(p.colour),
                    p.frame,
                    p.spin.to_bits(),
                    p.stretch.to_bits(),
                ];
                1
            }
        };
        words(&mut data, &fields::fields(e));
        words(&mut data, &fields::metadata(c));
        words(&mut data, &fields::generation(&g, Some((4, 32))));
        words(&mut data, &fields::pose(pose));
        words(
            &mut data,
            &[
                dimensions,
                slot,
                tick as u32,
                (tick >> 32) as u32,
                phase as u32,
                result,
            ],
        );
        words(&mut data, &payload);
        let (s, h) = match g.payload(&who, Some((4, 32))) {
            Ok(buf) => (0, hash(&buf)),
            Err(e) => (status(&e), 0),
        };
        words(&mut data, &[s, h, g.seed_word(&who)]);
        words(&mut data, &pair(g.deadline(&table).unwrap().0));
    };
    for shape in 0..4 {
        for curve in [
            Curve::Linear,
            Curve::EaseIn,
            Curve::EaseOut,
            Curve::EaseInOut,
            Curve::Step,
        ] {
            let e = corpus::digest(shape, curve);
            let start = (1u64 << 32) - 5;
            let g = Emit::stream(Id(0))
                .since(Tick(start))
                .phase(128)
                .density(0.75)
                .layer(-3)
                .order_y()
                .now;
            for (dim, elapsed, slot) in [(2, 18, 3), (3, 35, 5), (3, 1 << 40, 2)] {
                case(e, g, dim, slot, start + elapsed, 255);
            }
        }
    }
    let valid = Emit::burst(Id(0))
        .at(Tick(10))
        .seed(0)
        .phase(128)
        .tint([1, 2, 3, 4])
        .now;
    let e = corpus::fixture(24).world().spin(1.).stretch(2.);
    for (d, s, t, p) in [
        (1, 0, 10, 128),
        (4, 0, 18, 0),
        (3, 24, 18, 0),
        (3, 23, 10, 127),
        (3, 23, 10, 128),
        (2, 1, 53, 255),
        (3, 0, 54, 128),
    ] {
        case(e, valid, d, s, t, p);
    }
    for g in [
        Generation {
            burst: false,
            ..valid
        },
        Generation {
            extent: -1.,
            ..valid
        },
        Generation {
            scale: f32::INFINITY,
            ..valid
        },
        Generation {
            density: f32::NAN,
            ..valid
        },
        Generation {
            density: -1.,
            ..valid
        },
        Generation {
            density: 1.1,
            ..valid
        },
        Generation {
            density: 0.,
            ..valid
        },
        Generation {
            since: Tick(u64::MAX),
            ..valid
        },
        Generation {
            until: Some(Tick(10)),
            ..valid
        },
        Generation {
            until: Some(Tick(11)),
            ..valid
        },
    ] {
        case(e, g, 3, 0, 18, 0);
    }
    case(
        Effect::rate(40.).life(36),
        Emit::stream(Id(0)).until(Tick(20)).now,
        3,
        1,
        21,
        0,
    );
    let invalid = Generation {
        density: -1.,
        extent: -1.,
        ..valid
    };
    case(e, invalid, 1, u32::MAX, 0, 0);
    case(e, invalid, 2, u32::MAX, 0, 0);
    write("particle.bin", data).unwrap();
}

pub fn boundary() {
    let mut data = Vec::new();
    for row in [
        Effect::burst(7).sphere(2.).picture(3, 8).definition(),
        Effect::rate(1.).cone(2., 3.).definition(),
        TrailEffect::points(8).definition(),
    ] {
        words(&mut data, &fields::raw(row));
    }
    let emit = Emit::stream(Id(2)).earlier(Emit::burst(Id(8)));
    for g in [emit.now, emit.earlier.unwrap()] {
        words(&mut data, &fields::generation(&g, None));
    }
    let mut trail = Trail::of(Id(5));
    trail.layer = -1;
    trail.key = 7;
    data.extend(trail.payload());
    let mut ring = Ring::new(1);
    ring.sample(Tick(u64::MAX), Tick(0), Pose::IDENTITY, 123, true);
    data.extend(ring.entry(Tick(u64::MAX)).unwrap().payload());
    const FRAMES: &[Frame] = &[Frame::Cell(0); 8];
    let row = Named::new("framed", Effect::burst(1).frames(FRAMES).definition());
    let table = Table::build(&[row, row], 60, 1).unwrap();
    let mut buf = vec![[0u8; 48]; 8];
    table.pack_regions(&mut buf, |_| [1; 48]);
    data.extend(buf[6]);
    words(
        &mut data,
        &[
            (u32::try_from(buf.len()).unwrap() - 8) / 2,
            Build::default().restore_depth.into(),
        ],
    );
    write("boundary.bin", data).unwrap();
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    let mut raw = Vec::new();
    let entity = Owner::Entity(Entity {
        index: 9,
        generation: 0,
    });
    let key = |s: &[u8]| Owner::Instance {
        scope: (0, 1),
        key: s.into(),
    };
    for (i, (owner, part)) in [
        (key(b"x"), 2),
        (entity.clone(), 5),
        (key(b"ax"), 4),
        (key(b"a"), 6),
        (entity, 1),
        (
            Owner::Entity(Entity {
                index: 3,
                generation: 2,
            }),
            8,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b, k) = fields::owner(&owner);
        let slots = i as u32 + 1;
        words(
            &mut raw,
            &[
                (!k.is_empty()) as u32,
                a,
                b,
                u32::try_from(keys.len()).unwrap(),
                u32::try_from(k.len()).unwrap(),
                part,
                slots,
                1,
            ],
        );
        keys.extend_from_slice(k);
        rows.push(Candidate {
            owner,
            part: part as u16,
            slots,
            rings: 1,
        });
    }
    raw.extend(keys);
    for (slots, rings) in [(21, 6), (10, 6), (21, 3), (0, 0)] {
        let mut v = rows.clone();
        let mask = admit(&mut v, slots, rings);
        words(
            &mut raw,
            &[slots, rings, mask.iter().filter(|x| **x).count() as u32],
        );
        for (r, allowed) in v.iter().zip(mask) {
            words(&mut raw, &[r.slots - 1, allowed as u32]);
        }
    }
    write("admission.bin", raw).unwrap();
}
