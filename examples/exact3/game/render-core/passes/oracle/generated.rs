#![allow(unused_variables, dead_code, unexpected_cfgs)]
include!("original.rs");
mod k {
    include!("abi/unit.rs");
}

fn sample(i: usize) -> u32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    match i % 16 {
        0 => 0,
        1 => 0x80000000,
        2 => 0x7f800000,
        3 => 0xff800000,
        4 => 0x7fc00000,
        5 => 1,
        6 => 0x80000001,
        _ => (x & 0x807fffff) | 0x3f000000,
    }
}
fn main() {
    let n = std::env::args()
        .nth(1)
        .map(|v| v.parse::<usize>().unwrap())
        .unwrap_or(1_000_000);
    let mut partitions = 0;
    let mut indices = 0;
    let mut depth = 0;
    for i in 0..n {
        let header = k::RcRegistrationState {
            renderer: 9,
            owner: 0,
            flags: 0,
        };
        let mask = (i as u32).wrapping_mul(2654435761);
        let flags: [bool; 32] = std::array::from_fn(|j| mask & (1 << j) != 0);
        let rows = flags.map(|v| k::RcCheckedBatch {
            deferred: v as u8,
            ..Default::default()
        });
        let mut ids = [0; 32];
        let len = i % 33;
        let (order, immediate) = partition_trials::order(&flags[..len]);
        assert_eq!(
            k::rc_phase_partition(header, 9, 0, &rows[..len], &mut ids).unwrap() as usize,
            immediate,
            "split {i}"
        );
        assert_eq!(&ids[..len], order, "order {i}");
        partitions += 1;
        let mut a = [0u32; 16];
        a[10] = 1f32.to_bits();
        a[15] = 1f32.to_bits();
        let mut ends = [1f32.to_bits(); 6];
        let mut t = 0.375f32.to_bits();
        let lane = (i / 16) % 23;
        let word = sample(i);
        match lane {
            0..=15 => a[lane] = word,
            16..=21 => ends[lane - 16] = word,
            _ => t = word,
        }
        let pose = |j| Pose {
            translation: Vec3::new(
                f32::from_bits(ends[j]),
                f32::from_bits(ends[j + 1]),
                f32::from_bits(ends[j + 2]),
            ),
            ..Pose::IDENTITY
        };
        let (key, moving) = depth_key(&a.map(f32::from_bits), pose(0), pose(3), f32::from_bits(t));
        assert_eq!(
            k::rc_blended_depth(&a, &ends, t).unwrap(),
            u64::from(key) | ((moving as u64) << 32),
            "depth {i} lane {lane} {word:x}"
        );
        depth += 1;
        let mut b = a;
        if i & 512 != 0 {
            b[(i / 16) % 16] ^= 1;
        }
        let active = i & 64 != 0;
        let phase = sample(i + 3);
        let now = if i & 128 != 0 { t } else { phase };
        let tick = (i as u64) << 32;
        let stamp = k::RcMotion {
            active: active as u8,
            phase,
            tick,
        };
        let (x, y) = (i as u64, if i & 256 == 0 { i as u64 } else { u64::MAX });
        let row = |rev| k::RcDeferredKey {
            revision: rev,
            ..Default::default()
        };
        let expected = order_trials::matches(
            a.map(f32::from_bits),
            b.map(f32::from_bits),
            active.then_some((tick, f32::from_bits(phase))),
            tick,
            f32::from_bits(now),
            x,
            y,
        );
        assert_eq!(
            k::rc_order_matches(&a, &b, &stamp, tick, now, &[row(x)], &[row(y)]).unwrap(),
            expected,
            "order {i}"
        );
        indices += 1;
    }
    println!(r#"{{"partitions":{partitions},"indices":{indices},"depth":{depth}}}"#);
}
