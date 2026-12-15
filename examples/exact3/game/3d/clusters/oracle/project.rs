// Compile the pinned private Light and Projection implementations unchanged.
use exact_game_3d::Lamp;
use exact_game_core::{
    math::{powf, sqrt, tan, Pose, Quat, Vec2, Vec3},
    Camera, Lens,
};
use exact_game_render_core::ORTHOGRAPHIC_DEPTH;
// FrameAt is non-exhaustive. The unchanged projection reads only these fields.
struct FrameAt {
    camera: Camera,
    pixels: [u32; 2],
}
include!("original_grid.rs");

fn camera(at: &FrameAt) -> Vec<u32> {
    let lens = at.camera.lens;
    let mut w = match lens {
        Lens::Perspective { fov_y, near, .. } => vec![1, fov_y.to_bits(), near.to_bits()],
        Lens::Orthographic { height, .. } => vec![2, height.to_bits(), 0],
        _ => unreachable!(),
    };
    let h = lens.shift();
    w.extend([h.x.to_bits(), h.y.to_bits(), at.pixels[0], at.pixels[1]]);
    let t = at.camera.pose.translation;
    let q = at.camera.pose.rotation;
    let s = at.camera.pose.scale;
    w.extend([t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(f32::to_bits));
    w
}
fn frame(lens: Lens, pose: Pose, pixels: [u32; 2]) -> FrameAt {
    FrameAt {
        camera: Camera::new(pose, lens),
        pixels,
    }
}
fn projection_data() {
    let mut out = Vec::new();
    let mut seed = 0x76ca12cbu32;
    let mut pick = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..160 {
        let pixel = [13 + i * 3, 16 + i];
        let near = if i % 9 == 0 { 600. } else { 0.1 + pick() };
        let tagged = if i % 2 == 0 {
            Lens::perspective(0.5 + pick() * 1.8, near)
        } else {
            Lens::orthographic(1. + pick() * 30.)
        };
        let shift = Vec2::new(pick() - 0.5, pick() - 0.5);
        let pose = Pose {
            translation: Vec3::new(pick() * 15., pick() * -8., pick() * 4.),
            rotation: Quat::from_axis_angle(Vec3::Y, pick() * 2. - 1.),
            ..Pose::IDENTITY
        };
        let at = if i < 32 {
            frame(
                if i % 2 == 0 {
                    Lens::perspective(1., 1.)
                } else {
                    Lens::orthographic(2.)
                },
                Pose::IDENTITY,
                [64; 2],
            )
        } else {
            frame(tagged.with_shift(shift), pose, pixel)
        };
        let proj = Projection::new(&at);
        let position = match i {
            0 | 1 => Vec3::ZERO,
            2 => Vec3::new(0., 0., 1.),
            3 => Vec3::new(-2., 0., -1.),
            4 => Vec3::new(3., 0., -2.),
            5 => Vec3::new(2., 0., 0.),
            6 => Vec3::new(0., 0., -1001.),
            7 => Vec3::new(0., -2., 0.),
            8..=31 => Vec3::new(0., 0., -proj.ends[(i - 8) as usize]),
            _ => Vec3::new(pick() * 30. - 10., pick() * 12. - 8., pick() * 45. - 35.),
        };
        let a = Pose {
            translation: position,
            rotation: Quat::from_axis_angle(Vec3::X, pick() * 4. - 2.),
            ..Pose::IDENTITY
        };
        let range = if i < 8 {
            1.
        } else if i < 32 {
            0.25
        } else {
            0.1 + pick() * 40.
        };
        let l = Lamp::new([pick(), pick(), pick()], pick() * 64., range);
        let cone = if i == 1 {
            [0., 0.95]
        } else if i % 3 == 0 {
            [-1., -1.]
        } else {
            [0.35, 0.95]
        };
        let light = Light::new(l, cone, a);
        let b = proj.bounds(&light);
        let local = proj.in_view(light.position());
        let direction = at.camera.pose.rotation.inverse().rotate(Vec3::new(
            light.data[8],
            light.data[9],
            light.data[10],
        ));
        let mut cell = (pick() * CELLS as f32) as usize;
        if b != [0; 6] && i % 3 != 0 {
            cell = ((b[4] + b[5] - 1) / 2 * 9 + (b[2] + b[3] - 1) / 2) * 16 + (b[0] + b[1] - 1) / 2;
        }
        if i == 1 {
            cell = 12 * 144 + 4 * 16 + 11;
        }
        if i == 6 {
            cell = 23 * 144 + 4 * 16 + 7;
        }
        let splits = [0.1, 5., 20., 100.];
        let mut w = camera(&at);
        w.extend(
            l.colour
                .into_iter()
                .chain([
                    l.intensity,
                    l.range,
                    cone[0],
                    cone[1],
                    position.x,
                    position.y,
                    position.z,
                    a.rotation.x,
                    a.rotation.y,
                    a.rotation.z,
                    a.rotation.w,
                ])
                .chain(splits)
                .map(f32::to_bits),
        );
        w.push(cell as u32);
        w.extend(light.data.map(f32::to_bits));
        w.extend(
            proj.span
                .into_iter()
                .chain(proj.ends)
                .chain(proj.header(splits))
                .map(f32::to_bits),
        );
        w.extend(b.map(|v| v as u32));
        w.push(proj.score(cell, &light, local, direction).to_bits());
        assert_eq!(w.len(), 102);
        for word in w {
            out.extend(word.to_le_bytes());
        }
    }
    std::fs::write("projection.bin", out).unwrap();
}
include!("live.rs");
include!("poses.rs");
fn main() {
    if let Some(path) = std::env::args().nth(1) {
        return live(&path);
    }
    projection_data();
    grid_data();
    pose_data();
}

// The transport records the bytes requested by Grid, before any device
// coalescing. Zero runs are stored losslessly for compact K fixtures.
struct FrameData<'a> {
    commands: &'a mut Vec<u32>,
    payload: &'a mut Vec<u32>,
}
impl FrameData<'_> {
    fn write(&mut self, binding: u32, offset: u64, bytes: &[u8]) {
        assert_eq!(bytes.len() % 4, 0);
        self.commands.extend([
            binding,
            offset.try_into().unwrap(),
            (bytes.len() / 4) as u32,
        ]);
        self.payload.extend(
            bytes
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap())),
        );
    }
}
fn sample(i: usize) -> Light {
    let angle = if i % 4 == 0 { [0.1, 0.95] } else { [-1.; 2] };
    let lamp = Lamp::new([1., 0.8, 0.4], (i % 6 + 1) as f32, 0.34);
    let mut light = Light::new(
        lamp,
        angle,
        Pose {
            translation: Vec3::new(0.05, 0., -5.),
            ..Pose::IDENTITY
        },
    );
    light.data[13] = i as f32;
    light
}
fn grid_data() {
    let mut grid = Grid::new();
    let mut at = frame(Lens::perspective(1., 0.3), Pose::IDENTITY, [256, 144]);
    let mut lights = vec![];
    let mut splits = [0.; 4];
    let mut raw = vec![];
    let mut frames = 0u32;
    for i in 0..17 {
        match i {
            0 => {}
            1 => {
                lights.extend((0..18).map(sample));
                lights[16].data[7] = 0.;
                lights[17].data[7] = 0.;
            }
            2 => {}
            3 => splits = [0.3, 4., 20., 100.],
            4 => lights[0].data[0] = 2.2,
            5 => lights[2].data[7] = 12.,
            6 => lights.truncate(15),
            7 => lights[0] = sample(0),
            8 => at.camera.pose.translation.x = 0.1,
            9 => at.pixels = [128, 128],
            10 => at = frame(Lens::orthographic(12.), Pose::IDENTITY, [128, 128]),
            11 => lights.clear(),
            12 => lights.push(sample(5)),
            13 => lights[0].data[2] = 2000.,
            14 => lights.clear(),
            15 => splits = [0., 0.3, 4., 20.],
            16 => {}
            _ => unreachable!(),
        }
        let force = i == 0 || i == 12;
        let (mut commands, mut payload) = (Vec::new(), Vec::new());
        grid.update(
            &at,
            lights.clone(),
            splits,
            &mut FrameData {
                commands: &mut commands,
                payload: &mut payload,
            },
            force,
        );
        let w = grid.work;
        raw.extend(camera(&at));
        raw.extend(splits.map(f32::to_bits));
        raw.extend([force as u32, lights.len() as u32]);
        for l in &lights {
            raw.extend(l.data.map(f32::to_bits));
        }
        raw.extend(
            [
                w.visited,
                w.reached,
                w.written,
                w.bytes,
                w.candidates,
                w.allocations,
                w.writes,
            ]
            .map(|v| v as u32),
        );
        // Count overflow only for the cells included in this submission.
        let count = overflow(&grid, &commands);
        raw.extend([(commands.len() / 3) as u32, count]);
        raw.extend(commands);
        assert_eq!(w.bytes, payload.len() as u64 * 4);
        let mut k = 0;
        while k < payload.len() {
            let v = payload[k];
            raw.push(v);
            k += 1;
            if v == 0 {
                let begin = k - 1;
                while k < payload.len() && payload[k] == 0 {
                    k += 1;
                }
                raw.push((k - begin) as u32);
            }
        }
        frames += 1;
    }
    let mut bytes = frames.to_le_bytes().to_vec();
    bytes.extend(raw.into_iter().flat_map(u32::to_le_bytes));
    std::fs::write("grid.bin", bytes).unwrap();
    let mut samples = (0..33)
        .map(|i| {
            let mut row = sample(i);
            row.data[0] = if i % 5 == 0 { 40. } else { (i % 4) as f32 };
            row.data[2] = -((i % 7 + 2) as f32);
            row
        })
        .collect::<Vec<_>>();
    let mut order = camera(&at);
    order.extend(samples.iter().flat_map(|l| l.data.map(f32::to_bits)));
    nearest(&at, &mut samples);
    order.push(samples.len() as u32);
    order.extend(samples.iter().map(|l| l.data[13] as u32));
    std::fs::write(
        "nearest.bin",
        order
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

fn overflow(grid: &Grid, commands: &[u32]) -> u32 {
    commands
        .chunks_exact(3)
        .filter(|c| c[0] == 10 && c[1] >= 160)
        .map(|c| {
            let start = ((c[1] - 160) / 16) as usize;
            grid.cells[start..start + (c[2] / 4) as usize]
                .iter()
                .filter(|cell| cell.iter().map(|x| x.count_ones()).sum::<u32>() > 15)
                .count() as u32
        })
        .sum::<u32>()
}
