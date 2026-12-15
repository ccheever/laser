use super::*;
use rigid::{Accepted, RigidSource};
use std::fmt::Write;
#[test]
fn gather_tile_indices() {
    let owner = Entity {
        index: 5,
        generation: 2,
    };
    let mut layer = tiles::Layer::default();
    layer.set(
        [0, 0],
        tiles::Cell {
            tile: 1,
            flags: tiles::SOLID,
        },
    );
    let mut edits = TileEdits::of(&layer);
    let mut watch = TileWatch::default();
    watch.observe(owner, &layer, &mut edits).unwrap();
    let src = rigid::RigidTiles {
        binding: Binding {
            collider: owner,
            root: None,
            on: 1,
            touches: 1,
            friction: 0.,
            restitution: 0.,
        },
        motion: SourceMotion::Fixed,
        layer: &layer,
        edits: &edits,
        watch: &watch,
    };
    let mut budget = Budget::new(1000, 1 << 20);
    let mut seen = None;
    src.revise(&mut seen, &mut budget, &mut |_| {}).unwrap();
    let g = seen
        .unwrap()
        .part(Part::cell([0, 0]), &mut budget)
        .unwrap()
        .unwrap();
    let vertex = |p| (0..8).find(|&j| g.vertex(0, j) == Some(p)).unwrap();
    let mut text = String::new();
    for side in 0..6 {
        let mut tris = vec![];
        tile(&g, side, &mut tris);
        assert_eq!(tris.len(), 2);
        for (i, t) in tris.iter().enumerate() {
            writeln!(text,"pub fn test_ps_tile_{side}_{i}() -> bool:\n\tfacets fuel\n\tvar d: FixedArray[u32, 18]=fixed_new()\n\tif ps_tile(face: {side}, tri: {i}, edit dst: d.as_mut_slice())!=18: return false").unwrap();
            for j in 0..3 {
                let f = t.features[j + 3];
                let edge = if f.ordinal == PartFeature::FACE {
                    255
                } else {
                    (0..12)
                        .find(|&n| g.feature(0, Feature::Edge(n)).unwrap().ordinal == f.ordinal)
                        .unwrap()
                };
                let mut row = vec![
                    vertex(t.points[j]),
                    edge,
                    t.neighbors[j].map_or(255, vertex),
                ];
                row.extend(t.fans[j].iter().copied().map(vertex));
                for (n, v) in row.into_iter().enumerate() {
                    writeln!(text, "\tif d[{}]!={v}: return false", j * 6 + n).unwrap();
                }
            }
            writeln!(text, "\treturn true").unwrap();
        }
    }
    std::fs::write(std::env::var_os("PS_GEOM").unwrap(), text).unwrap();
}

mod wire {
    include!("wire.rs");
    pub fn project(m: Motion, planar: bool) -> ([u32; 22], [u32; 22]) {
        (
            motion(m, planar),
            motion(crate::windows::section(m, planar), planar),
        )
    }
}
#[test]
fn gather_saved_and_projection() {
    use exact_game_core::math::Pose;
    let mut text = String::new();
    let mut p = Pose::IDENTITY;
    p.translation.z = -12.;
    let mut q = p;
    q.translation.z = 7.;
    q.translation.x = 3.;
    for (i, motion) in [
        SourceMotion::Fixed,
        SourceMotion::Advance {
            previous: p,
            current: q,
        },
        SourceMotion::Jump {
            previous: Some(p),
            current: q,
        },
        SourceMotion::Jump {
            previous: None,
            current: q,
        },
    ]
    .into_iter()
    .enumerate()
    {
        for planar in [false, true] {
            let (a, b) = wire::project(motion, planar);
            writeln!(text,"pub fn test_ps_project_{i}_{planar}() -> bool:\n\tvar a: FixedArray[u32, 22]=fixed_new()\n\tvar dst: FixedArray[u32, 22]=fixed_new()").unwrap();
            for (j, v) in a.into_iter().enumerate() {
                if v != 0 {
                    writeln!(text, "\ta[{j}]={v}").unwrap();
                }
            }
            writeln!(
                text,
                "\tif ps_project(a: a.as_slice(), edit dst: dst.as_mut_slice())!=22: return false"
            )
            .unwrap();
            for (j, v) in b.into_iter().enumerate() {
                writeln!(text, "\tif dst[{j}]!={v}: return false").unwrap();
            }
            writeln!(text, "\treturn true").unwrap();
        }
    }
    let make = |index| {
        let owner = Entity {
            index,
            generation: 2,
        };
        let binding = Binding {
            collider: owner,
            root: None,
            on: 1,
            touches: 1,
            friction: 0.,
            restitution: 0.,
        };
        let heights = Heights::read(
            exact_game_core::math::Vec3::ZERO,
            1.,
            [0, 0],
            [1, 1],
            |_| 0.,
        );
        let src = rigid::RigidHeights {
            binding,
            motion: SourceMotion::Fixed,
            heights: &heights,
        };
        let input = Input::HeightSource(&src);
        let budget = || Budget::new(1000, 1 << 20);
        let (receipt, _) =
            Receipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {}).unwrap();
        (
            Kept {
                receipt,
                binding: binding.into(),
                motion: SourceMotion::Fixed,
                slots: Slots::default(),
            },
            rigid::TileReceipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {})
                .is_ok(),
            rigid::HeightReceipt::revise_input(&input, owner, None, &mut budget(), &mut |_| {})
                .is_ok(),
            Receipt::revise_input(
                &input,
                Entity {
                    index: index + 1,
                    generation: 2,
                },
                None,
                &mut budget(),
                &mut |_| {},
            )
            .is_ok(),
        )
    };
    let (first, tile, height, wrong) = make(5);
    writeln!(text,"pub fn test_ps_rust_route() -> bool:\n\tif (ps_kind(store: 1, input: 1, prior: 0)!=0)!={tile}: return false\n\tif (ps_kind(store: 2, input: 1, prior: 0)!=0)!={height}: return false\n\treturn ps_provenance(owner: 6, seen: 5, present: true)=={wrong}").unwrap();
    for (i, (owner, seen)) in [(4, 4), (5, 5), (6, 6), (6, 7)].into_iter().enumerate() {
        let mut row = make(seen).0;
        row.binding.collider.index = owner;
        let store = Obstacles::new(vec![first.clone(), row]);
        let valid = exact_game_data::decode::<Obstacles>(&exact_game_data::encode(&store)).is_ok();
        writeln!(text,"pub fn test_ps_rust_saved_{i}() -> bool:\n\treturn ps_saved(has_previous: true, previous: 5, owner: {owner}, receipt: {seen}, motion_ok: true, slots_ok: true)=={valid}").unwrap();
    }
    std::fs::write(std::env::var_os("PS_SAVED").unwrap(), text).unwrap();
}
