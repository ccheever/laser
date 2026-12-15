// The observer executes the original private sync, deadline, report and
// payload paths. Handles are monotone tokens. All comparisons use the
// actual Rust operation, not a second implementation of the producer.
use exact_game_3d::{Emitter3D, ParticleBlend, ParticleShape, SpawnShape};
use exact_game_core::{
    math::{Pose, Quat, Vec2, Vec3},
    Camera, Entity, Lens, Owner, Tick, ViewId,
};
use exact_game_render_core::ViewMath;
type PayloadId = u32;
type PipelineId = u32;
struct Changes<'a>(&'a Owner, Option<&'a Emitter3D>, Vec3);
impl Changes<'_> {
    fn of<T>(&self) -> [(&Owner, Option<&Emitter3D>); 1] {
        [(self.0, self.1)]
    }
    fn pose(&self, _: &Owner) -> Pose {
        Pose {
            translation: self.2,
            ..Pose::IDENTITY
        }
    }
}
#[derive(Default)]
struct Draw {
    key: u64,
    payload: Option<u32>,
    count: u32,
    ordered: bool,
}
impl Draw {
    fn new(key: u64) -> Self {
        Self {
            key,
            ..Self::default()
        }
    }
    fn payload(mut self, p: u32) -> Self {
        self.payload = Some(p);
        self
    }
    fn count(mut self, n: u32) -> Self {
        self.count = n;
        self
    }
    fn ordered_by_pose(mut self, b: bool) -> Self {
        self.ordered = b;
        self
    }
}
struct Records<'a> {
    id: Option<ViewId>,
    last: Draw,
    op: u32,
    token: u32,
    bytes: &'a mut Vec<u8>,
}
impl Records<'_> {
    fn view(&self) -> Option<ViewId> {
        self.id
    }
    fn remove(&mut self, _: &Owner, _: u32) -> Option<Draw> {
        self.op = 1;
        None
    }
    fn free_payload(&self, _: u32) {
        unreachable!()
    }
    fn payload(&mut self, b: &[u8]) -> u32 {
        self.op = 3;
        self.bytes.extend(b);
        self.token
    }
    fn update_payload(&mut self, _: u32, b: &[u8]) {
        self.op = 4;
        self.bytes.extend(b)
    }
    fn set(&mut self, _: &Owner, _: u32, d: Draw) {
        self.last = d
    }
}
struct Posed<'a> {
    pose: Pose,
    payload: &'a [u8],
}
struct Placed([f32; 4], f32, [u8; 4]);
impl Placed {
    fn new(r: [f32; 4], d: f32) -> Self {
        Self(r, d, [0; 4])
    }
    fn tint(mut self, t: [u8; 4]) -> Self {
        self.2 = t;
        self
    }
}
include!("particle_source.rs");

