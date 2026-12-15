use crate::gpu_blur::*;
use exact_gpu_device::Rect;
use std::collections::VecDeque;

fn source(tag: u32) -> HaloSource {
    match tag {
        0 => HaloSource::Canvas,
        1 => HaloSource::RowHalo,
        2 => HaloSource::ColHalo,
        3 => HaloSource::StripeHalo,
        _ => unreachable!(),
    }
}

fn rect(words: &[u32]) -> Rect {
    Rect {
        x: words[0],
        y: words[1],
        width: words[2],
        height: words[3],
    }
}

pub fn plan(op: &BlurOp<'_>, w: u32, h: u32) -> VecDeque<BlurTile> {
    let mut src = vec![w, h];
    for r in [&op.region, &op.scissor] {
        src.extend([r.x, r.y, r.width, r.height]);
    }
    src.push(op.sigma.to_bits());
    if let Some(mask) = op.clip_mask {
        src.extend(crate::pack::mask_words(mask));
    }
    let words = crate::adapter::output(|dst| gp_k::gp_plan_tiles(&src, dst).unwrap()).unwrap();
    let mut rest = words.as_slice();
    let mut tiles = VecDeque::new();
    let (radius, weights) = gaussian_weights(op.sigma);
    while !rest.is_empty() {
        let a = 11 + rest[8] as usize * 7;
        let b = a + rest[9] as usize * 7;
        let c = b + rest[10] as usize;
        let assemble = rest[11..a]
            .chunks_exact(7)
            .map(|v| HaloCopy {
                source: source(v[0]),
                src_rect: rect(&v[1..]),
                dst_x: v[5],
                dst_y: v[6],
            })
            .collect();
        let saves = rest[a..b]
            .chunks_exact(7)
            .map(|v| HaloSave {
                target: source(v[0]),
                src_rect: rect(&v[1..]),
                dst_x: v[5],
                dst_y: v[6],
            })
            .collect();
        let clip_mask = (c > b).then(|| rest[b..c].iter().map(|&v| v as u8).collect());
        tiles.push_back(BlurTile {
            assemble,
            saves,
            halo_size: [rest[4], rest[5]],
            interior: rect(rest),
            scissor: rect(rest),
            halo_left: rest[6],
            halo_top: rest[7],
            radius,
            weights,
            tint: op.tint,
            clip_mask,
        });
        rest = &rest[c..];
    }
    tiles
}
