// Run the same malformed saves and competing refusals against both crates.
use exact_game_core::{
    data,
    math::{Pose, Vec3},
    Entity,
};
use exact_game_rigid_source::*;
use exact_game_tiles::{Cell, Layer, SOLID};
use std::panic::{catch_unwind, AssertUnwindSafe};

const OWNER: Entity = Entity {
    index: 3,
    generation: 1,
};
fn binding() -> Binding {
    Binding {
        collider: OWNER,
        root: None,
        on: 1,
        touches: !0,
        friction: 0.5,
        restitution: 0.,
    }
}
fn ample() -> Budget {
    Budget::new(u64::MAX, u64::MAX)
}
fn field() -> Heights {
    Heights::read(Vec3::ZERO, 1., [0; 2], [1; 2], |_| 0.)
}
fn receipt() -> HeightReceipt {
    let mut seen = None;
    RigidHeights {
        heights: &field(),
        binding: binding(),
        motion: SourceMotion::Fixed,
    }
    .revise(&mut seen, &mut ample(), &mut |_| unreachable!())
    .unwrap();
    seen.unwrap()
}
fn panics(expected: &str, f: impl FnOnce()) {
    let error = catch_unwind(AssertUnwindSafe(f)).unwrap_err();
    let msg = error
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| error.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(msg.contains(expected), "{msg}");
}
fn invalid() -> Window {
    Window {
        min: Vec3::ZERO,
        max: Vec3 {
            x: f32::NAN,
            ..Vec3::ZERO
        },
    }
}

#[test]
fn truncated_grid() {
    let mut bytes = data::encode(&receipt());
    bytes[32..36].copy_from_slice(&2i32.to_le_bytes());
    let r: HeightReceipt = data::decode(&bytes).unwrap();
    panics("a receipt holds every sample of its grid", || {
        let _ = r.part(Part::cell([1, 0]), &mut ample());
    });
}
#[test]
fn bad_lines() {
    let mut bytes = data::encode(&receipt());
    for offset in [8, 20] {
        bytes[offset..offset + 4].copy_from_slice(&f32::MAX.to_le_bytes());
    }
    let r: HeightReceipt = data::decode(&bytes).unwrap();
    let msg = "a receipt's grid lines are finite";
    panics(msg, || {
        let _ = r.extent();
    });
    panics(msg, || {
        let _ = r.part(Part::cell([0; 2]), &mut ample());
    });
    panics(msg, || {
        let _ = r.cells(Window {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        });
    });
    assert!(matches!(
        r.cells(invalid()),
        Err(SourceError::Window { .. })
    ));
}
#[test]
fn version_overflow() {
    let mut h = field();
    assert!(h.set([0; 2], 1.));
    let mut bytes = data::encode(&h);
    assert_eq!(bytes.len(), 112);
    bytes[92..100].copy_from_slice(&u64::MAX.to_le_bytes());
    let h: Heights = data::decode(&bytes).unwrap();
    let msg = "attempt to add with overflow";
    panics(msg, || {
        let _ = h.version();
    });
    panics(msg, || {
        let _ = RigidHeights {
            heights: &h,
            binding: binding(),
            motion: SourceMotion::Fixed,
        }
        .revise(&mut None, &mut ample(), &mut |_| unreachable!());
    });
    let mut layer = Layer::default();
    let mut watch = TileWatch::default();
    let mut edits = TileEdits::of(&layer);
    watch.observe(OWNER, &layer, &mut edits).unwrap();
    layer.set(
        [0; 2],
        Cell {
            tile: 1,
            flags: SOLID,
        },
    );
    watch.observe(OWNER, &layer, &mut edits).unwrap();
    let mut bytes = data::encode(&edits);
    bytes[..8].copy_from_slice(&u64::MAX.to_le_bytes());
    let edits: TileEdits = data::decode(&bytes).unwrap();
    panics(msg, || {
        let _ = edits.revision();
    });
}
#[test]
fn overdraw() {
    let r = receipt();
    let mut b = Budget::new(1, 0).seeded(&[Fault::BudgetPerCall]);
    for _ in 0..2 {
        r.part(Part::cell([0; 2]), &mut b).unwrap();
    }
    let mut b = b.seeded(&[]);
    let msg = "attempt to subtract with overflow";
    panics(msg, || {
        let _ = r.part(Part::cell([0; 2]), &mut b);
    });
    panics(msg, || {
        let _ = r.list(&[], &mut b, &mut |_, _| {});
    });
}
#[test]
fn precedence() {
    let bad_motion = SourceMotion::Advance {
        previous: Pose::IDENTITY,
        current: Pose {
            scale: Vec3::ZERO,
            ..Pose::IDENTITY
        },
    };
    assert!(matches!(
        bad_motion.reach(OWNER, invalid()),
        Err(SourceError::Window { .. })
    ));
    let check = |spacing, motion, budget: &mut Budget| {
        let h = Heights::read(Vec3::ZERO, spacing, [0; 2], [1; 2], |_| f32::NAN);
        RigidHeights {
            heights: &h,
            binding: binding(),
            motion,
        }
        .revise(&mut None, budget, &mut |_| unreachable!())
    };
    let fixed = SourceMotion::Fixed;
    let mut none = Budget::new(0, 0);
    assert!(matches!(
        check(-1., bad_motion, &mut none),
        Err(SourceError::Trajectory { .. })
    ));
    assert!(matches!(
        check(-1., fixed, &mut none),
        Err(SourceError::Grid { .. })
    ));
    assert!(matches!(
        check(1., fixed, &mut none),
        Err(SourceError::Capacity {
            charge: Charge::Retained,
            ..
        })
    ));
    assert!(matches!(
        check(1., fixed, &mut Budget::new(0, u64::MAX)),
        Err(SourceError::Capacity {
            charge: Charge::Visits,
            ..
        })
    ));
    assert!(matches!(
        check(1., fixed, &mut ample()),
        Err(SourceError::Unrepresentable { .. })
    ));
    let layer = Layer::default();
    let tiles = RigidTiles {
        layer: &layer,
        edits: &TileEdits::of(&layer),
        watch: &TileWatch::default(),
        binding: binding(),
        motion: fixed,
    };
    assert!(matches!(
        tiles.revise(&mut None, &mut none, &mut |_| unreachable!()),
        Err(SourceError::Provenance { .. })
    ));
    assert!(matches!(
        receipt().planar(),
        Err(SourceError::PlanarSection { .. })
    ));
}

