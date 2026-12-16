//! Compile the original geometry module alongside the experimental crate.
#![allow(dead_code)]
#[path = "../src/shape.rs"]
mod candidate;
#[path = "reference/shape.rs"]
mod oracle;
pub(crate) mod search {
    pub const SLACK: f64 = 1.0 / (1u64 << 40) as f64;
}
use exact_game_core::math::{Pose, Quat, Vec3};
use game_k::shape as k;

fn random(z: &mut u64) -> u32 {
    *z = z
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*z >> 32) as u32
}

fn phase(z: &mut u64, i: usize) -> f32 {
    let bits = random(z);
    let cases = [
        0, 1, 0x80000000, 0x80000001, 0x007fffff, 0x00800000, 0x3f800000, 0xbf800000, 0x7f7fffff,
        0xff7fffff,
    ];
    if i < 1024 {
        return f32::from_bits(cases[bits as usize % cases.len()]);
    }
    if i % 2 == 0 {
        return (bits as i32) as f32 / 67108864.0;
    }
    let val = f32::from_bits(bits);
    if val.is_finite() {
        val
    } else {
        0.0
    }
}

fn sample(z: &mut u64, i: usize) -> Vec3 {
    Vec3::new(phase(z, i), phase(z, i), phase(z, i))
}

fn cell(value: f64, size: f32) -> i32 {
    let q = value / size as f64;
    if q >= 262145.0 {
        262145
    } else if q <= -262145.0 {
        -262145
    } else {
        let t = q as i32;
        t - i32::from(t as f64 > q)
    }
}

// Bit i of the return value is the sign of the exit for slab tie i.
// The low nibble describes pinned Rust. The high nibble describes K.
pub fn ties() -> u32 {
    use std::hint::black_box;
    let mut bits = 0;
    for i in 0..4 {
        let max = black_box(if i & 1 == 0 { 0.0 } else { -0.0 });
        let d = black_box(if i & 2 == 0 {
            [1., 0., 0.]
        } else {
            [-1., 0., 0.]
        });
        let a = oracle::clip([0.; 3], [0.; 3], [0.; 3], d, max).unwrap();
        let b = candidate::clip([0.; 3], [0.; 3], [0.; 3], d, max).unwrap();
        bits |= u32::from(a.1.is_sign_negative()) << i;
        bits |= u32::from(b.1.is_sign_negative()) << (i + 4);
    }
    bits
}

