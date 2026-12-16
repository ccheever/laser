include!("bindings/motion.rs");
use exact_game_core::math::{Pose, Quat, Vec3};

fn pose(words: [u32; 10]) -> Pose {
    let [x, y, z, a, b, c, d, s, t, u] = words.map(f32::from_bits);
    Pose {
        translation: Vec3::new(x, y, z),
        rotation: Quat {
            x: a,
            y: b,
            z: c,
            w: d,
        },
        scale: Vec3::new(s, t, u),
    }
}
fn main() {
    let n: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut session = host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut seed = 0xe1092d73u32;
    let mut seen = Vec::new();
    let mut count = 0;
    let edge = [
        0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00007, 1, 0x80000001, 0x7f800001, 0x3f800000,
    ];
    for i in 0..n {
        let mut old = [0u32; 10];
        for word in &mut old {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *word = seed;
        }
        let field = (i % 10) as usize;
        let j = (i / 10 % 9) as usize;
        old[field] = edge[j];
        let mut now = old;
        match i / 90 % 3 {
            0 => (),
            1 => now[field] = edge[(j + 1) % 9],
            _ => now[field] ^= 0x80000000,
        }
        let broken = i & 1 == 1;
        let equal = pose(old) == pose(now);
        let expected = if !equal {
            1
        } else if broken {
            2
        } else {
            0
        };
        assert_eq!(
            session.compare(0, &old, &now, broken).unwrap(),
            expected,
            "step {i} {old:?} {now:?}"
        );
        let (present, gone, keep) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
        let write = match present.then_some(()).filter(|_| !gone) {
            Some(()) => 2,
            None if keep => 0,
            None => 1,
        };
        assert_eq!(
            session.place(0, present, gone, keep).unwrap(),
            write,
            "step {i}"
        );
        let probe = i & 32 != 0;
        if i % 32 == 0 {
            seen.clear();
            assert!(session.begin(0, probe).unwrap());
        }
        assert!(session.record_mover(0, seed).unwrap());
        if probe {
            seen.push(seed);
        }
        let at = seed % 33;
        assert_eq!(
            session.probe(0, at).unwrap(),
            seen.get(at as usize).copied().map_or(1u64 << 32, u64::from),
            "step {i}"
        );
        count += 1;
    }
    println!("{{\"pose_pairs\":{count},\"places\":{count},\"movers\":{count}}}");
}
