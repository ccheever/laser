use gd_native::lanes::ffi as k;

fn lane_line(line: GridLine) -> (u32, i64) {
    match line {
        GridLine::Auto => (0, 0),
        GridLine::Line(n) => (1, n.into()),
        GridLine::Span(n) => (2, n.into()),
    }
}

pub(crate) fn resolve_lane_span(s: &BoxStyle, axis: usize, count: usize) -> (Option<usize>, usize) {
    let [(a, x), (b, y)] = s.grid_item.placement[axis].map(lane_line);
    let result = k::gd_lane_lines(a, x, b, y, count.try_into().unwrap()).unwrap();
    (
        (result as u32 as usize).checked_sub(1),
        (result >> 32) as usize,
    )
}

pub(crate) fn pick_lane(
    running: &[i64],
    occupied: impl Fn(usize) -> bool,
    cursor: usize,
    explicit: Option<usize>,
    span: usize,
    gap: i64,
    tolerance: i64,
    infinite: bool,
) -> (usize, i64) {
    let mut flags = [0u8; MAX_GRID_TRACKS];
    let used = &mut flags[..running.len()];
    for (i, flag) in used.iter_mut().enumerate() {
        *flag = occupied(i) as u8;
    }
    let mut position = [0];
    let code = explicit.map_or(0, |s| s as u32 + 1);
    let choice = k::gd_waterfall_pick(
        running,
        used,
        cursor as u32,
        code,
        span as u32,
        gap,
        tolerance,
        infinite as u32,
        &mut position,
    )
    .unwrap();
    assert_ne!(choice, 0);
    ((choice - 1) as usize, position[0])
}
