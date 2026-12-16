#![allow(dead_code, unused_imports)]
mod k {
    include!("abi/storage.rs");
}
const NEGATIVE: bool = cfg!(any(target_arch = "x86_64", target_arch = "x86"));
mod mirror;
include!("order_cases.rs");
use exact_game_core::math::Pose;
use exact_game_core::{Entity, Owner};
fn bits(p: Pose) -> [u32; 10] {
    let (a, b, c) = (p.translation, p.rotation, p.scale);
    [a.x, a.y, a.z, b.x, b.y, b.z, b.w, c.x, c.y, c.z].map(f32::to_bits)
}
fn pose(words: [u32; 10]) -> Pose {
    poses::decode(words.map(u32::to_le_bytes).as_flattened())
}
fn owner(t: u32, a: u32, b: u32, bytes: &[u8]) -> Owner {
    if t == 0 {
        Owner::Entity(Entity {
            index: a,
            generation: b,
        })
    } else {
        Owner::Instance {
            scope: (a, b),
            key: bytes.into(),
        }
    }
}
fn main() {
    mirror_faults();
    #[cfg(target_pointer_width = "64")]
    if std::env::var_os("STORAGE_LARGE_PROBE").is_some() {
        large_probe();
    }
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 0x9e3779b9u32;
    let mut rng = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let special = [
        0, 0x80000000, 1, 0x80000001, 0x7f800000, 0xff800000, 0x7fc00000, 0x7fc12345, 0xff87a777,
        0x3f800000,
    ];
    let mut mismatches = [0u32; 2];
    let mut n = 0;
    for i in 0..count {
        let bytes: [u8; 68] = std::array::from_fn(|_| rng() as u8);
        let len = i % 69;
        if let Err(failure) = std::panic::catch_unwind(|| mirror_probe(i, &bytes)) {
            eprintln!("mirror case {i} {bytes:x?}");
            std::panic::resume_unwind(failure);
        }
        let mut out = [u32::MAX; 10];
        assert!(k::rc_pose_decode(&bytes[..len], &mut out).unwrap());
        assert_eq!(
            out,
            bits(poses::decode(&bytes[..len])),
            "decode {i} {bytes:x?}"
        );
        let mut words: [u32; 10] = std::array::from_fn(|_| rng());
        if i < 100 {
            words[i / 10] = special[i % 10];
        }
        let mut encoded = [0u8; 40];
        assert_eq!(k::rc_pose_encode(&words, &mut encoded).unwrap(), 1);
        assert_eq!(
            encoded,
            poses::encode(&pose(words)),
            "encode {i} {words:x?}"
        );
        let mut x: [u32; 21] =
            std::array::from_fn(|_| (rng() as i32 as f32 * 0.000000001).to_bits());
        if i < 210 {
            x[i / 10] = special[i % 10];
        }
        let a: [u32; 10] = x[0..10].try_into().unwrap();
        let b: [u32; 10] = x[10..20].try_into().unwrap();
        let expected = bits(pose(a).admitted());
        assert!(k::rc_pose_admit(&a, NEGATIVE, &mut out).unwrap());
        if out != expected {
            if mismatches[0] == 0 {
                eprintln!("admit {i} {a:x?} expected {expected:x?} got {out:x?}");
            }
            mismatches[0] += 1;
        }
        let expected = bits(poses::mix(pose(a), pose(b), f32::from_bits(x[20])));
        assert!(k::rc_pose_mix(&a, &b, x[20], NEGATIVE, &mut out).unwrap());
        if out != expected {
            if mismatches[1] == 0 {
                eprintln!("mix {i} {x:x?} expected {expected:x?} got {out:x?}");
            }
            mismatches[1] += 1;
        }
        let t = if i % 17 == 0 { 0 } else { 1 };
        let u = if i % 13 == 0 { 0 } else { t };
        let aa = rng();
        let ab = rng();
        let ba = if i % 9 == 0 { rng() } else { aa };
        let bb = if i % 7 == 0 { rng() } else { ab };
        let key = &bytes[..len];
        let mut right = bytes;
        if i % 2 == 0 && len != 0 {
            right[len - 1] ^= 1;
        }
        let other = &right[..if i % 3 == 0 {
            len.saturating_sub(1)
        } else {
            len
        }];
        key_probe(i, key, other);
        let a = order::Entry((0, owner(t, aa, ab, key), 0), 3);
        let b = order::Entry((0, owner(u, ba, bb, other), 0), 5);
        let cmp = k::rc_order_cmp(0, t, aa, ab, key, 0, 0, u, ba, bb, other, 0).unwrap();
        assert_eq!(cmp, a.cmp(&b) as i32, "order {i} {a:?} {b:?}");
        n += 1;
    }
    println!("{n}");
    assert_eq!(mismatches, [0, 0]);
}
use crate::k as rc_native;
mod adapted_mirror;