#[test]
fn short_circuit_corner() {
    // Remove the least key from a saved 4 by 4 grid. The first north fold
    // at [1,1] decides whether the second north fold needs [0,0].
    for peak in [0., 1.] {
        let h = Heights::read(Vec3::ZERO, 1., [0; 2], [3; 2], |p| {
            if p == [1; 2] {
                peak
            } else {
                0.
            }
        });
        let mut seen = None;
        RigidHeights {
            heights: &h,
            binding: binding(),
            motion: SourceMotion::Fixed,
        }
        .revise(&mut seen, &mut ample(), &mut |_| unreachable!())
        .unwrap();
        let mut bytes = data::encode(&seen.unwrap());
        assert_eq!(bytes.len(), 68 + 16 * 12);
        assert_eq!(&bytes[68..76], &[0; 8]);
        assert_eq!(&bytes[64..68], &16u32.to_le_bytes());
        bytes[64..68].copy_from_slice(&15u32.to_le_bytes());
        bytes.drain(68..80);
        let r: HeightReceipt = data::decode(&bytes).unwrap();
        let part = || r.part(Part::cell([1; 2]), &mut ample()).unwrap();
        if peak == 0. {
            panics("a receipt holds every sample of its grid", || {
                let _ = part();
            });
        } else {
            assert!(part().is_some());
        }
    }
}

#[test]
fn nan_vertex_bounds() {
    for i in 0..4 {
        let mut heights = [1., 2., 4., 3.];
        heights[i] = f32::NAN;
        let h = Heights::read(Vec3::ZERO, 1., [0; 2], [1; 2], |p| {
            heights[match p {
                [0, 0] => 0,
                [1, 0] => 1,
                [1, 1] => 2,
                _ => 3,
            }]
        });
        let mut b = ample().seeded(&[Fault::NonFiniteLevel]);
        let mut seen = None;
        let source = RigidHeights {
            heights: &h,
            binding: binding(),
            motion: SourceMotion::Fixed,
        };
        assert!(!source
            .revise(&mut seen, &mut b, &mut |_| unreachable!())
            .unwrap());
        let r = seen.unwrap();
        let part = Part::cell([0; 2]);
        let g = r.part(part, &mut b).unwrap().unwrap();
        let bounds = g.bounds();
        let change = Change {
            part,
            old: Some(g.clone()),
            new: Some(g.clone()),
        };
        assert_eq!(change.moved(), Moved::Shape);
        assert_ne!(g, g.clone());
        assert_eq!(
            (bounds.min.y, bounds.max.y),
            [(2., 4.), (1., 4.), (1., 3.), (1., 4.)][i]
        );
        assert_eq!(Some(bounds), r.extent());
    }
}

#[test]
fn decoded_nan_span() {
    let mut h = field();
    let mut bytes = data::encode(&receipt());
    for offset in [56, 60] {
        bytes[offset..offset + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    }
    let mut seen: Option<HeightReceipt> = Some(data::decode(&bytes).unwrap());
    let before = seen.as_ref().unwrap().extent().unwrap();
    assert!(before.min.y.is_nan() && before.max.y.is_nan());
    assert!(h.set([0; 2], 5.));
    let source = RigidHeights {
        heights: &h,
        binding: binding(),
        motion: SourceMotion::Fixed,
    };
    assert!(source.revise(&mut seen, &mut ample(), &mut |_| {}).unwrap());
    let after = seen.unwrap().extent().unwrap();
    assert_eq!((after.min.y, after.max.y), (5., 5.));
}

#[test]
fn disjoint_ranges() {
    let mut layer = Layer::default();
    let ranges: Vec<_> = (0..5000)
        .map(|i| {
            let p = [2 * i, 0];
            layer.set(
                p,
                Cell {
                    tile: 1,
                    flags: SOLID,
                },
            );
            Cells { first: p, last: p }
        })
        .collect();
    let mut watch = TileWatch::default();
    let mut edits = TileEdits::of(&layer);
    watch.observe(OWNER, &layer, &mut edits).unwrap();
    let source = RigidTiles {
        layer: &layer,
        watch: &watch,
        edits: &edits,
        binding: binding(),
        motion: SourceMotion::Fixed,
    };
    let mut seen = None;
    source
        .revise(&mut seen, &mut ample(), &mut |_| unreachable!())
        .unwrap();
    let r = seen.unwrap();
    let mut parts = Vec::with_capacity(ranges.len());
    for size in [ranges.len() / 4, ranges.len() / 2, ranges.len()] {
        let input = &ranges[..size];
        let expected: Vec<_> = input.iter().map(|r| Part::cell(r.first).bits()).collect();
        for _ in 0..5 {
            parts.clear();
            let mut budget = ample();
            let start = std::time::Instant::now();
            r.list(input, &mut budget, &mut |p, _| parts.push(p.bits()))
                .unwrap();
            println!("list_ns {size} {}", start.elapsed().as_nanos());
            assert_eq!(parts, expected);
            assert_eq!(budget.used(Charge::Visits), u64::try_from(size).unwrap());
        }
    }
}
