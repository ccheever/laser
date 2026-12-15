#![allow(dead_code)]
#[path = "ported/distribution.rs"]
mod distribution;
#[path = "ported/fast_path.rs"]
mod fast_path;
#[path = "ported/geometry.rs"]
mod geometry;
#[path = "ported/intrinsic.rs"]
mod intrinsic;
#[path = "ported/item.rs"]
mod item;
mod matched;
mod stock;
use exact_layout::*;
use std::{hint::black_box, time::Instant};
type Case = (SimpleTree, NodeKey, IntrinsicInput);
macro_rules! bench {
    ($name:ident,$module:path) => {
        fn $name(cases: &[Case], arena: &FragmentArena, id: FragmentId) -> u64 {
            use $module as path;
            let mut hash = 0u64;
            for _ in 0..24 {
                for (tree, n, input) in black_box(cases) {
                    let mut ctx = StepContext {
                        prior: None,
                        tree,
                        node: *n,
                        arena,
                        key: None,
                        child: None,
                        child_proof: None,
                        provisional: None,
                        shaping: &[],
                        inline_cache: None,
                    };
                    let mut frame =
                        path::Intrinsic::new(*n, input.clone(), &ctx, BoxChildren::new(*n))
                            .unwrap();
                    loop {
                        let result = frame.step(&ctx);
                        ctx.child = None;
                        hash = hash.wrapping_mul(13);
                        match result {
                            FrameStep::Continue => (),
                            FrameStep::Ask(q) => {
                                let tag = match black_box(&q.kind) {
                                    QuestionKind::Intrinsic(_) => 1,
                                    QuestionKind::Measure(_) => 2,
                                    _ => 3,
                                };
                                hash = hash.wrapping_add(tag * 17 + q.node.index as u64);
                                ctx.child = Some(Ok(if tag == 1 {
                                    FrameAnswer::Intrinsic(MinMaxSizes {
                                        min_content: LayoutUnit::from_raw(220),
                                        max_content: LayoutUnit::from_raw(960),
                                    })
                                } else {
                                    FrameAnswer::Layout(id)
                                }));
                            }
                            FrameStep::Finish(FrameAnswer::Intrinsic(v)) => {
                                hash = hash
                                    .wrapping_add(v.min_content.raw() as u64)
                                    .wrapping_mul(31)
                                    .wrapping_add(v.max_content.raw() as u64);
                                break;
                            }
                            _ => panic!("invalid intrinsic outcome"),
                        }
                    }
                }
            }
            hash
        }
    };
}
bench!(shipping, stock::intrinsic);
bench!(matched_frame, matched);
bench!(ported, intrinsic);

fn main() {
    let mut cases = Vec::new();
    let arena = FragmentArena::default();
    let id = arena.insert(Fragment {
        size: LayoutSize {
            width: LayoutUnit::from_raw(1000),
            height: LayoutUnit::from_raw(320),
        },
        ..Default::default()
    });
    for i in 0..32 {
        let mut tree = SimpleTree::default();
        let mut parent = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        if i & 4 != 0 {
            parent.flex_wrap = FlexWrap::Wrap;
        }
        if i & 8 != 0 {
            parent.flex_direction = FlexDirection::Column;
        }
        let root = tree.insert(None, parent);
        let mut input = IntrinsicInput::default();
        if i & 16 != 0 {
            input.definite_block = Some(LayoutUnit::from_raw(1536));
        }
        for j in 0..[1, 8, 16, 64][i % 4] {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            if j % 3 == 0 {
                s.size[0] = LengthValue::Px(6.);
                s.min_size[0] = LengthValue::Px(0.);
            }
            if j % 7 == 0 {
                s.writing.mode = WritingMode::VerticalRl;
            }
            if j % 5 == 0 {
                s.align_self = AlignSelf::Baseline;
            }
            tree.insert(Some(root), s);
        }
        cases.push((tree, root, input));
    }
    println!(
        "intrinsic bytes {},{}",
        std::mem::size_of::<stock::intrinsic::Intrinsic>(),
        std::mem::size_of::<intrinsic::Intrinsic>()
    );
    let expected = shipping(&cases, &arena, id);
    let arms: [fn(&[Case], &FragmentArena, FragmentId) -> u64; 4] =
        [shipping, shipping, matched_frame, ported];
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns");
    for i in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let a = (i + j) % 4;
            let start = Instant::now();
            let result = black_box(arms[a])(&cases, &arena, id);
            ns[a] = start.elapsed().as_nanos();
            assert_eq!(result, expected);
        }
        if i >= 4 {
            println!(
                "intrinsic,{},{},{},{},{}",
                i - 4,
                ns[0],
                ns[1],
                ns[2],
                ns[3]
            );
        }
    }
}
