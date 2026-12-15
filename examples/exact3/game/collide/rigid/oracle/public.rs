use exact_game_core::{math::Vec3, Entity};
use exact_game_rigid_source::{
    Accepted, Binding, Budget, Charge, Heights, RigidHeights, RigidSource, RigidTiles, SourceError,
    SourceMotion, TileEdits, TileWatch, Window,
};
use exact_game_tiles::{Cell, Layer};

fn outcome(error: SourceError) -> Vec<u64> {
    match error {
        SourceError::Window { .. } => vec![1],
        SourceError::Grid { .. } => vec![2],
        SourceError::Capacity {
            charge,
            needed,
            available,
            ..
        } => vec![3, needed, available, charge as u64],
        SourceError::Unrepresentable { part, .. } => vec![4, part.bits()],
        SourceError::Provenance { .. } => vec![5],
        SourceError::Trajectory { .. } => vec![6],
        SourceError::PlanarSection { .. } => vec![7],
    }
}
fn public() {
    let owner = Entity {
        index: 3,
        generation: 1,
    };
    let binding = Binding {
        collider: owner,
        root: None,
        on: 1,
        touches: !0,
        friction: 0.5,
        restitution: 0.,
    };
    let ample = || Budget::new(1 << 40, 1 << 40);
    let motion = SourceMotion::Fixed;
    for (on, touches) in [(0, 0), (1, 1), (4, 0), (0, 1), (1 << 31, 1)] {
        vector(
            7,
            &[
                binding.on.into(),
                binding.touches.into(),
                on.into(),
                touches.into(),
            ],
            &[binding.meets(on, touches).into()],
        );
    }
    for (origin, spacing, min, max) in [
        (Vec3::ZERO, 1., [0, 0], [2, 2]),
        (Vec3::ZERO, 1., [0, 0], [0, 2]),
        (Vec3::ZERO, -0., [0, 0], [1, 1]),
        (Vec3::ZERO, -1., [0, 0], [2, 2]),
        (Vec3::ZERO, 1., [1, 0], [0, 1]),
        (Vec3::ZERO, f32::INFINITY, [0; 2], [1; 2]),
        (Vec3::new(0., f32::NAN, 0.), 1., [0; 2], [1; 2]),
        (Vec3::new(1073741824., 0., 0.), 1. / 1024., [0; 2], [3, 1]),
        (Vec3::ZERO, f32::MAX, [0; 2], [2, 1]),
        (Vec3::new(0., 0., 16777216.), 1., [0; 2], [2, 1]),
        (Vec3::ZERO, 1., [-4, -3], [4, 2]),
    ] {
        let h = Heights::read(origin, spacing, min, max, |_| 0.);
        let source = RigidHeights {
            heights: &h,
            binding,
            motion,
        };
        let grid = [
            f(origin.x),
            f(origin.y),
            f(origin.z),
            f(spacing),
            Part::cell(min).bits(),
            Part::cell(max).bits(),
        ];
        for (v, r) in [
            (0, 0),
            (0, 10000),
            (8, 175),
            (8, 176),
            (9, 176),
            (10000, 10000),
        ] {
            let mut budget = Budget::new(v, r);
            let mut seen = None;
            let result = source.revise(&mut seen, &mut budget, &mut |_| unreachable!());
            let mut data = vec![v, r, 0];
            data.extend(grid);
            let mut ans = vec![budget.used(Charge::Visits), budget.used(Charge::Retained)];
            ans.extend(
                result
                    .map(|known| vec![0, known.into()])
                    .unwrap_or_else(outcome),
            );
            vector(8, &data, &ans);
        }
    }
    let mut layer = Layer::default();
    layer.set([0, 0], Cell { tile: 1, flags: 1 });
    let mut edits = TileEdits::of(&layer);
    let mut watch = TileWatch::default();
    watch.observe(owner, &layer, &mut edits).unwrap();
    let tiles = RigidTiles {
        layer: &layer,
        edits: &edits,
        watch: &watch,
        binding,
        motion,
    };
    let mut seen = None;
    for (v, r) in [(0, 0), (64, 243), (63, 244), (64, 244), (0, 244)] {
        let mut b = Budget::new(v, r);
        let prior = seen.is_some();
        let result = tiles.revise(&mut seen, &mut b, &mut |_| unreachable!());
        let mut ans = vec![b.used(Charge::Visits), b.used(Charge::Retained)];
        ans.extend(
            result
                .map(|known| vec![0, known.into()])
                .unwrap_or_else(outcome),
        );
        vector(8, &[v, r, 1, prior.into()], &ans);
    }
    let tiles = seen.unwrap();
    let h = Heights::read(Vec3::ZERO, 1., [-2, -2], [4, 4], |_| 0.);
    let mut seen = None;
    RigidHeights {
        heights: &h,
        binding,
        motion,
    }
    .revise(&mut seen, &mut ample(), &mut |_| unreachable!())
    .unwrap();
    let heights = seen.unwrap();
    let grid = [
        0,
        0,
        0,
        f(1.),
        Part::cell([-2; 2]).bits(),
        Part::cell([4; 2]).bits(),
    ];
    for (x, y, z, w) in [
        (0., 0., 0., 0.),
        (-1., 1., 1., 2.),
        (1., -1., 0., 0.),
        (1., 2., 1024., 1024.),
        (0., 0., -1025., -1025.),
        (-2., 2., -1024., -1024.),
        (0., 0., 1025., 1025.),
        (-5., 5., -4., 2.),
        (f32::NEG_INFINITY, 0., 0., 0.),
        (0., f32::NAN, 0., 0.),
        (16777214., 16777216., 0., 0.),
    ] {
        let win = Window {
            min: Vec3::new(x, x, z),
            max: Vec3::new(y, y, w),
        };
        for (field, result) in [tiles.cells(win), heights.cells(win)]
            .into_iter()
            .enumerate()
        {
            let mut data = vec![f(x), f(x), f(z), f(y), f(y), f(w)];
            if field != 0 {
                data.extend(grid)
            }
            let ans = result
                .map(|c| vec![0, Part::cell(c.first).bits(), Part::cell(c.last).bits()])
                .unwrap_or_else(outcome);
            vector(9, &data, &ans)
        }
    }
    let ranges = [
        Cells {
            first: [2, 0],
            last: [5, 3],
        },
        Cells {
            first: [0, 2],
            last: [3, 6],
        },
        Cells::EMPTY,
        Cells {
            first: [3, 5],
            last: [3, 9],
        },
        Cells {
            first: [8, 1],
            last: [8, 1],
        },
        Cells {
            first: [2, 0],
            last: [5, 3],
        },
    ];
    // Fill every cell named by the unit-test ranges so callbacks expose
    // every union key, including the parts absent from the sparse tile test.
    let filled = Heights::read(Vec3::ZERO, 1., [0, 0], [9, 10], |_| 0.);
    let mut full = None;
    RigidHeights {
        heights: &filled,
        binding,
        motion,
    }
    .revise(&mut full, &mut ample(), &mut |_| unreachable!())
    .unwrap();
    let mut keys = Vec::new();
    full.unwrap()
        .list(&ranges, &mut ample(), &mut |p, _| keys.push(p.bits()))
        .unwrap();
    let args: Vec<_> = ranges
        .iter()
        .flat_map(|c| [Part::cell(c.first).bits(), Part::cell(c.last).bits()])
        .collect();
    vector(19, &args, &keys);

    let unwatched = TileWatch::default();
    let mut budget = Budget::new(0, 0);
    let r = RigidTiles {
        watch: &unwatched,
        layer: &layer,
        edits: &edits,
        binding,
        motion,
    }
    .revise(&mut None, &mut budget, &mut |_| unreachable!());
    let mut b = vec![budget.used(Charge::Visits), budget.used(Charge::Retained)];
    b.extend(outcome(r.unwrap_err()));
    vector(20, &[layer.chunks() as u64], &b);

    for r in [
        &ranges[..],
        &ranges[..0],
        &[Cells {
            first: [i32::MAX; 2],
            last: [i32::MAX; 2],
        }],
        &[Cells {
            first: [i32::MIN; 2],
            last: [i32::MAX; 2],
        }],
    ] {
        for limit in [0, 63, 100, u64::MAX] {
            let mut b = Budget::new(limit, 0);
            let mut dst = vec![];
            let result = tiles.list(r, &mut b, &mut |p, _| dst.push(p.bits()));
            let mut data = vec![limit];
            data.extend(
                r.iter()
                    .flat_map(|c| [Part::cell(c.first).bits(), Part::cell(c.last).bits()]),
            );
            let mut ans = vec![b.used(Charge::Visits)];
            ans.extend(result.map(|()| vec![0]).unwrap_or_else(outcome));
            ans.extend(dst);
            vector(10, &data, &ans)
        }
    }
}

