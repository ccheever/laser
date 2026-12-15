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
        let cone = if i % 3 == 0 { [-1., -1.] } else { [0.35, 0.95] };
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
fn main() {
    projection_data();
}
