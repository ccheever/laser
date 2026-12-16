#![allow(dead_code)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use exact_game_core::math::{Pose, Quat, Vec3};
use geometry::{Box3,Planes};
use std::{hint::black_box, time::Instant};
mod k {
    include!("abi/unit.rs");
}
fn pose(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn raw(b: Box3) -> k::RcBox3 {
    let Box3 { lo, hi } = b;
    k::RcBox3 {
        lo_x: lo.x.to_bits(),
        lo_y: lo.y.to_bits(),
        lo_z: lo.z.to_bits(),
        hi_x: hi.x.to_bits(),
        hi_y: hi.y.to_bits(),
        hi_z: hi.z.to_bits(),
    }
}
fn decoded(w: &[u32]) -> Pose {
    let f = |i: usize| f32::from_bits(w[i]);
    Pose {
        translation: Vec3::new(f(0), f(1), f(2)),
        rotation: Quat {
            x: f(3),
            y: f(4),
            z: f(5),
            w: f(6),
        },
        scale: Vec3::new(f(7), f(8), f(9)),
    }
}
#[inline(never)]
fn flat(b: k::RcBox3, w: &[u32], width: u32, dst: &mut [u32]) -> bool {
    if w.len() < 20 || dst.len() < 21 {
        return false;
    }
    let f = f32::from_bits;
    let b = Box3 {
        lo: Vec3::new(f(b.lo_x), f(b.lo_y), f(b.lo_z)),
        hi: Vec3::new(f(b.hi_x), f(b.hi_y), f(b.hi_z)),
    };
    let fit = cell::Grid::new(f(width)).place(b, (decoded(w), decoded(&w[10..])));
    dst[0] = fit.code;
    dst[1] = fit.cell.is_some() as u32;
    dst[2] = fit.settle as u32;
    if let Some(c) = fit.cell {
        dst[4..15].copy_from_slice(&c.words())
    }
    if let Some(Box3 { lo, hi }) = fit.bounds {
        dst[15..].copy_from_slice(&[lo.x, lo.y, lo.z, hi.x, hi.y, hi.z].map(f32::to_bits))
    } else {
        dst[15] = f32::INFINITY.to_bits()
    }
    true
}
fn run(arm: usize, entries: &[(Box3, Pose, Pose)]) -> (u128, u64) {
    let grid = cell::Grid::new(16.);
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..32768 {
        let (b, a, z) = black_box(entries[i % entries.len()]);
        let (code, settle, lo) = if arm == 0 {
            let f = black_box(grid.place(b, (a, z)));
            (
                f.code,
                f.settle as u32,
                f.bounds
                    .map_or(f32::INFINITY.to_bits(), |b| b.lo.x.to_bits()),
            )
        } else {
            let words = [pose(a), pose(z)];
            let mut d = [0; 21];
            if arm == 1 {
                assert!(k::rc_place_cell(
                    &raw(b),
                    words.as_flattened(),
                    grid.width.to_bits(),
                    &mut d
                )
                .unwrap())
            } else {
                assert!(flat(
                    raw(b),
                    words.as_flattened(),
                    grid.width.to_bits(),
                    &mut d
                ))
            }
            black_box(&d);
            (d[0], d[2], d[15])
        };
        sum = sum
            .wrapping_mul(31)
            .wrapping_add(u64::from(code ^ settle ^ lo));
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    paths();
    let entries: Vec<_> = (0..256)
        .map(|i| {
            let h = Vec3::splat(if i % 5 == 0 { 10. } else { 0.5 });
            let p = Pose {
                translation: Vec3::X * (i as f32 - 128.),
                rotation: Quat::from_axis_angle(Vec3::X, 0.03 * i as f32),
                ..Pose::IDENTITY
            };
            (
                Box3 {
                    lo: Vec3::X - h,
                    hi: Vec3::X + h,
                },
                if i % 3 == 0 { Pose::IDENTITY } else { p },
                p,
            )
        })
        .collect();
    println!("sample,first,rust_ns,k_ns,flat_ns,digest");
    for i in 0..24 {
        let mut result = [(0, 0); 3];
        for j in 0..3 {
            let arm = (i + j) % 3;
            result[arm] = run(arm, &entries)
        }
        let [a, b, c] = result;
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        if i >= 3 {
            println!("{},{},{},{},{},{}", i - 3, i % 3, a.0, b.0, c.0, a.1)
        }
    }
}

mod stock {
    use super::{geometry::{Box3, Planes}, Entry, CHUNK, Vec3};
    include!("stock.rs");
}
mod port {
    use super::{Entry, CHUNK, Vec3, k};
    mod geometry {
        include!("geometry_bridge.rs");
    }
    use geometry::{Box3, Planes};
    include!("port.rs");
}

fn paths() {
    use std::io::Write;
    let expected_delta = stock::directory_bytes() - port::directory_bytes();
    let mut file = std::fs::File::create("paths.csv").unwrap();
    writeln!(file, "workload,sample,first,rust_ns,k_ns,control_ns,digest,rust_bytes,k_bytes").unwrap();
    for (name,wide) in [("seek",false),("refit",true)] {
        for i in 0..24 {
            let mut samples = [(0,0,0);3];
            for j in 0..3 {
                let arm = (i+j)%3;
                samples[arm] = if arm==1 { port::sample(wide) } else { stock::sample(wide) };
            }
            let [a,b,c] = samples;
            assert_eq!(a.1,b.1);
            assert_eq!(a.1,c.1);
            assert_eq!(a.2,c.2);
            assert_eq!(a.2,b.2+expected_delta);
            if i>=3 {
                writeln!(file,"{},{},{},{},{},{},{},{},{}",name,i-3,i%3,a.0,b.0,c.0,a.1,a.2,b.2).unwrap();
            }
        }
    }
}