fn state() {
    use exact_game_core::data;
    let owner = Entity {
        index: u32::MAX,
        generation: 17,
    };
    let id = (u64::from(owner.index) << 32) | u64::from(owner.generation);
    let part = Part::cell([i32::MIN, i32::MAX]);
    for (code, err) in [
        (1, SourceError::Window { owner }),
        (2, SourceError::Grid { owner }),
        (
            3,
            SourceError::Capacity {
                owner,
                charge: Charge::Retained,
                limit: u64::MAX,
                needed: u64::MAX,
                available: 0,
            },
        ),
        (
            3,
            SourceError::Capacity {
                owner,
                charge: Charge::Visits,
                limit: 5,
                needed: 4,
                available: 2,
            },
        ),
        (4, SourceError::Unrepresentable { owner, part }),
        (5, SourceError::Provenance { owner }),
        (6, SourceError::Trajectory { owner }),
        (7, SourceError::PlanarSection { owner }),
    ] {
        let mut a = [code, id, 0, 0, 0, 0];
        match err {
            SourceError::Capacity {
                charge,
                limit,
                needed,
                available,
                ..
            } => a[2..].copy_from_slice(&[charge as u64, limit, needed, available]),
            SourceError::Unrepresentable { part, .. } => a[2] = part.bits(),
            _ => {}
        }
        let message = err.to_string();
        let mut ans = vec![message.len() as u64];
        ans.extend(message.as_bytes().chunks(8).map(|s| {
            let mut w = [0; 8];
            w[..s.len()].copy_from_slice(s);
            u64::from_le_bytes(w)
        }));
        vector(13, &a, &ans);
    }
    let binding = Binding {
        collider: owner,
        root: None,
        on: 1,
        touches: !0,
        friction: 0.5,
        restitution: 0.,
    };
    let motion = SourceMotion::Fixed;
    let ample = || Budget::new(u64::MAX, u64::MAX);
    let stored = |bytes: &[u8], i| u64::from_le_bytes(bytes[i..i + 8].try_into().unwrap());
    let mut h = Heights::read(Vec3::ZERO, 1., [0; 2], [3; 2], |_| 0.);
    let mut receipt = None;
    RigidHeights {
        heights: &h,
        binding,
        motion,
    }
    .revise(&mut receipt, &mut ample(), &mut |_| {})
    .unwrap();
    let mut accepted = f(0.);
    for (p, v) in [
        ([2, 2], -0.),
        ([4, 4], 1.),
        ([1, 1], 2.),
        ([1, 1], 2.),
        ([1, 1], f32::NAN),
        ([1, 1], -2.),
        ([1, 1], 0.),
    ] {
        let snapshot = data::encode(receipt.as_ref().unwrap());
        let previous = data::encode(&h);
        let tally = stored(&previous, 36 + 16 * 12);
        let old = h.height(p).map_or(u64::MAX, f);
        let version = h.version();
        let success = h.set(p, v);
        let bytes = data::encode(&h);
        let mut ans = vec![
            success.into(),
            h.version(),
            stored(&bytes, 36 + 16 * 12),
            h.height(p).map_or(u64::MAX, f),
        ];
        let mut budget = ample();
        let mut changes = vec![];
        let result = RigidHeights {
            heights: &h,
            binding,
            motion,
        }
        .revise(
            &mut receipt,
            &mut budget,
            &mut |c: exact_game_rigid_source::Change| changes.push(c.part.bits()),
        );
        ans.extend([budget.used(Charge::Visits), budget.used(Charge::Retained)]);
        ans.extend(result.map(|_| vec![0]).unwrap_or_else(outcome));
        h.settle(receipt.as_ref().unwrap());
        ans.push(h.pending() as u64);
        vector(
            14,
            &[
                Part::cell(p).bits(),
                old,
                f(v),
                tally,
                version,
                stored(&previous, 36 + 16 * 12 + 8),
                stored(&snapshot, 40),
                stored(&snapshot, 48),
                accepted,
            ],
            &ans,
        );
        if result.is_ok() {
            accepted = f(h.height([1, 1]).unwrap())
        }
    }
    let mut layer = Layer::default();
    let mut watch = TileWatch::default();
    let mut edits = TileEdits::of(&layer);
    watch.observe(owner, &layer, &mut edits).unwrap();
    let mut seen = None;
    RigidTiles {
        layer: &layer,
        edits: &edits,
        watch: &watch,
        binding,
        motion,
    }
    .revise(&mut seen, &mut ample(), &mut |_| {})
    .unwrap();
    let mut block = [0; 9];
    for flags in [1u8, 3, 2, 4, 0, 1, 2, 1, 0] {
        let was = block[4];
        let p = [1, 1];
        let tally = stored(&data::encode(&edits), 8);
        let prior = edits.revision();
        layer.set(p, Cell { tile: 1, flags });
        watch.observe(owner, &layer, &mut edits).unwrap();
        block[4] = flags.into();
        let mut a = vec![was, u64::from(flags), tally, prior];
        a.extend(block);
        let mut ans = vec![stored(&data::encode(&edits), 8), edits.revision()];
        let mut b = ample();
        let mut changes = vec![];
        let r = RigidTiles {
            layer: &layer,
            edits: &edits,
            watch: &watch,
            binding,
            motion,
        }
        .revise(&mut seen, &mut b, &mut |c| changes.push(c.moved() as u64));
        ans.extend([
            b.used(Charge::Visits),
            b.used(Charge::Retained),
            r.unwrap().into(),
            changes.len() as u64,
        ]);
        ans.extend(changes);
        edits.settle(seen.as_ref().unwrap());
        ans.push(edits.pending() as u64);
        vector(15, &a, &ans);
    }
    for x in [
        i32::MIN,
        -16777216,
        -16777215,
        0,
        16777214,
        16777215,
        i32::MAX,
    ] {
        let mut layer = Layer::default();
        layer.set([x, 0], Cell { tile: 1, flags: 1 });
        let mut edits = TileEdits::of(&layer);
        let mut watch = TileWatch::default();
        watch.observe(owner, &layer, &mut edits).unwrap();
        let src = RigidTiles {
            layer: &layer,
            edits: &edits,
            watch: &watch,
            binding,
            motion,
        };
        let r = src.revise(&mut None, &mut ample(), &mut |_| {});
        vector(
            16,
            &[Part::cell([x, 0]).bits()],
            &r.map(|_| vec![0]).unwrap_or_else(outcome),
        );
    }
}

