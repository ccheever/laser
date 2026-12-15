#![allow(dead_code)]
#[path = "fx_port.rs"]
mod port;
#[path = "fx_stock.rs"]
mod stock;
use exact_layout::*;
use std::hint::black_box;
use std::mem::size_of;
use std::time::Instant;

type Case = (BoxStyle, ConstraintSpace);

macro_rules! workload {
    ($group:ident, $name:ident) => {
        fn $name(kind: u32, cases: &[Case], calc: &CalcTable) -> u64 {
            use $group::*;
            let mut result = 0u64;
            let mut add = |n: u64| result = result.wrapping_mul(31).wrapping_add(n);
            match kind {
                0 => {
                    for _ in 0..256 {
                        for (i, (s, _)) in black_box(cases).iter().enumerate() {
                            let (a, stretch) = cross_alignment(&cases[0].0, s, i % 2);
                            let p = axis_sides(i % 2, s.writing);
                            add(black_box(
                                (a as u64) * 8 + (stretch as u64) * 4 + p[0] as u64,
                            ));
                        }
                    }
                }
                1 => {
                    for _ in 0..128 {
                        for (s, space) in black_box(cases) {
                            let c = Container::new(s, space, calc).unwrap();
                            let inner = [
                                c.used_inner(0, U::from_raw(73)),
                                c.used_inner(1, U::from_raw(17)),
                            ];
                            let pt = c.point([-33, 21], [U::from_raw(101), U::from_raw(41)], inner);
                            add(black_box(pt.x.raw() as u64));
                            add(black_box(pt.y.raw() as u64));
                            add(black_box(c.gap[0].raw() as u64));
                            add(black_box(c.gap[1].raw() as u64));
                        }
                    }
                }
                _ => {
                    for i in 0..512 {
                        let mut q = SourceOrder::default();
                        for j in 0..32 {
                            q.push_back(
                                black_box(NodeKey {
                                    index: j,
                                    generation: i,
                                }),
                                32,
                            );
                            if j == 1 {
                                add(black_box(q.pop_front().unwrap().index as u64));
                            }
                        }
                        while let Some(k) = q.pop_front() {
                            add(black_box(k.index as u64 + (k.generation as u64) * 17));
                        }
                    }
                }
            }
            result
        }
    };
}
workload!(stock, reference);
workload!(port, linked);

fn main() {
    let calc = CalcTable::default();
    let cases: Vec<Case> = (0..64)
        .map(|i| {
            use WritingMode::*;
            let mode = [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][i % 5];
            let mut s = BoxStyle::default();
            s.display = Display::Flex;
            s.writing = Writing {
                mode,
                direction: [Direction::Ltr, Direction::Rtl][i / 5 % 2],
            };
            s.flex_direction = [
                FlexDirection::Row,
                FlexDirection::RowReverse,
                FlexDirection::Column,
                FlexDirection::ColumnReverse,
            ][i % 4];
            s.flex_wrap = [FlexWrap::Nowrap, FlexWrap::WrapReverse][i / 3 % 2];
            if i % 2 == 0 {
                s.aspect_ratio = Some(AspectRatio::new(4., 3.));
            }
            s.padding = [LengthValue::Px(i as f32 / 2.); 4];
            s.size[i % 2] = LengthValue::Percent(0.75);
            s.min_size[0] = LengthValue::Px(1.);
            s.gap = [LengthValue::Percent(0.25), LengthValue::Px(2.)];
            if i % 3 == 0 {
                s.margin[i % 4] = LengthValue::Auto;
            }
            if i % 7 == 0 {
                s.size[0] = LengthValue::Keyword(SizeKeyword::Stretch);
            }
            let mut space = ConstraintSpace::default();
            space.available[0] = Available::Definite(LayoutUnit::from_raw(8192));
            space.percent_basis = [
                Some(LayoutUnit::from_raw(12345)),
                Some(LayoutUnit::from_raw(4567)),
            ];
            (s, space)
        })
        .collect();
    eprintln!(
        "bytes stock/linked Container {}/{}, SourceOrder {}/{}",
        size_of::<stock::Container>(),
        size_of::<port::Container>(),
        size_of::<stock::SourceOrder>(),
        size_of::<port::SourceOrder>()
    );
    println!("workload,pair,rust_ns,control_ns,k_ns,checksum");
    for (kind, name) in ["cross", "construct_place", "source_order"]
        .into_iter()
        .enumerate()
    {
        let expected = reference(kind as u32, &cases, &calc);
        for i in 0..24 {
            let mut times = [0; 3];
            for j in 0..3 {
                let arm = (i + j) % 3;
                let f = if arm == 2 { linked } else { reference };
                let start = Instant::now();
                let v = black_box(f)(kind as u32, &cases, &calc);
                times[arm] = start.elapsed().as_nanos();
                assert_eq!(v, expected);
            }
            if i >= 4 {
                println!(
                    "{name},{},{},{},{},{expected}",
                    i - 4,
                    times[0],
                    times[1],
                    times[2]
                );
            }
        }
    }
}
