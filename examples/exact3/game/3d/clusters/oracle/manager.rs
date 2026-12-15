// Only the callback arguments and return carriers are local. The actual
// registration, shader edits, projection and view reuse bodies are stock.
use exact_game_core::{
    data::Replaced,
    math::{Pose, Quat, Vec2, Vec3},
    Camera, Component, Lens,
};
use exact_game_render_core::ViewMath;
#[path = "original_text.rs"]
mod text;
struct Record {
    sort: u64,
    words: [u32; 2],
}
struct Posed {
    record: Record,
    pose: Pose,
}
struct Placed([f32; 4], f32, [u8; 4]);
impl Placed {
    fn new(bounds: [f32; 4], d: f32) -> Self {
        Self(bounds, d, [0; 4])
    }
    fn tint(mut self, t: [u8; 4]) -> Self {
        self.2 = t;
        self
    }
}
enum Stages {
    Fragment,
}
struct Registrar(Vec<u32>);
impl Registrar {
    fn look<T: Component>(&mut self) {
        let i = exact_game_3d::lamp_list()
            .looks
            .iter()
            .position(|x| x.id == T::ID)
            .unwrap();
        self.0.push(i as u32 + 1);
    }
    fn frame_buffer(&mut self, binding: u32, bytes: u64, _: Stages) {
        self.0.extend([binding, bytes.try_into().unwrap()]);
    }
}
struct Grid;
impl Grid {
    fn new() -> Self {
        Self
    }
}
struct At {
    view: ViewId,
}
#[derive(Default)]
struct Manager {
    views: Vec<(ViewId, Grid)>,
    seed: Option<ClusterFault>,
    work: ClusterWork,
}
struct Output(u64);
impl Output {
    fn records(&self) -> u64 {
        self.0
    }
}
include!("original_control.rs");
fn manager_data() {
    let mut register = Registrar(vec![CLASS as u32]);
    register_lights(&mut register);
    let mut bytes = register
        .0
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect::<Vec<_>>();
    for name in std::iter::once(exact_game_3d::lamp_list().name)
        .chain(exact_game_3d::lamp_list().looks.iter().map(|r| r.name))
    {
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend(name.as_bytes());
    }
    let mut owner = Manager::default();
    for (v, remove) in [
        (9, false),
        (1, false),
        (9, false),
        (u32::MAX, false),
        (1, true),
        (1, true),
        (u32::MAX, false),
        (9, true),
        (1, false),
        (u32::MAX, true),
        (1, true),
    ] {
        let view = ViewId(v);
        let slot = if remove {
            let i = owner.views.iter().position(|row| row.0 == view);
            forget_view(&mut owner, view);
            i.map_or(u32::MAX, |j| j as u32)
        } else {
            owner.view(&At { view }) as u32
        };
        bytes.extend(
            [v, remove as u32, slot, owner.views.len() as u32]
                .into_iter()
                .flat_map(u32::to_le_bytes),
        );
        for (id, _) in &owner.views {
            bytes.extend(id.0.to_le_bytes());
        }
    }
    for (tag, seed) in [
        None,
        Some(ClusterFault::EveryFrame),
        Some(ClusterFault::AdmitEveryFrame),
        Some(ClusterFault::Instances),
        Some(ClusterFault::TickPose),
        Some(ClusterFault::NoFalloff),
        Some(ClusterFault::NoCone),
        Some(ClusterFault::IntensitySquared),
    ]
    .into_iter()
    .enumerate()
    {
        owner.seed = seed;
        let delta = ClusterWork {
            visited: 1 + tag as u64,
            reached: 2,
            written: 3,
            bytes: 4,
            candidates: 5,
            allocations: 6,
            writes: 7,
        };
        owner.append(delta, &Output(17));
        let w = owner.work;
        bytes.extend(
            [
                w.visited,
                w.reached,
                w.written,
                w.bytes,
                w.candidates,
                w.allocations,
                w.writes,
            ]
            .into_iter()
            .flat_map(u64::to_le_bytes),
        );
    }
    std::fs::write("manager.bin", bytes).unwrap();
    let mut data = vec![];
    for i in 0..64 {
        let lens = if i % 2 == 0 {
            Lens::orthographic(14.)
        } else {
            Lens::perspective(0.8, 0.1)
        };
        let camera = Camera::new(
            Pose {
                rotation: Quat::from_axis_angle(Vec3::Y, i as f32 * 0.03),
                ..Pose::IDENTITY
            },
            lens.with_shift(Vec2::new(0.15, 0.2)),
        );
        let v = ViewMath::of(&camera, [100 + i, 80 + i]);
        let t = Vec3::new(
            i as f32 - 20.,
            i as f32 * 0.1,
            if i % 3 == 0 { 5. } else { -8. },
        );
        let class = if i % 7 == 0 { 126 } else { 127 };
        let tint = 0xffbc6430 + i;
        let p = Posed {
            pose: Pose {
                translation: t,
                ..Pose::IDENTITY
            },
            record: Record {
                sort: (class as u64) << 56 | i as u64,
                words: [tint, 0],
            },
        };
        data.extend(v.matrix().map(f32::to_bits));
        data.extend(v.viewport());
        data.extend([t.x, t.y, t.z].map(f32::to_bits));
        data.extend([class, tint]);
        if let Some(result) = report_light(&p, &v) {
            data.push(0);
            data.extend(result.0.map(f32::to_bits));
            data.extend([result.1.to_bits(), u32::from_le_bytes(result.2)]);
        } else {
            data.extend([1, 0, 0, 0, 0, 0, 0]);
        }
    }
    std::fs::write(
        "reports.bin",
        data.into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let local = crate::text::shader!("clusters.wgsl");
    let mut shaders = (local.len() as u32).to_le_bytes().to_vec();
    shaders.extend(local.as_bytes());
    for seed in [
        None,
        Some(ClusterFault::NoFalloff),
        Some(ClusterFault::NoCone),
        Some(ClusterFault::IntensitySquared),
    ] {
        owner.seed = seed;
        for src in ["", "// π\nvar c = m[1].rgb;\nvar c = m[1].rgb;\n"] {
            let mut answer = src.to_owned();
            lamp_shader(&owner, &mut answer);
            for s in [src, answer.as_str()] {
                shaders.extend((s.len() as u32).to_le_bytes());
                shaders.extend(s.as_bytes());
            }
        }
    }
    std::fs::write("local_shader.bin", shaders).unwrap();
}
