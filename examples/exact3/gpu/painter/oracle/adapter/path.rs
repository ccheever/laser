use crate::*;

pub fn output(mut call: impl FnMut(&mut [u32]) -> u64) -> Result<Vec<u32>, Exhausted> {
    let mut dst = vec![0; 128];
    let mut n = call(&mut dst);
    if n == u64::MAX {
        return Err(Exhausted);
    }
    if n > dst.len() as u64 {
        dst.resize(n as usize, 0);
        n = call(&mut dst);
        assert_eq!(n, dst.len() as u64);
    }
    dst.truncate(n as usize);
    Ok(dst)
}

pub fn contours(mut words: &[u32]) -> Vec<Contour> {
    let mut cs = vec![];
    while !words.is_empty() {
        let n = 2 + 2 * words[0] as usize;
        let points = words[2..n]
            .chunks_exact(2)
            .map(|p| [f32::from_bits(p[0]), f32::from_bits(p[1])])
            .collect();
        cs.push(Contour {
            points,
            closed: words[1] != 0,
        });
        words = &words[n..];
    }
    cs
}

pub fn flatten(
    path: &Path,
    t: Transform,
    device: bool,
    left: &mut Allowance,
) -> Result<Vec<Contour>, Exhausted> {
    let src = crate::pack::path_words(path, t);
    let mut credit = [left.0 as u64];
    let result = output(|dst| gp_k::gp_path(&src, device, &mut credit, dst).unwrap());
    left.0 = credit[0] as usize;
    result.map(|words| contours(&words))
}

pub fn mask(words: &[u32]) -> SparseStripMask {
    let count = |i: usize| u64::from(words[i]) + (u64::from(words[i + 1]) << 32);
    let stats = RasterStats {
        edge_tiles_visited: count(0),
        atlas_bytes_written: count(2),
        solid_spans_emitted: count(4),
        masked_spans_emitted: count(6),
        blur_samples: count(8),
    };
    let mut rest = &words[10..];
    let mut spans = vec![];
    while !rest.is_empty() {
        let n = 4 + rest[3] as usize;
        let bytes = rest[4..n].iter().map(|&v| v as u8).collect();
        spans.push(RowSpan {
            x: rest[0],
            y: rest[1],
            width: rest[2],
            bytes,
        });
        rest = &rest[n..];
    }
    SparseStripMask { spans, stats }
}

pub fn clip(shape: &SparseStripMask, other: &[u32], mode: u32) -> SparseStripMask {
    let words = crate::pack::mask_words(shape);
    let dst =
        output(|dst| gp_k::gp_clip(&words, other, mode, cfg!(debug_assertions), dst).unwrap())
            .unwrap();
    mask(&dst)
}

pub fn state(words: &[u32]) -> ClipState {
    match words[0] {
        0 => ClipState::Unclipped,
        1 => ClipState::ScissorRect(exact_gpu_device::Rect {
            x: words[1],
            y: words[2],
            width: words[3],
            height: words[4],
        }),
        2 => ClipState::Mask(std::rc::Rc::new(mask(&words[1..]))),
        _ => unreachable!(),
    }
}

// Keep the last representable u32 loan available when geometric
// growth would overshoot it. A retry must always make progress.
pub fn next_words(old: usize, extra: usize) -> usize {
    let next = old.saturating_mul(2).saturating_add(extra).min(u32::MAX as usize);
    assert!(next > old, "word loan exhausted");
    next
}
