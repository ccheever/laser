use exact_game_core::math::{Pose, Quat, Vec3};
fn endpoint(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
}
fn interpolate(before: Pose, now: Pose, phase: f32, tick: bool, out: &mut FrameData<'_>) -> Pose {
    let mut pair = [0; 20];
    pair[..10].copy_from_slice(&endpoint(before));
    pair[10..].copy_from_slice(&endpoint(now));
    let mut result = [0; 10];
    match g3_native::g3_lamp_pose(&pair, phase.to_bits(), tick, &mut result).unwrap() {
        1 => {}
        2 => out.moving(),
        _ => unreachable!(),
    }
    let p = result.map(f32::from_bits);
    Pose {
        translation: Vec3::new(p[0], p[1], p[2]),
        rotation: Quat {
            x: p[3],
            y: p[4],
            z: p[5],
            w: p[6],
        },
        scale: Vec3::new(p[7], p[8], p[9]),
    }
}
fn placed_light(
    light: Light,
    socket: Option<Option<exact_game_asset::skeleton::Matrix>>,
) -> Option<Light> {
    let mut matrix = [0; 12];
    let tag = match socket {
        None => 0,
        Some(None) => 1,
        Some(Some(m)) => {
            for (i, v) in m.0.iter().flatten().enumerate() {
                matrix[i] = v.to_bits();
            }
            2
        }
    };
    let mut row = light.data.map(f32::to_bits);
    match g3_native::g3_lamp_socket(tag, &matrix, &mut row).unwrap() {
        1 => Some(Light {
            data: row.map(f32::from_bits),
        }),
        2 => None,
        _ => unreachable!(),
    }
}
macro_rules! frame_light {
    ($light:expr) => {
        $light
    };
    ($light:expr, $socket:ident, $scope:expr, $owner:expr) => {{
        let Some(row) = placed_light($light, $socket($scope, $owner)) else {
            continue;
        };
        row
    }};
}
