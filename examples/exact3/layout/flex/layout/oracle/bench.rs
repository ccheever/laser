#![allow(dead_code)]
#[path = "ported/alignment.rs"]
mod alignment;
#[path = "ported/geometry.rs"]
mod geometry;
#[path = "ported/resume.rs"]
mod resume;
mod layout {
    pub(crate) use crate::geometry::SourceOrder;
}
mod matched;
mod stock;
use exact_layout::*;
use std::{hint::black_box, time::Instant};
type Case = (SimpleTree, NodeKey, ChildList, ChildList, usize, usize);
macro_rules! bench {
    ($name:ident,$driver:path,$geo:path) => {
        fn $name(cases: &[Case], arena: &FragmentArena) -> u64 {
            use driver::Resuming;
            use $driver as driver;
            use $geo as geo;
            let mut hash = 0u64;
            for _ in 0..40 {
                for (tree, node, old, solved, first, end) in black_box(cases) {
                    let node = *node;
                    let space = ConstraintSpace::default();
                    let ctx = StepContext {
                        prior: None,
                        tree,
                        arena,
                        node,
                        key: None,
                        child: None,
                        child_proof: None,
                        provisional: None,
                        shaping: &[],
                        inline_cache: None,
                    };
                    let c =
                        geo::Container::new(tree.style(node), &space, tree.calc_table()).unwrap();
                    let input = ChildResume {
                        tree,
                        arena,
                        node,
                        children: old.clone_prefix(arena, old.len()),
                        first: *first,
                        end: *end,
                    };
                    let mut frame = driver::Resume::new(input, &space).unwrap();
                    let mut order = geo::SourceOrder::default();
                    while !frame.check(&ctx, &c, &mut order).unwrap() {}
                    while let Some(key) = order.pop_front() {
                        hash = hash.wrapping_mul(13).wrapping_add(key.index as u64);
                    }
                    while !frame.place(&ctx, &c, solved).unwrap() {}
                    let (list, h, b) = Box::new(frame).finish(&ctx, &c).unwrap();
                    hash = hash.wrapping_mul(31).wrapping_add(h.raw() as u64);
                    hash = hash
                        .wrapping_mul(17)
                        .wrapping_add(b.last.unwrap().raw() as u64);
                    for p in list.iter() {
                        hash = hash.wrapping_mul(13).wrapping_add(p.offset.y.raw() as u64);
                    }
                }
            }
            hash
        }
    };
}
bench!(shipping, stock::resume, stock::geometry);
bench!(matched_frame, matched, crate::geometry);
bench!(ported, crate::resume, crate::geometry);

fn main() {
    let mut cases = Vec::new();
    let arena = FragmentArena::default();
    for i in 0..24 {
        let n = [1usize, 4, 32, 65][i % 4];
        let first = if i & 4 != 0 { 0 } else { n / 2 };
        let end = if i & 8 != 0 { n } else { first + 1 };
        let mut tree = SimpleTree::default();
        let root = tree.insert(
            None,
            BoxStyle {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                size: [LengthValue::Px(20.), LengthValue::Auto],
                ..Default::default()
            },
        );
        let mut old = ChildList::with_hint(n);
        let mut solved = ChildList::with_hint(n);
        for j in 0..n {
            let key = tree.insert(
                Some(root),
                BoxStyle {
                    display: Display::Block,
                    ..Default::default()
                },
            );
            let fragment = arena.insert(Fragment {
                node: key,
                size: LayoutSize {
                    width: LayoutUnit::from_raw(64),
                    height: LayoutUnit::from_raw(64),
                },
                ..Default::default()
            });
            let p = PlacedChild {
                fragment,
                offset: LayoutPoint {
                    x: LayoutUnit::ZERO,
                    y: LayoutUnit::from_raw(j as i32 * (64 + (i >> 4) as i32)),
                },
            };
            old.push(&arena, p);
            if (first..end).contains(&j) {
                solved.push(&arena, p);
            }
            arena.release(fragment);
        }
        cases.push((tree, root, old, solved, first, end));
    }
    println!(
        "resume bytes {},{}",
        std::mem::size_of::<stock::resume::Resume>(),
        std::mem::size_of::<resume::Resume>()
    );
    let expected = shipping(&cases, &arena);
    let arms: [fn(&[Case], &FragmentArena) -> u64; 4] = [shipping, shipping, matched_frame, ported];
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns");
    for i in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let a = (i + j) % 4;
            let start = Instant::now();
            let result = black_box(arms[a])(&cases, &arena);
            ns[a] = start.elapsed().as_nanos();
            assert_eq!(result, expected);
        }
        if i >= 4 {
            println!("resume,{},{},{},{},{}", i - 4, ns[0], ns[1], ns[2], ns[3]);
        }
    }
}
