#![allow(dead_code)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use exact_game_core::math::{Pose, Quat, Vec3};
use geometry::{morton, world, Box3, Planes};
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for w in v {
        print!(" {}", w)
    }
    println!()
}
fn bx(Box3 { lo, hi }: Box3) -> [u32; 6] {
    [lo.x, lo.y, lo.z, hi.x, hi.y, hi.z].map(f32::to_bits)
}
fn pose(
    Pose {
        translation: t,
        rotation: q,
        scale: s,
    }: Pose,
) -> [u32; 10] {
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn case(b: Box3, a: Pose, z: Pose, w: f32) {
    let mut v = bx(b).to_vec();
    v.extend(pose(a));
    v.extend(pose(z));
    v.push(w.to_bits());
    let grid = cell::Grid::new(w);
    v.push(grid.key(b, z));
    v.push(grid.radii.replace(0) as u32);
    let f = grid.place(b, (a, z));
    v.extend([
        f.code,
        f.cell.is_some() as u32,
        f.settle as u32,
        grid.radii.get() as u32,
    ]);
    v.extend(f.cell.map_or([0; 11], |c| c.words()));
    for b in [f.bounds, world(b, (a, z))] {
        v.push(b.is_some() as u32);
        v.extend(b.map_or([0; 6], bx))
    }
    row("fit", v);
    if let Some(c) = f.cell {
        let words = c.words();
        let t = |i: usize| f32::from_bits(words[i]);
        let base = Vec3::new(t(0), t(1), t(2));
        for p in [
            a,
            z,
            Pose {
                translation: base,
                ..z
            },
            Pose {
                translation: Vec3::new(t(3), t(1), t(2)),
                ..z
            },
            Pose {
                translation: Vec3::new(t(0), t(4), t(2)),
                ..z
            },
            Pose {
                translation: Vec3::new(t(0), t(1), t(5)),
                ..z
            },
        ] {
            let mut v = words.to_vec();
            v.extend(pose(p));
            v.push(c.contains(&p) as u32);
            row("inside", v)
        }
    }
}
fn clip(m: [f32; 16], b: Box3) {
    let p = Planes::new(&m);
    let mut v = m.map(f32::to_bits).to_vec();
    v.extend(bx(b));
    v.push(p.outside(b) as u32);
    v.extend(p.words());
    row("clip", v)
}
fn main() {
    requests::cases();
    queues();
    let kept = cell::Placement::kept();
    row(
        "kept",
        vec![
            kept.code,
            kept.cell.is_some() as u32
                | ((kept.bounds.is_some() as u32) << 1)
                | ((kept.settle as u32) << 2),
        ],
    );
    for sort in [0, 1, 0x7fffffff, 0x80000000, 0x12345678ffffffff, u64::MAX] {
        for code in [0, 7, 0x7fffffff, 0x80000000] {
            let answer = rekey(
                Row {
                    record: Record { sort },
                },
                code,
            );
            row(
                "rekey",
                vec![
                    sort as u32,
                    (sort >> 32) as u32,
                    code,
                    answer as u32,
                    (answer >> 32) as u32,
                ],
            );
        }
    }
    let origin = Vec3::new(-1024., -256., -1024.);
    let id = Pose::IDENTITY;
    let h = Vec3::new(0.1, 0.2, 0.3);
    let key = |p: Vec3, r: f32| {
        row(
            "morton",
            vec![
                p.x.to_bits(),
                p.y.to_bits(),
                p.z.to_bits(),
                r.to_bits(),
                morton(p, r, 1.),
            ],
        )
    };
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for i in 0..12 {
            key(origin + axis * (1 << i) as f32, 0.)
        }
        for f in [-1., 0., 1., 255., 256., 1024., f32::INFINITY, f32::NAN] {
            key(origin + axis * f, 0.5);
            key(axis * f, 0.);
        }
    }
    key(Vec3::ZERO, 0.51);
    for c in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::ONE, Vec3::ZERO] {
        let b = Box3 {
            lo: c - h,
            hi: c + h,
        };
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let p = Pose {
                rotation: Quat::from_axis_angle(axis, 3.1),
                translation: Vec3::new(-0.4, 1.2, 3.),
                ..id
            };
            case(b, id, p, 16.);
            case(b, p, p, 16.);
            case(b, p, id, 16.);
        }
        for s in [
            Vec3::new(-1., 3., 2.),
            Vec3::new(-1., -2., 3.),
            Vec3::splat(40.),
            Vec3::splat(f32::NAN),
        ] {
            let p = Pose { scale: s, ..id };
            for w in [1., 16.] {
                case(b, id, p, w);
                case(b, p, id, w)
            }
        }
        for i in 0..4 {
            let mut p = id;
            let q = &mut p.rotation;
            *([&mut q.x, &mut q.y, &mut q.z, &mut q.w][i]) = f32::INFINITY;
            case(b, p, id, 16.);
            case(b, id, p, 16.);
        }
    }
    let unit = Box3 { lo: -h, hi: h };
    case(Box3 { lo: h, hi: h }, id, id, 16.);
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        case(
            unit,
            id,
            Pose {
                scale: Vec3::ONE - axis,
                ..id
            },
            16.,
        );
        case(
            unit,
            id,
            Pose {
                translation: axis,
                ..id
            },
            16.,
        );
    }
    let mut seed = 78125_u32;
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 9) as f32 - 4194304.) / 131072.
    };
    for _ in 0..64 {
        let p = Pose {
            translation: Vec3::new(sample(), sample(), sample()),
            rotation: Quat::from_axis_angle(Vec3::Z, sample()),
            scale: Vec3::new(sample() / 8., sample() / 16., sample() / 32.),
        };
        let c = Vec3::new(sample(), sample(), sample()) * 0.25;
        case(
            Box3 {
                lo: c - h,
                hi: c + h,
            },
            id,
            p,
            16.,
        );
    }
    for t in [-8192., 1024., f32::NAN, f32::MAX, 0., 1.] {
        let p = Pose {
            translation: Vec3::splat(t),
            ..id
        };
        case(unit, id, p, 1.);
        case(unit, p, p, 1.);
    }
    case(Box3 { lo: h, hi: -h }, id, id, 1.);
    let m = [
        1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    bands(m);
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for x in [-5., -1., 0., 1., 5., f32::MAX] {
            let p = axis * x;
            clip(
                m,
                Box3 {
                    lo: p - h,
                    hi: p + h,
                },
            );
        }
    }
    // The conservative error must include the opposite corner too.
    for (lo, hi) in [(1.1, 1e7), (-1e7, -1.1)] {
        clip(
            m,
            Box3 {
                lo: Vec3::X * lo,
                hi: Vec3::X * hi,
            },
        );
    }
    let mut sub = m;
    sub[10] = f32::from_bits(1 << 22);
    sub[14] = f32::MIN_POSITIVE * 2.;
    clip(
        sub,
        Box3 {
            lo: Vec3::Z * (-64.),
            hi: Vec3::Z * (-32.),
        },
    );
    for e in [-30, -23, -16] {
        let mut n = m;
        n[10] = 2f32.powi(e);
        n[14] = 1. + 65536. * n[10];
        for d in [-0.5, 0., 0.5] {
            let p = Vec3::Z * (-65536. + d);
            clip(n, Box3 { lo: p, hi: p });
        }
    }
    for i in 0..16 {
        let mut n = m;
        n[i] = f32::from_bits(1);
        clip(n, unit);
    }
    let mut n = m;
    n[0] = 0.96934766;
    n[12] = -969346.6;
    let p = Vec3::new(1_000_000., 0., 0.5);
    clip(n, Box3 { lo: p, hi: p });
    for x in [
        unit,
        Box3 {
            lo: Vec3::new(2., -1., 3.),
            hi: Vec3::splat(5.),
        },
    ] {
        for y in [
            unit,
            Box3 {
                lo: Vec3::splat(-5.),
                hi: Vec3::new(-4., 6., 3.),
            },
        ] {
            let mut v = bx(x).to_vec();
            v.extend(bx(y));
            let mut u = x;
            u.union(y);
            v.extend(bx(u));
            row("union", v)
        }
    }
}