fn poses() {
    use exact_game_core::math::Pose;
    use exact_game_rigid_source::Endpoint;
    let words = |p: Pose| {
        let (v, q, s) = (p.translation, p.rotation, p.scale);
        [v.x, v.y, v.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f)
    };
    let current = Pose {
        translation: Vec3::new(3., 4., 5.),
        ..Pose::IDENTITY
    };
    for (tag, m) in [
        (0, SourceMotion::Fixed),
        (
            1,
            SourceMotion::Advance {
                previous: Pose::IDENTITY,
                current,
            },
        ),
        (
            2,
            SourceMotion::Jump {
                previous: Some(Pose::IDENTITY),
                current,
            },
        ),
        (
            3,
            SourceMotion::Jump {
                previous: None,
                current,
            },
        ),
    ] {
        for (op, at) in [(0, Endpoint::Start), (1, Endpoint::End)] {
            let mut a = vec![op, 0, tag];
            a.extend(words(Pose::IDENTITY));
            a.extend(words(current));
            let mut b = vec![0];
            if let Some(p) = m.placement(at) {
                b[0] = 10;
                b.extend(words(p));
            }
            vector(11, &a, &b);
            let pt = [4., -5., 8.];
            a[0] += 2;
            a.extend(pt.map(f64::to_bits));
            let mut b = vec![0];
            if let Some(p) = m.relative(at, pt) {
                b[0] = 3;
                b.extend(p.map(f64::to_bits));
            }
            vector(11, &a, &b);
        }
    }
}
