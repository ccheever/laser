use crate::ah_trace::{emit, words};
fn narrow(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|x| x.to_le_bytes()).collect()
}
pub(crate) fn url_named(url: &str) -> String {
    let result = original_url_named(url);
    let s = url.as_bytes();
    if s.len() >= 8192 && s.chunks_exact(4096).all(|b| b == &s[..4096]) {
        let mut chunks = s.chunks_exact(4096);
        let first = chunks.next().unwrap();
        let mut data = ((s.len() / 4096) as u32).to_le_bytes().to_vec();
        data.extend(first);
        data.extend(chunks.remainder());
        emit(2, &data, result.as_bytes());
    } else {
        emit(1, s, result.as_bytes());
    }
    result
}
fn action(op: u32, x: [u64; 4], flags: u32) {
    emit(10 + op, &words(&x), &flags.to_le_bytes());
}
fn capture_resize(
    x: &[u32],
    call: u32,
    viewport: Viewport,
    edges: SafeAreaInsets,
    bottom: f32,
    gap: f32,
) {
    let mut y = vec![call];
    if call != 0 {
        y.extend(&loan::resize(viewport, edges, 0., None, false)[..7]);
        y.extend([bottom.to_bits(), gap.to_bits()]);
    }
    emit(3, &narrow(x), &narrow(&y));
}
pub(crate) fn fold_words(f: ViewportFold) -> Vec<u32> {
    let mut y = vec![
        f.posture as u32,
        f.cols as u32,
        f.rows as u32,
        f.separating as u32,
        f.hinge_x.to_bits(),
        f.hinge_w.to_bits(),
        f.hinge_y.to_bits(),
        f.hinge_h.to_bits(),
        f.segment_count as u32,
    ];
    for s in f.segments {
        y.extend([
            s.x.to_bits(),
            s.y.to_bits(),
            s.width.to_bits(),
            s.height.to_bits(),
        ]);
    }
    y
}
