// Canonical 34-word projection from the unmodified core-data provider.
use exact_core::layout_seam::{LayoutEnv, SegmentRect, ViewportFold};
use exact_core_data::viewport::Sample;

fn encode(points: [f32;2], safe: [f32;4], keyboard: f32, prefs: u32, ios: Option<bool>, fold: ViewportFold) -> [u32;34] {
    let mut dst = [0;34];
    dst[..2].copy_from_slice(&points.map(f32::to_bits));
    dst[2..6].copy_from_slice(&safe.map(f32::to_bits));
    dst[6..13].copy_from_slice(&[keyboard.to_bits(), prefs, fold.posture.into(), fold.cols.into(),
        fold.rows.into(), ios.map_or(0, |v| 1 + u32::from(v)), fold.segment_count.into()]);
    for (row, rect) in dst[13..29].chunks_exact_mut(4).zip(fold.segments) {
        row.copy_from_slice(&[rect.x,rect.y,rect.width,rect.height].map(f32::to_bits));
    }
    dst[29] = fold.separating.into();
    dst[30..].copy_from_slice(&[fold.hinge_x,fold.hinge_w,fold.hinge_y,fold.hinge_h].map(f32::to_bits));
    dst
}

pub fn env_words(env: &LayoutEnv) -> [u32;34] {
    encode(env.viewport, env.safe_area, env.keyboard_height, 0, None, env.fold)
}

pub fn words(s: &Sample) -> [u32;34] {
    encode(s.points, s.safe_area, s.keyboard_height, s.preferences, s.ios_accessibility_text_size, s.fold)
}

pub fn decode(src: &[u32]) -> Sample {
    let f = |i:usize| f32::from_bits(src[i]);
    Sample {
        points: [f(0),f(1)], safe_area: [f(2),f(3),f(4),f(5)], keyboard_height:f(6), preferences:src[7],
        ios_accessibility_text_size: match src[11] {0=>None,1=>Some(false),2=>Some(true),_=>unreachable!()},
        fold: ViewportFold {
            posture:src[8] as u8, cols:src[9] as u8, rows:src[10] as u8,
            segment_count:src[12] as u8, separating:src[29]!=0,
            segments:core::array::from_fn(|i| SegmentRect::new(f(13+i*4),f(14+i*4),f(15+i*4),f(16+i*4))),
            hinge_x:f(30), hinge_w:f(31), hinge_y:f(32), hinge_h:f(33),
        },
    }
}
