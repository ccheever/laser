use super::{compact, k::*, paired, stock::*};
use exact_layout_unit::{FlexItem, LayoutUnit as U};
use std::hint::black_box;
use std::mem::size_of;

const N: usize = 32;
const CAP: i64 = 4096;

fn distribution(arm: usize, credit: u32, rust: &[Target; N], packed: &[FxTarget; N]) -> u64 {
    let mut checksum = 0u64;
    for _ in 0..256 {
        let mut steps = 0;
        let mut sizes = [0i32; N];
        if arm < 2 {
            let mut items = *black_box(rust);
            let mut s = Resolution::new(black_box(CAP), true);
            loop {
                steps += 1;
                if s.step(&mut items) {
                    break;
                }
            }
            for (size, t) in sizes.iter_mut().zip(items) {
                *size = t.size.raw();
            }
        } else {
            let mut rows = *black_box(packed);
            let mut p = FxProgress::default();
            let cap = black_box(CAP);
            let mut s = if arm == 2 {
                FxResolution {
                    capacity: cap,
                    initial: cap,
                    growing: 1,
                    ..Default::default()
                }
            } else {
                fx_start(cap, true).unwrap()
            };
            loop {
                let status = if arm == 2 {
                    compact::offer(&mut s, &mut rows, credit, &mut p)
                } else {
                    fx_run(&mut s, &mut rows, credit, &mut p).unwrap()
                };
                steps += p.paid;
                if status == 2 {
                    break;
                }
                assert_eq!(status, 1);
            }
            for (size, t) in sizes.iter_mut().zip(rows) {
                *size = t.size;
            }
        }
        checksum = checksum.wrapping_add(steps as u64);
        for v in sizes {
            checksum = checksum.wrapping_mul(31).wrapping_add(v as u64);
        }
    }
    checksum
}

pub fn run() {
    let css: [FlexItem; N] = std::array::from_fn(|i| FlexItem {
        base: U::from_raw(1),
        min: U::ZERO,
        max: U::from_raw(if i + 1 == N { i32::MAX } else { 100 }),
        grow: 2.0f32.powi((N - 1 - i) as i32),
        shrink: 1.,
    });
    let rust = css.map(Target::new);
    let packed = css.map(|c| {
        fx_target(
            c.base.raw(),
            c.min.raw(),
            c.max.raw(),
            c.grow.to_bits(),
            c.shrink.to_bits(),
        )
        .unwrap()
    });
    let mut rows = packed;
    let mut s = fx_start(CAP, true).unwrap();
    let mut p = FxProgress::default();
    assert_eq!(fx_run(&mut s, &mut rows, 100_000, &mut p).unwrap(), 2);
    eprintln!("32 rows, {} credits. Rust target/cursor {}/{} bytes. K and matched Rust {}/{} plus {} progress bytes.",
        p.paid,size_of::<Target>(), size_of::<Resolution>(), size_of::<FxTarget>(), size_of::<FxResolution>(), size_of::<FxProgress>());
    paired("freeze", |a| distribution(a, 1, &rust, &packed));
    paired("freeze64", |a| distribution(a, 64, &rust, &packed));
}
