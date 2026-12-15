#![allow(dead_code)]
use exact_layout::*;
use std::hint::black_box;
use std::time::Instant;

mod style {
    include!(concat!(env!("GRID_SRC"), "/style.rs"));
}
use style::{as_self, resolve_alignment, ContentAlign};
mod tracks {
    include!(concat!(env!("GRID_SRC"), "/tracks.rs"));
}
mod geometry {
    include!(concat!(env!("GRID_SRC"), "/geometry.rs"));
}

const COUNT: usize = 500_000;
fn sample(k: bool) -> (u128, u64) {
    use WritingMode::*;
    let modes = [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr];
    let dirs = [Direction::Ltr, Direction::Rtl];
    let mut checksum = 0u64;
    let mut dst = [0; 48];
    let start = Instant::now();
    for i in 0..COUNT {
        let w = black_box(Writing {
            mode: modes[i % 5],
            direction: dirs[i % 2],
        });
        let child = black_box(Writing {
            mode: modes[(i / 5) % 5],
            direction: dirs[(i / 3) % 2],
        });
        let axis = black_box((i / 7) % 2);
        let safe = black_box((i / 13) % 2 == 1);
        let x = black_box((i as i64) - 14000);
        let y = black_box(2390 - (i as i64));
        let (align, flag, px, py) = if k {
            let input = [
                2,
                2,
                0,
                safe as u32,
                1,
                axis as u32,
                w.mode as u32,
                w.direction as u32,
                child.mode as u32,
                child.direction as u32,
            ];
            assert_eq!(gd_native::gd_geometry_call(&input, &mut dst).unwrap(), 2);
            let (a, b) = (dst[0], dst[1]);
            let input = [
                10,
                w.mode as u32,
                w.direction as u32,
                9821,
                6328,
                181,
                383,
                x as u32,
                (x >> 32) as u32,
                y as u32,
                (y >> 32) as u32,
            ];
            assert_eq!(gd_native::gd_geometry_call(&input, &mut dst).unwrap(), 2);
            (a, b, dst[0], dst[1])
        } else {
            let (a, b) = resolve_alignment(
                GridAlignment::SelfStart { safe },
                AlignSelf::Normal,
                axis,
                w,
                child,
            );
            let p = geometry::physical_offset(
                w,
                [9821, 6328].map(LayoutUnit::from_raw),
                [181, 383].map(LayoutUnit::from_raw),
                [x, y],
            );
            (a as u32, b as u32, p.x.raw() as u32, p.y.raw() as u32)
        };
        let bits = ((px as u64) << 32) | (py as u64);
        checksum = checksum.rotate_left(11) ^ bits ^ ((align as u64) << 17) ^ ((flag as u64) << 42);
    }
    (start.elapsed().as_nanos(), black_box(checksum))
}

fn main() {
    if let Some(arm) = std::env::args().nth(1) {
        println!("{}", sample(arm == "k").1);
        return;
    }
    assert_eq!(sample(false).1, sample(true).1);
    println!("pair,rust_ns,k_ns,rust_control_ns,checksum");
    for i in 0..15 {
        let first = sample(i % 2 == 1);
        let second = sample(i % 2 == 0);
        let control = sample(false);
        let (r, k) = if i % 2 == 1 {
            (second, first)
        } else {
            (first, second)
        };
        assert_eq!(r.1, k.1);
        assert_eq!(r.1, control.1);
        println!("{i},{},{},{},{}", r.0, k.0, control.0, r.1);
    }
}
