// Lend one node, child list or row sequence at the index requested by K.
// Keep each direct sibling list contiguous and preserve source order.
fn tree_row_tag(t: &GridTrackSize, calc: &CalcTable, out: &mut Vec<u32>) {
    use GridTrackSize::*;
    let tag = match t {
        Auto => 0,
        MinContent => 1,
        MaxContent => 2,
        Length(v) => 3 | ((v.reads_basis(calc) as u32) << 8),
        Fr(_) => 4,
        FitContent(v) => 6 | ((v.reads_basis(calc) as u32) << 8),
        MinLength([a, b]) => {
            7 | ((a.reads_basis(calc) as u32) << 8) | ((b.reads_basis(calc) as u32) << 9)
        }
        MinMax(pair) => {
            out.push(5);
            tree_row_tag(&pair.0, calc, out);
            tree_row_tag(&pair.1, calc, out);
            return;
        }
    };
    out.push(tag);
}

fn length_tag(v: LengthValue) -> u32 {
    use LengthValue::*;
    match v {
        Auto => 0,
        Px(_) => 1,
        Percent(_) => 2,
        AuthoredPercent(_) => 3,
        Calc(_) => 4,
        Keyword(_) => 5,
    }
}

fn gd_request_walk(
    tree: &dyn LayoutTree,
    root: NodeKey,
    style: &BoxStyle,
    depth: u8,
    budget: u16,
    check_item: bool,
) -> u32 {
    if check_item {
        let answer = ffi::gd_hint_answer(
            length_tag(style.size[1]),
            (tree.hints(root).unproven_natural_height != 0) as u32,
            budget.into(),
        )
        .unwrap();
        if answer != 0 {
            return answer;
        }
    }
    let mut stack = [0u32; 197];
    let mut queue = vec![root];
    let mut nodes = vec![u32::MAX; 38];
    let mut rows = Vec::new();
    // At most 65 facts and one secondary request (rows or children) per node.
    let mut requests = 0;
    loop {
        let next = ffi::gd_natural_request(
            &nodes,
            &rows,
            depth.into(),
            budget.into(),
            check_item.into(),
            &mut stack,
        )
        .unwrap();
        if next < 256 {
            return next;
        }
        requests += 1;
        assert!(requests <= 130 && queue.len() <= 65);
        let idx = (next & 0xffff) as usize;
        let node = queue[idx];
        let s = if idx == 0 { style } else { tree.style(node) };
        let calc = tree.calc_table();
        let base = 38 * idx;
        match next >> 28 {
            4 => {
                nodes[base + 33] = queue.len() as u32;
                let children = tree.children(node);
                assert!(children.len() + queue.len() <= 65);
                queue.extend_from_slice(children);
                nodes.resize(queue.len() * 38, u32::MAX);
            }
            2 => {
                let tracks = rows.len();
                for t in s.grid.rows.iter().chain(&s.grid_container.auto_tracks[1]) {
                    tree_row_tag(t, calc, &mut rows);
                }
                nodes[base + 35] = tracks as u32;
                nodes[base + 36] = (rows.len() - tracks) as u32;
            }
            8 => {
                let resolve = |value| match resolve_length(value, None, calc) {
                    Ok(None) => (0, 0),
                    Ok(Some(x)) => (1, x.raw() as u32),
                    Err(_) => (2, 0),
                };
                let (size, raw) = resolve(s.size[1]);
                let (minimum, min_raw) = resolve(s.min_size[1]);
                let g = s.scrollbar_gutter;
                let d = tree.deps(node);
                let source = tree
                    .leaf_source(node)
                    .flatten()
                    .is_some_and(|x| x.natural_block_is_final());
                let words: [u32; 38] = [
                    s.display as u32,
                    s.position as u32,
                    s.float as u32,
                    s.writing.mode as u32,
                    s.aspect_ratio.is_some() as u32,
                    length_tag(s.size[0]),
                    length_tag(s.size[1]),
                    size,
                    raw,
                    minimum,
                    min_raw,
                    length_tag(s.max_size[1]),
                    s.overflow[0] as u32,
                    s.overflow[1] as u32,
                    g.top.raw() as u32,
                    g.right.raw() as u32,
                    g.bottom.raw() as u32,
                    g.left.raw() as u32,
                    s.columns.is_some() as u32,
                    s.grid_container.auto_repeat[1].is_some() as u32,
                    s.gap[1].reads_basis(calc) as u32,
                    (!tree.text(node).is_empty()) as u32,
                    tree.text_style(node).properties.is_some() as u32,
                    (d.percentage[1] != 0) as u32,
                    (d.calc[1] != 0) as u32,
                    (d.available_block != 0) as u32,
                    s.flex_wrap as u32,
                    s.flex_direction as u32,
                    length_tag(s.flex_basis),
                    tree.has_measured_leaf(node) as u32,
                    source as u32,
                    s.min_size[1].reads_basis(calc) as u32,
                    s.max_size[1].reads_basis(calc) as u32,
                    u32::MAX,
                    tree.children(node).len().try_into().unwrap_or(u32::MAX),
                    u32::MAX,
                    0,
                    (tree.hints(node).unproven_natural_height != 0) as u32,
                ];

                nodes[base..base + 38].copy_from_slice(&words);
            }
            _ => panic!("bad request {next}"),
        }
    }
}

pub(crate) fn natural_grid_item(tree: &dyn LayoutTree, node: NodeKey, s: &BoxStyle) -> bool {
    gd_request_walk(tree, node, s, 12, 64, true) & 1 != 0
}
fn natural_box(
    tree: &dyn LayoutTree,
    node: NodeKey,
    s: &BoxStyle,
    depth: u8,
    left: &mut u16,
) -> bool {
    let value = gd_request_walk(tree, node, s, depth, *left, false);
    *left = (value >> 1) as u16;
    value & 1 != 0
}