fn pair(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}
fn write(name: &str, words: &[u32]) {
    std::fs::write(
        name,
        words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap();
}
fn emit(v: &mut Vec<u32>, e: &Emitter3D) {
    let first = v.len();
    v.push(e.count);
    v.extend(pair(e.start_tick));
    v.push(e.seed);
    v.extend([e.tick_hz, e.life[0], e.life[1]].map(f32::to_bits));
    let (tag, ext) = match e.spawn {
        SpawnShape::Point => (0, Vec3::ZERO),
        SpawnShape::Box(b) => (1, b),
        SpawnShape::Sphere(r) => (2, Vec3::new(r, 0., 0.)),
        SpawnShape::Cone(r) => (3, Vec3::new(r, 0., 0.)),
    };
    v.push(tag);
    v.extend(
        [
            e.velocity.x,
            e.velocity.y,
            e.velocity.z,
            e.velocity_spread,
            e.accel.x,
            e.accel.y,
            e.accel.z,
            e.drag,
            e.turbulence,
        ]
        .map(f32::to_bits),
    );
    v.extend(e.colour_start.map(f32::to_bits));
    v.extend(e.colour_end.map(f32::to_bits));
    v.extend([e.size[0], e.size[1], e.stretch].map(f32::to_bits));
    v.extend([
        e.shape as u32,
        e.blend as u32,
        e.looping as u32,
        e.world_space as u32,
        e.fade_in as u32,
    ]);
    v.extend([ext.x, ext.y, ext.z].map(f32::to_bits));
    assert_eq!(v.len() - first, 36);
}
fn main() {
    let mut values = vec![];
    let list = exact_game_3d::particles_list();
    values.extend(pair(list.id.0));
    values.extend(pair(list.looks[0].id));
    let mut inputs = vec![];
    for i in 0..64u32 {
        let n = [0, 1, 48, 64, 4095, 4096, 4097, u32::MAX][(i % 8) as usize];
        let start = [
            0,
            68,
            92,
            0x7fc12345ff800006,
            1 << 40,
            u64::MAX - 3,
            u64::MAX,
        ][(i % 7) as usize];
        let seed = 0xffffaaaa ^ i;
        let stream = i % 3 == 1;
        let mut e = if stream {
            Emitter3D::stream(n, seed)
        } else {
            Emitter3D::burst(n, start, seed)
        };
        let s = (i / 2) % 4;
        let blend = i % 2;
        let shape = (i / 3) % 4;
        let world = i % 5 == 0;
        values.extend([n, seed, stream as u32, s, blend, shape, world as u32, i % 3]);
        values.extend(pair(start));
        emit(&mut values, &e);
        let sh = match s {
            0 => SpawnShape::Point,
            1 => SpawnShape::Box(Vec3::new(2., 0.5, 2.)),
            2 => SpawnShape::Sphere(0.35),
            _ => SpawnShape::Cone(0.75),
        };
        let kind = [
            ParticleShape::SoftDisc,
            ParticleShape::Droplet,
            ParticleShape::Streak,
            ParticleShape::Sparkle,
        ][shape as usize];
        let mode = if blend == 0 {
            ParticleBlend::Alpha
        } else {
            ParticleBlend::Additive
        };
        let hi = [1., 0.4, f32::NAN][(i % 3) as usize];
        let tick = [10., 0., f32::NAN][(i % 3) as usize];
        e = e
            .life(0.6, hi)
            .spawn(sh)
            .velocity(Vec3::new(0.4, -6., 0.), 0.4)
            .accel(Vec3::new(1., -1.2, 3.))
            .drag(0.1)
            .turbulence(2.25)
            .colour([0.35, 0.5, 22000., -0.2], [12000., 16000., 22000., 0.])
            .size(0.04, 0.07)
            .stretch(7.)
            .shape(kind)
            .blend(mode)
            .world_space(world)
            .tick_hz(tick);
        emit(&mut values, &e);
        if i == 0 {
            e = Emitter3D::burst(8, 0, 1);
            e.tick_hz = 0.;
            e.life = [10., 10.];
        }
        if i == 1 {
            e = Emitter3D::burst(8, 13, 2);
            e.tick_hz = 1000.;
            e.life = [0., 0.];
        }
        if i == 2 {
            e = Emitter3D::burst(4, 66, 3);
            e.tick_hz = 1.;
            e.life = [1e30, 1e30];
        }
        if i == 3 {
            e = Emitter3D::burst(8, 68, 4).life(1., 1.).tick_hz(10.);
        }
        if i == 4 {
            e = Emitter3D::burst(8, 68, 5).life(5., 5.).tick_hz(10.);
        }
        if i == 5 {
            e = Emitter3D::stream(8, 6);
        }
        if i == 6 {
            e = Emitter3D::burst(8, 92, 8).life(1., 1.).tick_hz(10.);
        }
        if i == 7 {
            e = Emitter3D::burst(8, 92, 7).life(5., 5.).tick_hz(10.);
        }
        if i == 8 {
            e = Emitter3D::burst(8, 0, 1).life(2., 2.).tick_hz(10.);
        }
        if i == 9 {
            e = Emitter3D::burst(8, 0, 1).life(1., 1.).tick_hz(1.00001);
        }
        if i == 10 {
            e = Emitter3D::burst(8, 4, 6).life(1., 1.).tick_hz(1e11);
        }
        if i == 11 {
            e.count = 0;
        }
        if i == 12 {
            e.count = u32::MAX;
        }
        inputs.push((
            e,
            Vec3::new(
                i as f32 - 20.,
                i as f32 * 0.1,
                if i % 3 == 0 { 5. } else { -8. },
            ),
        ));
    }
    write("builders.bin", &values);
    let mut bad = inputs.clone();
    for i in 0..32 {
        let mut e = Emitter3D::burst(4, 0, 1);
        let mut p = Vec3::ZERO;
        match i {
            0 => p.x = f32::NAN,
            1 => p.y = f32::INFINITY,
            2 => p.z = f32::NEG_INFINITY,
            3 => e.spawn = SpawnShape::Box(Vec3::new(1., 2., -1.)),
            4 => e.spawn = SpawnShape::Box(Vec3::new(f32::NAN, 0., 0.)),
            5 => e.spawn = SpawnShape::Box(Vec3::new(0., -1., 2.)),
            6 => e.spawn = SpawnShape::Sphere(f32::NAN),
            7 => e.spawn = SpawnShape::Cone(-1.),
            8 => e.velocity.x = f32::NAN,
            9 => e.accel.y = f32::INFINITY,
            10 => e.velocity_spread = -1.,
            11 => e.drag = -0.1,
            12 => e.turbulence = -0.1,
            13 => e.colour_start[0] = f32::NAN,
            14 => e.colour_end[1] = f32::INFINITY,
            15 => e.colour_start[3] = f32::NAN,
            16 => e.colour_end[3] = f32::NEG_INFINITY,
            17 => e.size[0] = f32::NAN,
            18 => e.size[1] = -1.,
            19 => e.stretch = -1.,
            20 => e.life = [1., 0.],
            21 => e.life = [-1., 2.],
            22 => e.life[1] = f32::NAN,
            23 => e.tick_hz = -1.,
            24 => e.tick_hz = f32::INFINITY,
            25 => e.life[1] = f32::MAX,
            26 => e.life[0] = f32::NAN,
            27 => e.velocity.z = f32::NAN,
            28 => {
                e.looping = true;
                e.life = [1., 0.]
            }
            29 => {
                e.looping = true;
                e.tick_hz = f32::NAN
            }
            30 => {
                e.stretch = -1.;
                e.tick_hz = -1.;
                p.z = f32::NAN;
            }
            _ => {
                e.life = [1., 0.];
                e.tick_hz = -1.;
            }
        }
        bad.push((e, p));
    }
    std::panic::set_hook(Box::new(|_| {}));
    let mut records = vec![];
    for (e, p) in &bad {
        emit(&mut records, e);
        records.extend([p.x, p.y, p.z].map(f32::to_bits));
        let result = std::panic::catch_unwind(|| validate_emitter(e, *p));
        match result {
            Ok(value) => {
                records.extend([0, value.is_some() as u32]);
                records.extend(pair(value.map_or(0, |v| v.0)));
            }
            Err(error) => {
                let msg = error
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| error.downcast_ref::<&str>().copied())
                    .unwrap();
                let code = [
                    "emitter origin",
                    "SpawnShape::Box",
                    "spawn radius",
                    "kinematics",
                    "colour_start",
                    "size and stretch",
                    "life [",
                    "tick_hz",
                    "effective duration",
                ]
                .iter()
                .position(|s| msg.contains(s))
                .unwrap();
                records.extend([1 + code as u32, 0, 0, 0]);
            }
        }
        let data = encode(e, *p, e.count.clamp(1, 4096));
        records.extend(
            data.chunks_exact(4)
                .map(|s| u32::from_le_bytes(s.try_into().unwrap())),
        );
    }
    write("emitters.bin", &records);
    let mut reports = vec![];
    for (i, (e, p)) in inputs.iter().enumerate() {
        let i = i as u32;
        let lens = if i % 2 == 0 {
            Lens::orthographic(14.)
        } else {
            Lens::perspective(0.8, 0.1)
        };
        let cam = Camera::new(
            Pose {
                rotation: Quat::from_axis_angle(Vec3::Y, i as f32 * 0.03),
                ..Pose::IDENTITY
            },
            lens.with_shift(Vec2::new(0.15, 0.2)),
        );
        let v = ViewMath::of(&cam, [100 + i, 80 + i]);
        let posed = Posed {
            pose: Pose {
                translation: *p,
                ..Pose::IDENTITY
            },
            payload: &encode(e, *p, e.count.clamp(1, 4096)),
        };
        reports.extend(v.matrix().map(f32::to_bits));
        reports.extend(v.viewport());
        if let Some(placed) = place(posed, &v) {
            reports.push(0);
            reports.extend(placed.0.map(f32::to_bits));
            reports.extend([placed.1.to_bits(), u32::from_le_bytes(placed.2)]);
        } else {
            reports.extend([1, 0, 0, 0, 0, 0, 0]);
        }
    }
    write("placement.bin", &reports);
    let mut state = Particles3D::default();
    let mut changes = vec![];
    let mut x = 0x73adb584u32;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    };
    for i in 0..240u32 {
        let scope = if i < 12 { 0 } else { next() % 4 };
        let index = next() % 6;
        let value = next() % 64;
        let action = if i % 17 == 0 && scope != 0 {
            2
        } else if i % 5 == 3 {
            1
        } else {
            0
        };
        let id = (scope != 0).then_some(ViewId(scope));
        let owner = Owner::Entity(Entity {
            index,
            generation: 1,
        });
        let mut dst = vec![];
        let mut out = Records {
            id,
            last: Draw::default(),
            op: 0,
            token: i + 1,
            bytes: &mut dst,
        };
        let (e, p) = &inputs[value as usize];
        let before = state.live.len();
        if action == 2 {
            state.forget_view(ViewId(scope));
        } else {
            state.sync(&Changes(&owner, (action == 0).then_some(e), *p), &mut out);
        }
        let removed = before > state.live.len();
        changes.extend([
            scope,
            index,
            value,
            action,
            out.op + u32::from(removed && action == 1),
            out.last.count,
            out.last.ordered as u32,
            out.last.payload.unwrap_or(0),
        ]);
        changes.extend(pair(out.last.key));
        changes.extend(state.counts);
        for v in 0..5 {
            let end = state.until(ViewId(v));
            changes.push(end.is_some() as u32);
            changes.extend(pair(end.map_or(0, |v| v.0)));
        }
        changes.push(state.live.len() as u32);
        if action == 0 {
            assert_eq!(dst, encode(e, *p, e.count.clamp(1, 4096)));
        }
    }
    write("particle_rows.bin", &changes);
}
