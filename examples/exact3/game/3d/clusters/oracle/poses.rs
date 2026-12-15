use exact_game_asset::skeleton::Matrix;
use exact_game_core::math::Lerp;
struct When {
    phase: f32,
}
struct Motion(bool);
impl Motion {
    fn moving(&mut self) {
        self.0 = true;
    }
}
#[derive(PartialEq)]
enum ClusterFault {
    TickPose,
}
struct Harness {
    seed: Option<ClusterFault>,
}
include!("original_pose.rs");

fn pose_data() {
    let mut data = vec![];
    let mut seed = 0xb928_041cu32;
    let mut num = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216. * 2. - 1.
    };
    let mut gen = || Pose {
        translation: Vec3::new(num(), num(), num()) * 32.,
        rotation: Quat::from_axis_angle(Vec3::Y, num() * 6.),
        scale: Vec3::new(num(), num(), num()),
    };
    let pack = |p: Pose| {
        let (t, q, s) = (p.translation, p.rotation, p.scale);
        [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits)
    };
    for i in 0..96 {
        let before = if i < 4 { Pose::IDENTITY } else { gen() };
        let now = if i % 7 == 0 { before } else { gen() };
        let phase = [0., 0.25, 0.5, 1.][i % 4];
        let tick = i % 5 == 0;
        let h = Harness {
            seed: tick.then_some(ClusterFault::TickPose),
        };
        let mut out = Motion(false);
        let p = h.interpolate(before, now, &When { phase }, &mut out);
        let lamp = Lamp::new([1., 0.5, 0.25], 2., 4.);
        let light = Light::new(lamp, [-1.; 2], p);
        let m = if i == 2 {
            Matrix([[0.; 4]; 3])
        } else if i == 5 {
            Matrix::IDENTITY
        } else {
            Matrix::of(gen())
        };
        let response = match i % 3 {
            0 => None,
            1 => Some(None),
            _ => Some(Some(m)),
        };
        let socket = |_: (), _: ()| response;
        let mut placed = None;
        for _ in 0..1 {
            placed = Some(frame_light!(light, socket, (), ()));
        }
        data.extend(pack(before));
        data.extend(pack(now));
        data.extend([phase.to_bits(), tick as u32, out.0 as u32 + 1]);
        data.extend(pack(p));
        data.extend(light.data.map(f32::to_bits));
        data.push((i % 3) as u32);
        data.extend(m.0.into_iter().flatten().map(f32::to_bits));
        data.push(if placed.is_some() { 1 } else { 2 });
        data.extend(placed.unwrap_or(light).data.map(f32::to_bits));
    }
    assert_eq!(data.len(), 96 * 79);
    std::fs::write(
        "poses.bin",
        data.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