fn queues() {
    for now in [0, 1] {
        for mask in 0..=255 {
            let mut table = Spatial::default();
            let mut words = vec![now as u32];
            for i in 0..4 {
                let queued = mask & (1 << i) != 0;
                let due = mask & (16 << i) != 0;
                let mut settle = [true, true];
                settle[now] = due;
                table.pending.push(Pending { queued: false, settle });
                if queued {
                    table.queue(i);
                    table.queue(i);
                }
                if due {
                    table.settle[now].insert(0, i);
                }
                words.push((queued as u32) | (settle[0] as u32) << 1 | (settle[1] as u32) << 2);
            }
            table.settled(now);
            for p in table.pending {
                words.push((p.queued as u32) | (p.settle[0] as u32) << 1 | (p.settle[1] as u32) << 2);
            }
            words.push(table.changed.len() as u32);
            words.extend(table.changed);
            row("settle", words);
        }
    }
}

fn bands(m: [f32; 16]) {
    let planes = Planes::new(&m);
    let mut seed = 30403u32;
    for n in [1,2,3,4,5,7,8,13,16,31,32] {
        for kind in 0..4 {
            let mut boxes = Boxes::default();
            boxes.touch(0, None);
            boxes.touch(0, Some(1));
            assert_eq!(boxes.drain(), [0]);
            assert_eq!(boxes.clean(0), Some(1));
            let mut input = Vec::new();
            let mut entries = Vec::new();
            for i in 0..n {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let (key, point) = match kind {
                    0 => (i, i%2),
                    1 => (i/3, u32::from(i%4!=0)),
                    2 => (i/2, (seed>>16)%3),
                    _ => (0, 1),
                };
                input.extend([key, point]);
                entries.push(Entry((u64::from(key)<<31,), i));
            }
            boxes.refit(0, &entries, |i| {
                let value = input[i as usize*2+1];
                let p = Vec3::new(value as f32*4., 0., 0.5);
                (value!=2).then_some(Box3{lo:p,hi:p})
            });
            for i in 0..n {
                let (start, end) = (i, if i%3==0 { n } else { i+1 });
                let mut spans = vec![(start, end)];
                boxes.filter(&mut spans, &planes);
                let [reads, copies, scans] = boxes.filter_work.replace([0;3]);
                assert_eq!(scans, 0);
                let mut v = vec![n,start,end,reads as u32,copies as u32];
                v.extend(&input);
                for (a,b) in spans { v.extend([a,b]); }
                row("bands", v);
            }
        }
    }
}
include!(concat!(env!("OUT_DIR"), "/requests.rs"));
