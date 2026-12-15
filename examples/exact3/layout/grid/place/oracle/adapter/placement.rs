use gd_place as k;

fn extent_after(
    first: i64,
    end: i64,
    start: i64,
    span: i64,
    max: usize,
) -> Result<i64, LayoutRefusal> {
    let v = k::gd_extent_after(first, end, start, span, max.try_into().unwrap()).unwrap();
    match v.tag {
        1 => Ok(v.value),
        3 => Err(track_limit_for(v.value.try_into().unwrap())),
        _ => unreachable!(),
    }
}

fn line_wire(line: GridLine) -> (u32, i64) {
    match line {
        GridLine::Auto => (0, 0),
        GridLine::Line(n) => (1, n.into()),
        GridLine::Span(n) => (2, n.into()),
    }
}

fn placement([start, end]: [GridLine; 2], explicit: i64) -> (Option<i64>, i64) {
    let (a, x) = line_wire(start);
    let (b, y) = line_wire(end);
    let v = k::gd_in_flow_pair(explicit, a, x, b, y).unwrap();
    ((v.first_tag != 0).then_some(v.first), v.last)
}

impl Placement {
    pub fn positioned_lines(&self, axis: usize, [start, end]: [GridLine; 2]) -> [Option<i64>; 2] {
        let (a, x) = line_wire(start);
        let (b, y) = line_wire(end);
        let mut dst = [0; 2];
        let mask = k::gd_absolute_edges(
            self.explicit[axis], self.first[axis], self.end[axis], a, x, b, y, &mut dst,
        ).unwrap();
        core::array::from_fn(|i| (mask & (1 << i) != 0).then_some(dst[i] as i64))
    }
}
