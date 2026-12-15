fn abs_sides(v: LayoutSides) -> [u32; 4] {
    [v.top, v.right, v.bottom, v.left].map(|v| v.raw() as u32)
}
fn abs_rect(r: LayoutRect) -> [u32; 4] {
    [r.x, r.y, r.width, r.height].map(|v| v.raw() as u32)
}
fn abs_bounds(bounds: &ScrollContent) -> [u32; 8] {
    let s = bounds.fx_bounds();
    core::array::from_fn(|i| (s[i / 2] >> (32 * (i % 2))) as u32)
}
fn abs_input(
    tree: &dyn LayoutTree,
    ch: NodeKey,
    info: &NodeInfo<'_>,
    parent: &BoxStyle,
    size: LayoutSize,
    border: LayoutSides,
    cold: &ColdContext<'_>,
    count: usize,
    bounds: &ScrollContent,
) -> Vec<u32> {
    let c = tree.calc_table();
    let s = info.style;
    let mut d = style_words(s, [None; 2], None, c, false).to_vec();
    for len in s.inset {
        d.extend(len_words(len));
    }
    d.extend([
        s.position as u32,
        info.children.len() as u32,
        info.has_leaf as u32,
        size.width.raw() as u32,
        size.height.raw() as u32,
    ]);
    d.extend(abs_sides(border));
    d.extend([
        cold.recording_obs() as u32,
        count as u32,
        cold.has_patched(ch) as u32,
        cold.prev.is_some() as u32,
    ]);
    d.extend_from_slice(&style_words(parent, [None; 2], None, c, false)[..24]);
    d.extend(abs_bounds(bounds));
    assert_eq!(d.len(), 161);
    d.extend(calc_words(c));
    d
}
fn abs_measure(v: &mut [u32; 29], i: usize, r: Option<(U, U, U, Option<U>)>) {
    let j = 11 + i * 6;
    if let Some((min, max, h, b)) = r {
        v[j..j + 6].copy_from_slice(&[
            1,
            min.raw() as u32,
            max.raw() as u32,
            h.raw() as u32,
            raw(b),
            b.is_some() as u32,
        ]);
    } else {
        v[j] = 2;
    }
}
fn abs_answer(v: &mut [u32; 29], size: [U; 2], ov: LayoutRect, empty: bool, run: Option<u64>) {
    v[3] = size[0].raw() as u32;
    v[4] = size[1].raw() as u32;
    v[5..9].copy_from_slice(&abs_rect(ov));
    v[9] = empty as u32;
    v[10] = run.is_some_and(|x| x != 0) as u32;
}
fn abs_parent(
    s: &BoxStyle,
    space: &ConstraintSpace,
    tree: &dyn LayoutTree,
    n: usize,
    cold: &ColdContext<'_>,
    key: bool,
) -> Vec<u32> {
    let calc = tree.calc_table();
    let mut d = container_words(s, space, calc).to_vec();
    d.extend([n as u32, cold.recording_obs() as u32, 0, key as u32]);
    d.resize(112, 0);
    d.extend(calc_words(calc));
    d
}
