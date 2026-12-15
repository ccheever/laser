fn grid_words(a: GridAlignment) -> [u32; 3] {
    match a {
        GridAlignment::Standard(v) => [0, v as u32, 0],
        GridAlignment::Safe(v) => [1, v as u32, 1],
        GridAlignment::SelfStart { safe } => [2, 0, safe as u32],
        GridAlignment::SelfEnd { safe } => [3, 0, safe as u32],
        GridAlignment::Left { safe } => [4, 0, safe as u32],
        GridAlignment::Right { safe } => [5, 0, safe as u32],
    }
}
fn box_words(cb: PositioningContainer) -> [u32; 6] {
    let mut d = [0; 6];
    d[..4].copy_from_slice(&position_box(cb.padding_box));
    d[4] = cb.writing.mode as u32;
    d[5] = cb.writing.direction as u32;
    d
}
fn abs_words(
    e: OutOfFlow,
    cb: PositioningContainer,
    cl: LayoutSides,
    tree: &dyn LayoutTree,
) -> Vec<u32> {
    let s = tree.style(e.node);
    let calc = tree.calc_table();
    let mut d = container_words(s, &ConstraintSpace::default(), calc).to_vec();
    for i in s.inset {
        d.extend(len_words(i));
    }
    d.extend(grid_words(s.grid_item.justify_self));
    d.extend(grid_words(s.grid_item.align_self));
    d.extend([
        s.align_self as u32,
        s.inset_credit as u32,
        s.leaf_sizing.is_replaced() as u32,
    ]);
    d.extend(position_sides(cl));
    d.extend(box_words(cb));
    d.extend(box_words(e.containing_block.unwrap_or_default()));
    d.extend([
        e.containing_block.is_some() as u32,
        e.static_position.x.raw() as u32,
        e.static_position.y.raw() as u32,
        e.static_writing.mode as u32,
        e.static_writing.direction as u32,
        e.static_rect.is_some() as u32,
    ]);
    if let Some(r) = e.static_rect {
        d.extend([
            r.size.width.raw() as u32,
            r.size.height.raw() as u32,
            r.align[0] as u32,
            r.align[1] as u32,
        ]);
    } else {
        d.extend([0; 4]);
    }
    let deps = tree.deps(e.node);
    let hints = tree.hints(e.node);
    d.extend([
        ((deps.percentage[0] | deps.calc[0]) != 0) as u32,
        ((deps.percentage[1] | deps.calc[1]) != 0) as u32,
        hints.node_no_own_inline_basis() as u32,
        hints.node_fixed_px_inline() as u32,
    ]);
    assert_eq!(d.len(), 155);
    d.resize(175, 0);
    d.extend(calc_words(calc));
    d
}
fn abs_answer(d: &mut [u32], ctx: &StepContext<'_>, state: &[u32; 24]) -> Option<FragmentId> {
    d[155] = state[18];
    d[158..175].copy_from_slice(&state[1..18]);
    match d[155] {
        1 => {
            let FrameAnswer::Intrinsic(v) = ctx.child.unwrap().unwrap() else {
                unreachable!()
            };
            d[156] = v.min_content.raw() as u32;
            d[157] = v.max_content.raw() as u32;
            None
        }
        2 => {
            let FrameAnswer::Layout(id) = ctx.child.unwrap().unwrap() else {
                unreachable!()
            };
            let s = ctx.arena.with(id, |f| f.size);
            d[156] = s.width.raw() as u32;
            d[157] = s.height.raw() as u32;
            Some(id)
        }
        _ => None,
    }
}