fn mirror_probe(i: usize, data: &[u8; 68]) {
    let stride = 4 * (1 + i % 4);
    let len = i % 32;
    let start = (data[0] % 8) as u32;
    let n = (data[1] % 5) as u32;
    let keep = (data[2] % 12) as u32;
    let fill = &data[..stride];
    let (mut a, mut b) = if i % 3 == 0 {
        (mirror::Mirror::new(fill), adapted_mirror::Mirror::new(fill))
    } else {
        (
            mirror::Mirror::of(stride, data[..len].to_vec()),
            adapted_mirror::Mirror::of(stride, data[..len].to_vec()),
        )
    };
    let reserve = if data[3] & 1 == 0 { start } else { 0 };
    a.reserve(reserve);
    b.reserve(reserve);
    assert_eq!(
        (a.byte_len(), a.len(), a.stride()),
        (b.byte_len(), b.len(), b.stride())
    );
    assert_eq!(a.get(start), b.get(start));
    assert_eq!(a.set(start, fill), b.set(start, fill));
    let bytes = &data[..n as usize * stride];
    assert_eq!(a.set_slice(keep, bytes), b.set_slice(keep, bytes));
    let writer = |dst: &mut [u8]| {
        for x in dst {
            *x ^= data[4]
        }
    };
    assert_eq!(a.write_run(start, n, writer), b.write_run(start, n, writer));
    assert_eq!(a.byte_len(), b.byte_len());
    assert_eq!(a.bytes(0, a.len()), b.bytes(0, b.len()));
    a.truncate(keep);
    b.truncate(keep);
    assert_eq!((a.byte_len(), a.len()), (b.byte_len(), b.len()));
    assert_eq!(a.bytes(0, a.len()), b.bytes(0, b.len()));
    let mut runs = Vec::new();
    a.drain(|offset, bytes| runs.push((offset, bytes.to_owned())));
    let mut it = runs.iter();
    b.drain(|offset, bytes| {
        let (at, src) = it.next().unwrap();
        assert_eq!((*at, &src[..]), (offset, bytes));
    });
    assert!(it.next().is_none());
}

fn mirror_faults() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut a = mirror::Mirror::new(&[5; 4]);
    let mut b = adapted_mirror::Mirror::new(&[5; 4]);
    for op in 0..3 {
        for result in [
            catch_unwind(AssertUnwindSafe(|| match op {
                0 => a.set(7, &[1; 5]),
                1 => a.set_slice(5, &[8; 5]),
                _ => a.write_run(8, 3, |bytes| {
                    bytes[0] = 6;
                    panic!()
                }),
            })),
            catch_unwind(AssertUnwindSafe(|| match op {
                0 => b.set(7, &[1; 5]),
                1 => b.set_slice(5, &[8; 5]),
                _ => b.write_run(8, 3, |bytes| {
                    bytes[0] = 6;
                    panic!()
                }),
            })),
        ] {
            assert!(result.is_err())
        }
        assert_eq!(a.byte_len(), b.byte_len());
        assert_eq!(a.bytes(0, a.len()), b.bytes(0, b.len()));
        a.drain(|_, _| panic!());
        b.drain(|_, _| panic!());
    }
    std::panic::set_hook(hook);
    for cap in 1..=12 {
        for n in 0..=13 {
            let src = &b"abcdefghijklm"[..n];
            let mut dst = [77; 39];
            adapted_mirror::pieces(&mut dst, src, cap);
            for (i, &byte) in dst.iter().enumerate() {
                assert_eq!(byte, if n == 0 { 0 } else { src[i % n] });
            }
        }
    }
}

// Separate the two lazy zero allocations. Each run touches only the
// two pages on either side of the ABI boundary.
#[cfg(target_pointer_width = "64")]
fn large_probe() {
    macro_rules! boundary {
        ($ty:ty) => {{
            let mut m = <$ty>::of(4, vec![0; 4294967304]);
            let i = 1073741824;
            let charge = m.set_slice(i - 1, &[3, 4, 5, 6, 7, 8, 9, 10]);
            let before = m.get(i).to_vec();
            let mut calls = 0;
            let more = m.write_run(i, 2, |dst| {
                calls += 1;
                dst[6] = 11;
            });
            let mut runs = Vec::new();
            m.drain(|offset, bytes| runs.push((offset, bytes.to_owned())));
            m.truncate(i + 1);
            (
                charge,
                before,
                calls,
                more,
                runs,
                m.len(),
                m.byte_len(),
                m.get(i + 1).to_owned(),
            )
        }};
    }
    let stock = boundary!(mirror::Mirror);
    let adapted = boundary!(adapted_mirror::Mirror);
    assert_eq!(stock, adapted);
    eprintln!("4 GiB boundary {stock:?}");
}

// Exercise the same carrier with small loans so prefixes and unequal
// final pieces occur in native differential tests.
mod key_loans;
fn key_probe(i: usize, left: &[u8], right: &[u8]) {
    let mut names = [k::RcStorageKey::default()];
    let mut data = [0u8; 68];
    let held = &mut data[..left.len()];
    key_loans::retain(&mut names, 0, held, 0, 1, 1, 3, left);
    assert_eq!(held, left);
    let first = order::Entry((0, owner(1, 1, 3, left), 0), 3);
    let second = order::Entry((0, owner(1, 1, 3, right), 0), 4);
    let cmp = key_loans::candidate(&names[0], held, 0, 1, 1, 3, right);
    assert_eq!(
        cmp,
        first.cmp(&second) as i32,
        "candidate {i} {left:x?} {right:x?}"
    );
    let p = (i % 3) as u16;
    let q = ((i + 1) % 3) as u16;
    let a = order::Entry((0, first.0.1, p), 3);
    let b = order::Entry((0, second.0.1, q), 4);
    let cmp = key_loans::compare(0, 1, 1, 3, left, p as u32, 0, 1, 1, 3, right, q as u32);
    assert_eq!(cmp, a.cmp(&b) as i32, "compare {i} {left:x?} {right:x?}");
}
