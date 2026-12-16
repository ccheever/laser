use super::vector;
use crate::private_tiles::*;
use exact_gpu_device::Rect;

pub fn cases() {
    for sigma in [0.5f32, 1., 2.5, 6., 12., 40., 0.0, -0.75, 0.125, 8., 11., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let (radius, ws) = gaussian_weights(sigma);
        let mut dst = vec![radius];
        dst.extend(ws.map(f32::to_bits));
        vector(8, &[sigma.to_bits()], 0, 0, Some(dst));
    }
    for (w, h, x, y, width, height, sigma) in [
        (200, 180, 8, 12, 170, 150, 6.0f32),
        (1280, 260, 16, 20, 1200, 220, 11.),
        (2200, 180, 10, 12, 2150, 150, 8.),
        (1280, 180, 0, 0, 1280, 180, 5.),
        (23, 22, 10, 5, 50, 40, 0.),
        (1026, 1200, 0, 3, 1025, 1197, 0.25),
    ] {
        let op = BlurOp {
            region: Rect {
                x,
                y,
                width,
                height,
            },
            sigma,
            tint: None,
            scissor: Rect {
                x: 0,
                y: 0,
                width: w,
                height: h,
            },
            clip_mask: None,
        };
        let src = [w, h, x, y, width, height, 0, 0, w, h, sigma.to_bits()];
        let mut dst = vec![];
        for tile in plan_tiles(&op, w, h) {
            let r = tile.interior;
            dst.extend([
                r.x,
                r.y,
                r.width,
                r.height,
                tile.halo_size[0],
                tile.halo_size[1],
                tile.halo_left,
                tile.halo_top,
                tile.assemble.len() as u32,
                tile.saves.len() as u32,
                0,
            ]);
            for copy in tile.assemble {
                let r = copy.src_rect;
                dst.extend([
                    copy.source as u32,
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    copy.dst_x,
                    copy.dst_y,
                ]);
            }
            for save in tile.saves {
                let r = save.src_rect;
                dst.extend([
                    save.target as u32,
                    r.x,
                    r.y,
                    r.width,
                    r.height,
                    save.dst_x,
                    save.dst_y,
                ]);
            }
        }
        vector(9, &src, 0, 0, Some(dst));
    }
    for mask in [None, Some((0x1234abcd, 77))] {
        let (r, ws) = gaussian_weights(1.75);
        let rect = [1.0f32, 2.0, 12.0, 12.0];
        let tint = [0.1f32, 0.9, 0.99, 0.4];
        let mut src = rect.map(f32::to_bits).to_vec();
        src.extend([90, 16, (-10i32) as u32, 5, 15, 12, r, 1]);
        src.extend(tint.map(f32::to_bits));
        src.extend(ws.map(f32::to_bits));
        let (o, w) = mask.unwrap_or_default();
        src.extend([o, w, mask.is_some() as u32]);
        let answer =
            encode_blur_uniform(rect, [90, 16], [-10, 5], [15, 12], r, Some(tint), &ws, mask);
        vector(
            10,
            &src,
            0,
            0,
            Some(
                answer
                    .chunks_exact(4)
                    .map(|p| u32::from_le_bytes(p.try_into().unwrap()))
                    .collect(),
            ),
        );
    }
}
