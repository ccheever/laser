use exact_core_layout::templates::{Breadth, Track};
use exact_kernel_style::style::grid::GridLine;

pub(crate) fn line(l: &GridLine) -> (u32, u32) {
    match l {
        GridLine::Auto => (0, 0),
        GridLine::Line(i) => (1, *i as u16 as u32),
        GridLine::Span(n) => (2, (*n).into()),
        GridLine::NamedLine(..) => (3, 0),
        GridLine::NamedSpan(..) => (4, 0),
    }
}
fn breadth(t: u32, v: u32) -> Breadth {
    let n = f32::from_bits(v);
    match t {
        0 => Breadth::Auto,
        1 => Breadth::MinContent,
        2 => Breadth::MaxContent,
        3 => Breadth::Px(n),
        4 => Breadth::Rem(n),
        5 => Breadth::Percent(v as i32),
        6 => Breadth::Fr(n),
        7 => Breadth::FitPx(n),
        8 => Breadth::FitRem(n),
        9 => Breadth::FitPercent(v as i32),
        _ => unreachable!(),
    }
}
pub(crate) fn tracks(css: &str) -> Option<Vec<Track>> {
    let mut rows = vec![0; 5 * exact_core::layout_seam::GRID_TRACK_LIMIT];
    let n = ffi::cl_tracks(css.as_bytes(), &mut rows).unwrap();
    if n == u32::MAX {
        return None;
    }
    Some(decode_tracks(&rows[..5 * n as usize]))
}

pub(crate) fn decode_tracks(rows: &[u32]) -> Vec<Track> {
    rows.chunks_exact(5)
        .map(|r| {
            let lo = breadth(r[1], r[2]);
            let hi = (r[3] != 10).then(|| breadth(r[3], r[4]));
            match r[0] {
                0 => Track::Size(lo),
                1 => Track::MinMax(lo, hi.unwrap()),
                2 => Track::AutoFill(lo, hi),
                3 => Track::AutoFit(lo, hi),
                _ => unreachable!(),
            }
        })
        .collect()
}
