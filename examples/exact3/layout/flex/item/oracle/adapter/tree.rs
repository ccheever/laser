// Child identities and all three generation-qualified slots are borrowed.
// Track pairs have the same all-of interpretation as adjacent track entries.
fn track_words(t: &GridTrackSize, v: &mut Vec<u32>) {
    match t {
        GridTrackSize::Length(x) | GridTrackSize::FitContent(x) => v.extend(len_words(*x)),
        GridTrackSize::MinLength([x, y]) => {
            v.extend(len_words(*x));
            v.extend(len_words(*y));
        }
        GridTrackSize::MinMax(pair) => {
            track_words(&pair.0, v);
            track_words(&pair.1, v);
        }
        GridTrackSize::Fr(_) => v.extend([6, 0, 0, 0]),
        _ => v.extend([0; 4]),
    }
}
fn keyword_bits(k: FlexItemKeywords) -> u32 {
    k.preferred(0).map_or(0, |x| x as u32)
        | (k.preferred(1).map_or(0, |x| x as u32) << 2)
        | (k.basis().map_or(0, |x| x as u32) << 4)
}
fn tree_words(tree: &dyn LayoutTree, arena: &FragmentArena, n: NodeKey, s: &BoxStyle) -> Vec<u32> {
    let calc = tree.calc_table();
    let mut v = style_words(s, [None; 2], None, calc, false).to_vec();
    let deps = tree.deps(n);
    let gen = tree.natural_gen();
    let cache = |i| {
        gen.and_then(|g| arena.natural_flag(n, g, i))
            .map_or(0, |x| 1 + x as u32)
    };
    let mut tracks = Vec::new();
    for track in s.grid.rows.iter().chain(&s.grid_container.auto_tracks[1]) {
        track_words(track, &mut tracks);
    }
    let rows = calc_words(calc);
    v.extend([
        s.position as u32,
        s.float as u32,
        s.columns.is_some() as u32,
        keyword_bits(s.flex_item_keywords),
        len_words(s.flex_basis)[0],
        tree.has_measured_leaf(n) as u32,
        s.leaf_sizing.is_replaced() as u32,
        matches!(s.leaf_sizing, LeafSizing::Block { .. }) as u32,
        (tree.has_measured_leaf(n)
            && tree
                .leaf_source(n)
                .flatten()
                .is_some_and(|x| x.natural_block_is_final())) as u32,
        (!tree.text(n).is_empty()) as u32,
        tree.text_style(n).properties.is_some() as u32,
        ((deps.percentage[0] | deps.calc[0]) != 0) as u32,
        ((deps.percentage[1] | deps.calc[1]) != 0) as u32,
        s.grid_container.auto_repeat[1].is_some() as u32,
        tree.children(n).len() as u32,
        (tree.hints(n).unproven_natural_height != 0) as u32,
        gen.is_some() as u32,
        cache(0),
        cache(1),
        cache(2),
        rows.len() as u32,
        (tracks.len() / 4) as u32,
    ]);
    v.extend(rows);
    v.extend(tracks);
    v
}
fn frag_words(arena: &FragmentArena, id: FragmentId, target: U, style: &BoxStyle) -> Vec<u32> {
    let mut d = style_words(style, [None; 2], None, &CalcTable::default(), false).to_vec();
    arena.with(id, |f| {
        d.extend([
            target.raw() as u32,
            f.size.height.raw() as u32,
            f.size.width.raw() as u32,
            (f.proof != HeightProof::Unproved) as u32,
            f.out_of_flow.len() as u32,
            f.scroll.is_some() as u32,
        ])
    });
    d
}
