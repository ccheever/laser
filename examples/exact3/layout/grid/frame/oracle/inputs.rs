fn raw(v: LayoutUnit) -> i64 {
    v.raw() as i64
}
fn opt(v: Option<LayoutUnit>) -> i64 {
    v.map_or(2147483648, raw)
}
fn bl(v: Option<((usize, usize), LayoutUnit)>) -> [i64; 4] {
    v.map_or([0; 4], |((r, c), b)| [1, r as i64, c as i64, raw(b)])
}
fn projection(
    f: &GridFrame,
    index: usize,
    sz: LayoutSize,
    lines: Baselines,
    style: &BoxStyle,
) -> [i64; 40] {
    let mut a = [0; 40];
    let g = &f.laid_out[index].geometry;
    let item = f.item(index);
    let w = f.geometry.as_ref().unwrap().writing;
    let child = logical_size(w, sz);
    let parent = f.logical_size();
    let row = f.range(item, 1);
    let col = f.range(item, 0);
    a[..12].copy_from_slice(&[
        w.mode as i64,
        w.direction as i64,
        raw(parent[0]),
        raw(parent[1]),
        raw(child[0]),
        raw(child[1]),
        (w.mode.is_vertical() != style.writing.mode.is_vertical()) as i64,
        opt(lines.first),
        opt(lines.last),
        row.start as i64,
        row.end as i64,
        col.start as i64,
    ]);
    a[12..16].copy_from_slice(&bl(f.baselines.first));
    a[16..20].copy_from_slice(&bl(f.baselines.last));
    for axis in 0..2 {
        let range = f.range(item, axis);
        let base = g.baseline(w, axis, child[axis], lines);
        let (b, end) = base.unwrap_or_default();
        let shared = if end {
            f.baselines.shared_last[axis].get(&range.end.saturating_sub(1))
        } else {
            f.baselines.shared[axis].get(&range.start)
        };
        let p = 20 + axis * 10;
        a[p..p + 10].copy_from_slice(&[
            g.offset(axis, child[axis]),
            base.is_some() as i64,
            end as i64,
            raw(b),
            shared.is_some() as i64,
            shared.copied().unwrap_or_default(),
            g.origin[axis],
            raw(g.size[axis]),
            raw(g.margin[axis][0].unwrap_or_default()),
            raw(g.margin[axis][1].unwrap_or_default()),
        ]);
    }
    a
}
fn publication(f: &GridFrame) -> [i64; 16] {
    let g = f.geometry.as_ref().unwrap();
    let size = f.logical_size();
    let [x, y] = [0, 1].map(|i| f.axes[i].as_ref().and_then(AxisSizing::track_span));
    let [x0, x1] = x.unwrap_or_default();
    let [y0, y1] = y.unwrap_or_default();
    [
        g.writing.mode as i64,
        g.writing.direction as i64,
        raw(size[0]),
        raw(size[1]),
        g.definite_block as i64,
        opt(g.basis[1]),
        raw(f.axes[1].as_ref().unwrap().inner),
        f.measured_block as i64,
        x.is_some() as i64,
        y.is_some() as i64,
        x0,
        x1,
        y0,
        y1,
        raw(g.start[0]),
        raw(g.start[1]),
    ]
}
