use super::*;
use painter_types::SparseStripMask;

pub fn path_words(path: &Path, t: Transform) -> Vec<u32> {
    let mut words = t.0.map(f32::to_bits).to_vec();
    let z = [0.; 2];
    for verb in path.verbs() {
        let (tag, a, b, c) = match *verb {
            PathVerb::Move(p) => (0, p, z, z),
            PathVerb::Line(p) => (1, p, z, z),
            PathVerb::Quad(a, b) => (2, a, b, z),
            PathVerb::Cubic(a, b, c) => (3, a, b, c),
            PathVerb::QuarterArc(a, b, c) => (4, a, b, c),
            PathVerb::Close => (5, z, z, z),
        };
        words.push(tag);
        for p in [a, b, c] {
            words.extend(p.map(f32::to_bits));
        }
    }
    words
}

pub fn contour_words(cs: &[Contour]) -> Vec<u32> {
    let mut words = vec![];
    for c in cs {
        words.extend([c.points.len() as u32, c.closed as u32]);
        for p in &c.points {
            words.extend(p.map(f32::to_bits));
        }
    }
    words
}

pub fn stroke_words(cs: &[Contour], style: StrokeStyle, t: Transform) -> Vec<u32> {
    let mut words = t.0.map(f32::to_bits).to_vec();
    words.extend([
        style.width.to_bits(),
        style.cap as u32,
        style.join as u32,
        style.miter_limit.to_bits(),
    ]);
    words.extend(contour_words(cs));
    words
}

pub fn mask_words(mask: &SparseStripMask) -> Vec<u32> {
    let stats = &mask.stats;
    let mut dst = vec![];
    for value in [
        stats.edge_tiles_visited,
        stats.atlas_bytes_written,
        stats.solid_spans_emitted,
        stats.masked_spans_emitted,
        stats.blur_samples,
    ] {
        dst.extend([value as u32, (value >> 32) as u32]);
    }
    for s in &mask.spans {
        dst.extend([s.x, s.y, s.width, s.bytes.len() as u32]);
        dst.extend(s.bytes.iter().copied().map(u32::from));
    }
    dst
}

pub fn state_words(state: &ClipState) -> Vec<u32> {
    match state {
        ClipState::Unclipped => vec![0],
        ClipState::ScissorRect(r) => vec![1, r.x, r.y, r.width, r.height],
        ClipState::Mask(m) => {
            let mut words = vec![2];
            words.extend(mask_words(m));
            words
        }
    }
}
