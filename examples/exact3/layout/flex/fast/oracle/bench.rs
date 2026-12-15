#![allow(dead_code)]
#[path = "ported/distribution.rs"]
mod distribution;
#[path = "ported/fast_path.rs"]
mod fast_path;
#[path = "ported/geometry.rs"]
mod geometry;
#[path = "ported/item.rs"]
mod item;
mod matched;
mod stock;
use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;

type Case = (SimpleTree, NodeKey, ConstraintSpace);

macro_rules! bench {
    ($name:ident,$module:path) => {
        fn $name(cases: &[Case]) -> u64 {
            use $module as path;
            let mut hash = 0u64;
            for _ in 0..32 {
                for (tree, n, space) in black_box(cases) {
                    let result = path::diagnose_fast_path_exit(tree, *n, space).unwrap();
                    let mut v = 0;
                    if let Some(r) = result {
                        v = r.node.index as u64;
                        for &ch in r.property.as_bytes() {
                            v = v.wrapping_mul(31) + ch as u64;
                        }
                    }
                    hash = hash.wrapping_mul(13).wrapping_add(black_box(v));
                }
            }
            hash
        }
    };
}
bench!(shipping, stock::fast_path);
bench!(matched, matched);
bench!(ported, fast_path);

fn main() {
    let mut cases = Vec::new();
    for i in 0..32 {
        let mut tree = SimpleTree::default();
        let root = tree.insert(
            None,
            BoxStyle {
                display: Display::Flex,
                ..Default::default()
            },
        );
        for j in 0..[1, 16, 32, 64][i % 4] {
            let mut s = BoxStyle {
                display: Display::Block,
                align_self: AlignSelf::FlexStart,
                min_size: [LengthValue::Px(0.); 2],
                flex_basis: LengthValue::Px(10.),
                flex_grow: 1.,
                ..Default::default()
            };
            if i & 4 != 0 && j == 0 {
                s.flex_basis = LengthValue::Auto;
            }
            if i & 8 != 0 && j == 1 {
                s.margin[0] = LengthValue::Auto;
            }
            tree.insert(Some(root), s);
        }
        let mut space = ConstraintSpace::default();
        if i & 16 != 0 {
            space.fixed[0] = Some((LayoutUnit::from_raw(512), Definite(true)));
        }
        cases.push((tree, root, space));
    }
    println!(
        "admission bytes {},{}",
        std::mem::size_of::<stock::fast_path::Admission>(),
        std::mem::size_of::<fast_path::Admission>()
    );
    let expected = shipping(&cases);
    let arms: [fn(&[Case]) -> u64; 4] = [shipping, shipping, matched, ported];
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns");
    for i in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let a = (i + j) % 4;
            let start = Instant::now();
            let result = black_box(arms[a])(&cases);
            ns[a] = start.elapsed().as_nanos();
            assert_eq!(result, expected);
        }
        if i >= 4 {
            println!("diagnose,{},{},{},{},{}", i - 4, ns[0], ns[1], ns[2], ns[3]);
        }
    }
}
