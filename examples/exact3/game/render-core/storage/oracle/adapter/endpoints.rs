const NEGATIVE_INVALID: bool = cfg!(any(target_arch = "x86_64", target_arch = "x86"));
fn bits(pose: &Pose) -> [u32; 10] {
    let (t, q, s) = (pose.translation, pose.rotation, pose.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn pose_value(words: [u32; 10]) -> Pose {
    let [x, y, z, qx, qy, qz, qw, sx, sy, sz] = words.map(f32::from_bits);
    Pose {
        translation: Vec3::new(x, y, z),
        rotation: Quat {
            x: qx,
            y: qy,
            z: qz,
            w: qw,
        },
        scale: Vec3::new(sx, sy, sz),
    }
}
pub(crate) fn encode(pose: &Pose) -> [u8; POSE_BYTES] {
    let mut bytes = [0; POSE_BYTES];
    assert_eq!(k::rc_pose_encode(&bits(pose), &mut bytes).unwrap(), 1);
    bytes
}
#[cfg(target_arch = "wasm32")]
pub(crate) fn encode_run(values: &[exact_game_core::WorldPose], dst: &mut [u8]) {
    let mut words = [[0; 10]; 64];
    for (part, output) in values.chunks(64).zip(dst.chunks_mut(64 * POSE_BYTES)) {
        for (item, row) in part.iter().zip(&mut words) {
            *row = bits(&item.0);
        }
        let count = k::rc_pose_encode(words[..part.len()].as_flattened(), output).unwrap();
        assert_eq!(count as usize, part.len().min(output.len() / POSE_BYTES));
    }
}
pub(crate) fn decode(bytes: &[u8]) -> Pose {
    let mut dst = [0; 10];
    assert!(k::rc_pose_decode(bytes, &mut dst).unwrap());
    pose_value(dst)
}
fn admitted(pose: Pose) -> Pose {
    let mut dst = [0; 10];
    assert!(k::rc_pose_admit(&bits(&pose), NEGATIVE_INVALID, &mut dst).unwrap());
    pose_value(dst)
}
pub(crate) fn mix(before: Pose, now: Pose, phase: f32) -> Pose {
    let mut dst = [0; 10];
    assert!(k::rc_pose_mix(
        &bits(&before),
        &bits(&now),
        phase.to_bits(),
        NEGATIVE_INVALID,
        &mut dst
    )
    .unwrap());
    pose_value(dst)
}
