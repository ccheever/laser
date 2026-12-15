#![allow(dead_code)]
#[path = "ported/geometry.rs"]
mod geometry;
#[path = "ported/item.rs"]
mod item;
mod matched;
mod stock;
use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;

macro_rules! run {
    ($name:ident,$g:path,$i:path) => {
        fn $name(parent: &BoxStyle, cases: &[BoxStyle], space: &ConstraintSpace) -> u64 {
            use $g as Container;
            use $i as Item;
            let calc = CalcTable::default();
            let c = Container::new(parent, space, &calc).unwrap();
            let mut h = 0u64;
            for _ in 0..256 {
                for s in black_box(cases) {
                    let mut item =
                        Item::new(NodeKey::default(), parent, s, &c, &calc, false).unwrap();
                    item.supply_content(
                        s,
                        LayoutUnit::from_raw(128),
                        LayoutUnit::from_raw(4096),
                        false,
                    );
                    let target = item.target(s);
                    h = h
                        .wrapping_mul(257)
                        .wrapping_add(black_box((target.base.raw() ^ target.min.raw()) as u64));
                }
            }
            h
        }
    };
}
run!(rust, stock::geometry::Container, stock::item::Item);
run!(matched, geometry::Container, matched::Item);
run!(ported, geometry::Container, item::Item);
fn main() {
    let parent = BoxStyle {
        display: Display::Flex,
        ..Default::default()
    };
    let space = ConstraintSpace {
        fixed: [Some((LayoutUnit::from_raw(20480), Definite(true))); 2],
        ..Default::default()
    };
    let cases: Vec<_> = (0..64)
        .map(|i| {
            let mut s = BoxStyle::default();
            if i & 1 != 0 {
                s.flex_basis = LengthValue::Percent(0.25);
            }
            if i & 2 != 0 {
                s.size[1] = LengthValue::Px(25.0);
            }
            if i & 4 != 0 {
                s.aspect_ratio = Some(AspectRatio::new(3.0, 2.0));
            }
            if i & 8 != 0 {
                s.margin[1] = LengthValue::Px(-3.0);
            }
            if i & 16 != 0 {
                s.writing.mode = WritingMode::VerticalLr;
            }
            if i & 32 != 0 {
                s.min_size[0] = LengthValue::Px(2.0);
            }
            s
        })
        .collect();
    println!(
        "item bytes {},{}",
        std::mem::size_of::<stock::item::Item>(),
        std::mem::size_of::<item::Item>()
    );
    println!("workload,pair,rust_ns,control_ns,matched_ns,k_ns");
    let expected = rust(&parent, &cases, &space);
    for i in 0..24 {
        let mut ns = [0; 4];
        for j in 0..4 {
            let a = (i + j) % 4;
            let f: [fn(&BoxStyle, &[BoxStyle], &ConstraintSpace) -> u64; 4] =
                [rust, rust, matched, ported];
            let start = Instant::now();
            let result = black_box(f[a])(&parent, &cases, &space);
            ns[a] = start.elapsed().as_nanos();
            assert_eq!(expected, result);
        }
        if i >= 4 {
            println!("item,{},{},{},{},{}", i - 4, ns[0], ns[1], ns[2], ns[3]);
        }
    }
}
