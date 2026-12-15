use exact_game_math::{Pose, Quat, Vec3};
use std::hint::black_box;
include!(env!("POSE_ABI"));

type Row = [f32; 10];
fn rust(a: &Row, dst: &mut Row) {
    let pose = Pose {
        translation: Vec3::new(a[0], a[1], a[2]),
        rotation: Quat {
            x: a[3],
            y: a[4],
            z: a[5],
            w: a[6],
        },
        scale: Vec3::new(a[7], a[8], a[9]),
    }
    .admitted();
    let (t, q, s) = (pose.translation, pose.rotation, pose.scale);
    *dst = [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z];
}
fn laser(a: &Row, dst: &mut Row) {
    assert_eq!(
        gc_pose_admit(a, false, false, false, false, 0, dst)
            .unwrap()
            .count,
        0
    );
}
fn word(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn main() {
    let rows = std::fs::read("roots.bin").unwrap();
    let value = |b: &[u8]| {
        std::array::from_fn::<_, 10, _>(|i| {
            f32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
        })
    };
    let pairs: Vec<_> = rows
        .chunks_exact(88 * 4)
        .map(|r| (value(&r[8..]), value(&r[48..])))
        .collect();
    assert_eq!(pairs.len(), 101);
    let operation = match std::env::args().nth(1).unwrap().as_str() {
        "rust" => rust,
        "laser" => laser,
        _ => unreachable!(),
    };
    let mut result = [[0.; 10]; 101];
    let mut run = || {
        for ((a, _), dst) in pairs.iter().zip(result.iter_mut()) {
            operation(black_box(a), black_box(dst));
        }
    };
    for _ in 0..200 {
        run();
    }
    let start = std::time::Instant::now();
    for _ in 0..5000 {
        run();
    }
    let elapsed = start.elapsed().as_nanos();
    for ((_, expected), row) in pairs.into_iter().zip(result) {
        assert_eq!(expected.map(word), row.map(word));
    }
    println!("{elapsed}");
}
