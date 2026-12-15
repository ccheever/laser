
fn log_lane(values: &[u64]) {
    let mut row = format!("{}\t", values[0]);
    for value in values {
        for b in value.to_le_bytes() {
            use std::fmt::Write;
            write!(&mut row, "{:02x}", b).unwrap();
        }
    }
    println!("{row}");
}
pub(crate) fn pick_lane(
    running: &[i64], occupied: impl Fn(usize) -> bool, cursor: usize, explicit: Option<usize>,
    span: usize, gap: i64, tolerance: i64, infinite: bool,
) -> (usize, i64) {
    let result = stock_pick_lane(running, &occupied, cursor, explicit, span, gap, tolerance, infinite);
    let mut words = vec![1, cursor as u64, explicit.map_or(0, |s| s + 1) as u64, span as u64,
        gap as u64, tolerance as u64, infinite as u64, result.0 as u64, result.1 as u64];
    for (i, &pos) in running.iter().enumerate() {
        words.extend([pos as u64, occupied(i) as u64]);
    }
    log_lane(&words);
    result
}

fn encode_line(x: GridLine) -> [u64; 2] {
    match x {
        GridLine::Auto => [0, 0],
        GridLine::Line(n) => [1, n as u64],
        GridLine::Span(n) => [2, n as u64],
    }
}
pub(crate) fn resolve_lane_span(s: &BoxStyle, axis: usize, k: usize) -> (Option<usize>, usize) {
    let result = stock_resolve_lane_span(s, axis, k);
    let [a,b] = s.grid_item.placement[axis].map(encode_line);
    log_lane(&[2, a[0], a[1], b[0], b[1], k as u64, result.0.map_or(0,|s|s+1) as u64, result.1 as u64]);
    result
}

pub(crate) fn edges() {
    use GridLine::*;
    let mut s=BoxStyle::default();
    for k in [0, 1, 5, MAX_GRID_TRACKS] {
        let lines = [Auto, Line(i32::MIN), Line(-1), Line(0), Line(2), Line(i32::MAX), Span(0), Span(3), Span(u32::MAX)];
        for a in lines {
            for b in lines {
                s.grid_item.placement[0]=[a,b];
                resolve_lane_span(&s,0,k);
            }
        }
    }
    for (cursor,explicit,span,gap,tol,inf) in [
        (1,None,2,4,0,false),(0,Some(15),2,1,0,false),(3,None,3,4,1,true),
        (2,None,1,9,i64::MAX,false),(2,None,1,9,-1,false),(0,Some(0),1,-10,0,false),
        (3,None,1,0,4,false),(0,None,2,0,0,false),(1,None,1,0,0,true)
    ] {
        pick_lane(&[i64::MIN,7,i64::MAX,8],|_| true,cursor,explicit,span,gap,tol,inf);
    }
    pick_lane(&[24; 65],|t| t!=64,2,None,1,2,0,false);
}