fn bits32(x: f32) -> u32 {
    if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() }
}
fn bits64(x: f64) -> u64 {
    if x.is_nan() { f64::NAN.to_bits() } else { x.to_bits() }
}
pub fn run() -> u32 {
    let mut signs = 0u32;
    let mut z = 0x3f3dc77461;
    for i in 0..100_000 {
        let at = sample(&mut z, i);
        let v = sample(&mut z, i);
        let q = Quat {
            x: v.x,
            y: v.y,
            z: v.z,
            w: phase(&mut z, i),
        };
        let p = Pose {
            translation: at,
            rotation: q,
            scale: sample(&mut z, i),
        };
        let r = sample(&mut z, i);
        let half = Vec3::new(r.x.abs(), r.y.abs(), r.z.abs());
        let offset = if i % 5 == 0 {
            Vec3::ZERO
        } else {
            sample(&mut z, i)
        };
        let m = std::array::from_fn(|_| std::array::from_fn(|_| phase(&mut z, i)));
        let matrix = if i % 3 == 0 { Some(&m) } else { None };
        for (original, ported) in [
            (oracle::Round::Outward, candidate::Round::Outward),
            (oracle::Round::Nearest, candidate::Round::Nearest),
            (oracle::Round::Padded, candidate::Round::Padded),
        ] {
            let a = oracle::Aabb::placed(&p, matrix, offset, half, original);
            let b = candidate::Aabb::placed(&p, matrix, offset, half, ported);
            assert_eq!(
                a.bits().map(|v| bits32(f32::from_bits(v))),
                b.bits().map(|v| bits32(f32::from_bits(v))),
                "case {i} {p:?} {offset:?} {matrix:?} {original:?}"
            );
            assert_eq!(a.finite(), b.finite());
        }
        let origin = oracle::wide(at);
        let d = oracle::unit(v);
        assert_eq!(
            d.map(|x| x.map(bits64)),
            candidate::unit(v).map(|x| x.map(bits64))
        );
        let lo = [-half.x, -half.y, -half.z];
        let hi = [half.x, half.y, half.z];
        let radius = half.y as f64;
        if let Some(dir) = d {
            let a = oracle::clip(oracle::widen(lo), oracle::widen(hi), origin, dir, radius);
            let b = candidate::clip(oracle::widen(lo), oracle::widen(hi), origin, dir, radius);
            assert_eq!(a.map(|(s,t,f)| (bits64(s),bits64(t),f)), b.map(|(s,t,f)| (bits64(s),bits64(t),f)), "clip value or face case {i}");
            if let (Some((s, t, _)), Some((x, y, _))) = (a, b) {
                assert_eq!(bits64(s), bits64(x));
                if bits64(t) != bits64(y) {
                    assert_eq!((t, y), (0.0, 0.0));
                    signs += 1;
                }
            }
        }
        for fault in [true, false] {
            let a = oracle::reach(&lo, &hi, origin, fault);
            let b = candidate::reach(&lo, &hi, origin, fault);
            assert_eq!(
                (bits64(a.0), bits64(a.1)),
                (bits64(b.0), bits64(b.1))
            );
            assert_eq!(
                bits64(oracle::gap(&lo, &hi, origin, fault)),
                bits64(candidate::gap(&lo, &hi, origin, fault))
            );
            let (x, y) = oracle::ball(origin, radius, fault);
            let (a, b) = candidate::ball(origin, radius, fault);
            assert_eq!(x.map(bits32), a.map(bits32));
            assert_eq!(y.map(bits32), b.map(bits32));
            assert_eq!(
                oracle::meet(&lo, &hi, (&x, &y)),
                candidate::meet(&lo, &hi, (&a, &b))
            );
        }
        let size = if i % 4 == 0 { f32::MIN_POSITIVE } else { 3.0 };
        let wide = candidate::wide3(origin);
        let max = candidate::wide3(oracle::widen(hi));
        let cells = k::game_space_cells(&wide, &max, size, i % 3 == 0, 16).unwrap();
        let (gridlo, gridhi) = candidate::span(cells);
        assert_eq!(gridlo, origin.map(|x| cell(x, size)));
        assert_eq!(
            gridhi,
            hi.map(|x| cell(x as f64, size) - i32::from(i % 3 == 0))
        );
        let [x, y, z] = gridlo.map(|x| x as u32 as u64);
        let h = x.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ y.wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
            ^ z.wrapping_mul(0x1656_67b1_9e37_79f9);
        assert_eq!(
            k::game_space_home(candidate::grid(gridlo), 65535).unwrap(),
            (h ^ (h >> 32)) & 65535
        );
    }
    signs
}
// Compare the live delivery fields, including signed zeros in the two
// perpendicular coordinates of a flipped normal. NaNs compare by class.
fn impacts() {
    let mut state = 0x67cd_f803_b19a_2f07;
    let special = [0, 1 << 63, 1, (1 << 63) + 1, f64::INFINITY.to_bits(),
                   f64::NEG_INFINITY.to_bits(), f64::NAN.to_bits(),
                   (f32::MAX as f64).to_bits(), (1.0f64).to_bits()];
    let mut checked = 0;
    for i in 0..100_000 {
        let mut next = |j: usize| {
            if i < special.len() * 4 {
                f64::from_bits(special[(i + j) % special.len()])
            } else {
                f64::from_bits((u64::from(random(&mut state)) << 32) | u64::from(random(&mut state)))
            }
        };
        let o = [next(0), next(1), next(2)];
        let d = [next(3), next(4), next(5)];
        let t = next(6);
        let face = i % 4;
        let flipped = (i / 4) % 2 == 0;
        let got = k::game_space_impact(1, 2, &candidate::wide3(o), &candidate::wide3(d),
                                        t, face as u32, flipped).unwrap();
        let at: [f32; 3] = std::array::from_fn(|a| (o[a] + d[a] * t) as f32);
        let sign = if face < 3 && (d[face] > 0.0) != flipped { -1.0f32 } else { 1.0 };
        let normal = [Vec3::X, Vec3::Y, Vec3::Z, Vec3::ZERO][face] * sign;
        let p = got.point;
        let n = got.normal;
        let expected = [t as f32, at[0], at[1], at[2], normal.x, normal.y, normal.z];
        let actual = [got.distance, p.x, p.y, p.z, n.x, n.y, n.z];
        for (a, b) in expected.into_iter().zip(actual) {
            assert!(a.to_bits()==b.to_bits() || (a.is_nan() && b.is_nan()),
                    "impact {i} o={o:?} d={d:?} t={t:?} face={face} {a:?} {b:?}");
        }
        assert_eq!(got.error == 0, expected[..4].iter().all(|v| v.is_finite()), "{i}");
        checked += 1;
    }
    println!("{checked} generated impacts and refusal flags matched");
}

fn main() {
    impacts();
    let o = std::hint::black_box([1.0, 0.0, 0.0]);
    let max = std::hint::black_box(-0.0);
    let reference = oracle::clip([-1.;3],[1.;3],o,o,max).unwrap();
    let actual = candidate::clip([-1.;3],[1.;3],o,o,max).unwrap();
    assert_eq!((reference.0.to_bits(),reference.1.to_bits(),reference.2),
               (actual.0.to_bits(),actual.1.to_bits(),actual.2), "signed-zero slab");
    let signs = run();
    println!("300000 box placements, 100000 query and grid inputs. Tie mask {:#04x}, sign differences {signs}.",ties());
    assert_eq!(signs, 0);
    assert_eq!(ties() & 15, ties() >> 4);
}
