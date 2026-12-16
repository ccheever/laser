use crate::ah_k as k;
pub(crate) fn url_named(url: &str) -> String {
    let mut buf = [0; 65];
    let mut n = 0;
    let mut rest = url.as_bytes();
    loop {
        let (chunk, tail) = rest.split_at(rest.len().min(u32::MAX as usize));
        n = k::ah_window_url_named(chunk, n, tail.is_empty(), &mut buf).unwrap();
        if tail.is_empty() || n >= 256 { break; }
        rest = tail;
    }
    String::from_utf8(buf[..(n - 256) as usize].to_vec()).unwrap()
}
fn action(op: u32, x: [u64; 4]) -> u32 {
    k::ah_window_actions(op, &x).unwrap()
}
fn fold_words(x: &[u32]) -> ViewportFold {
    let mut y = [0; 25];
    assert!(k::ah_window_set_viewport_fold(x, &mut y).unwrap());
    let f = |i: usize| f32::from_bits(y[i]);
    ViewportFold {
        posture: y[0] as u8,
        cols: y[1] as u8,
        rows: y[2] as u8,
        separating: y[3] != 0,
        hinge_x: f(4),
        hinge_w: f(5),
        hinge_y: f(6),
        hinge_h: f(7),
        segment_count: y[8] as u8,
        segments: std::array::from_fn(|i| {
            SegmentRect::new(f(9 + 4 * i), f(10 + 4 * i), f(11 + 4 * i), f(12 + 4 * i))
        }),
    }
}

fn boot_message(stage: u32, code: u32, text: &str, fix: &str) -> String {
    let mut dst = Vec::new();
    loop {
        let n = k::ah_window_error(&mut dst, stage, code, text.as_bytes(), fix.as_bytes()).unwrap();
        assert!(n <= u32::MAX as u64);
        if n as usize == dst.len() {
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n as usize, 0);
    }
}
