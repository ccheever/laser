fn patch_input(
    tree: &dyn LayoutTree,
    kids: &[NodeKey],
    ncols: usize,
    dense: bool,
    dirty: &[usize],
    mut a: Vec<i64>,
) -> Vec<i64> {
    a.clear();
    a.reserve_exact(2 + 11 * kids.len());
    a.extend([ncols as i64, dense as i64]);
    for (i, &node) in kids.iter().enumerate() {
        let s = tree.style(node);
        a.extend([
            (s.display == Display::None) as i64,
            s.order as i64,
            dirty.contains(&i) as i64,
        ]);
        for pair in &s.grid_item.placement {
            for line in pair {
                a.extend(match line {
                    GridLine::Auto => [0, 0],
                    GridLine::Line(n) => [1, *n as i64],
                    GridLine::Span(n) => [2, *n as i64],
                });
            }
        }
    }
    a
}
