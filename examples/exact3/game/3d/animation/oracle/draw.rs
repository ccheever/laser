use exact_game_asset::animation::AnimatedModel;
use exact_game_asset::skeleton::Matrix;
use exact_game_core::data::{self, Replaced};
use exact_game_core::math::{Pose, Vec3};
use exact_game_core::{Camera, Lens};
use exact_game_render_core::{Placed, ViewMath};
include!("draw_body.rs");

pub fn sample(dst: &mut Vec<u8>, raw: &[u8], rows: &[Matrix]) {
    dst.extend((raw.len() as u32).to_le_bytes());
    dst.extend(raw);
    dst.extend((rows.len() as u32).to_le_bytes());
    for row in rows {
        for v in row.0.into_iter().flatten() {
            dst.extend(v.to_le_bytes());
        }
    }
    for (lens, z) in [
        (Lens::orthographic(4.), -3.),
        (Lens::perspective(1.1, 0.1), -6.),
        (Lens::perspective(1.1, 0.1), 6.),
    ] {
        let view = ViewMath::of(&Camera::new(Pose::IDENTITY, lens), [427, 239]);
        let mut world = Matrix::IDENTITY;
        world.0[0][3] = 0.15;
        world.0[2][3] = z;
        for v in world.0.into_iter().flatten() {
            dst.extend(v.to_le_bytes());
        }
        for f in view.matrix() {
            dst.extend(f.to_le_bytes());
        }
        for n in view.viewport() {
            dst.extend(n.to_le_bytes());
        }
        let m = AnimatedModel::read(raw).unwrap();
        let hit = report(m, 0, rows, &view, world).unwrap();
        dst.extend((hit.is_none() as u32).to_le_bytes());
        if let Some(p) = hit {
            for f in p.rect {
                dst.extend(f.to_le_bytes());
            }
            dst.extend(p.depth.to_le_bytes());
        } else {
            dst.extend([0; 20]);
        }
    }
}

pub fn shaders() {
    let mut src = crate::text::shader!("lit.wgsl").to_owned();
    material_text(&mut src);
    let mut dst = src.clone();
    text(&mut dst);
    let deform = crate::text::shader!("animate.wgsl");
    let mut out = Vec::new();
    for s in [src.as_str(), deform, dst.as_str()] {
        out.extend((s.len() as u32).to_le_bytes());
        out.extend(s.as_bytes());
    }
    std::fs::write("expanded.bin", out).unwrap();
}
