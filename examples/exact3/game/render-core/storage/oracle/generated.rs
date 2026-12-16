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
        let a = order::Entry((0, owner(t, aa, ab, key), 0), 3);
        let b = order::Entry((0, owner(u, ba, bb, other), 0), 5);
        let cmp = k::rc_order_cmp(0, t, aa, ab, key, 0, 0, u, ba, bb, other, 0).unwrap();
        assert_eq!(cmp, a.cmp(&b) as i32, "order {i} {a:?} {b:?}");
        n += 1;
    }
    println!("{n}");
    assert_eq!(mismatches, [0, 0]);
}
