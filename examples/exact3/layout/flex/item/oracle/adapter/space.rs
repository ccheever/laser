fn available_words(a: Available) -> [u32; 2] {
    match a {
        Available::MaxContent => [0, 0],
        Available::MinContent => [1, 0],
        Available::Definite(x) => [2, x.raw() as u32],
    }
}
fn space_words(s: &ConstraintSpace) -> [u32; 18] {
    let mut v = [0; 18];
    for i in 0..2 {
        if let Some(u) = s.percent_basis[i] {
            v[2 + i] = u.raw() as u32;
            v[4] |= 1 << i;
        }
        if let Some((u, b)) = s.fixed[i] {
            v[5 + i] = u.raw() as u32;
            v[7] |= 1 << i;
            v[8] |= (b.0 as u32) << i;
        }
        let [tag, x] = available_words(s.available[i]);
        v[9 + i] = tag;
        v[11 + i] = x;
    }
    v[13] = bits(s.ignore_own_size);
    v[14] = bits(s.ignore_own_bounds);
    v[15] = s.new_formatting_context as u32;
    v
}
fn kind_words(kind: &QuestionKind) -> [u32; 18] {
    match kind {
        QuestionKind::Intrinsic(x) => {
            let mut v = [0; 18];
            v[0] = 3;
            v[2] = raw(x.percent_basis[0]);
            v[3] = raw(x.percent_basis[1]);
            v[4] = bits(x.percent_basis.map(|p| p.is_some()));
            v[6] = raw(x.definite_block);
            v[7] = (x.definite_block.is_some() as u32) << 1;
            v[8] = v[7];
            v[13] = x.ignore_preferred_inline_size as u32;
            v[14] = x.ignore_inline_bounds as u32;
            v
        }
        QuestionKind::Measure(s) | QuestionKind::Layout(s) => {
            let mut v = space_words(s);
            v[0] = if matches!(kind, QuestionKind::Measure(_)) {
                1
            } else {
                2
            };
            v
        }
    }
}
fn with_tree(mut d: Vec<u32>, tree: &dyn LayoutTree, n: NodeKey) -> Vec<u32> {
    let deps = tree.deps(n);
    let s = tree.style(n);
    d[92..99].copy_from_slice(&[
        (deps.available_block != 0) as u32,
        (deps.percentage[0] != 0) as u32,
        (deps.percentage[1] != 0) as u32,
        (deps.calc[0] != 0) as u32,
        (deps.calc[1] != 0) as u32,
        s.aspect_ratio.is_some() as u32,
        s.flex_direction as u32,
    ]);
    d
}
fn input_request(tree: &dyn LayoutTree, n: NodeKey, space: &ConstraintSpace) -> Vec<u32> {
    let mut d = vec![0; 186];
    d.extend(space_words(space));
    with_tree(d, tree, n)
}
fn layout_args(main: U, stretch: Option<(U, bool)>, measure: bool, floor: bool) -> [u32; 6] {
    [
        main.raw() as u32,
        stretch.is_some() as u32,
        raw(stretch.map(|s| s.0)),
        stretch.is_some_and(|s| s.1) as u32,
        measure as u32,
        floor as u32,
    ]
}
fn wrap_request(
    i: &Item,
    s: &BoxStyle,
    c: &Container,
    tree: &dyn LayoutTree,
    parent: &ConstraintSpace,
    kind: &QuestionKind,
) -> Vec<u32> {
    let mut d = request(i, Some(s), Some(c), &kind_words(kind));
    d.push(available_words(parent.available[0])[0]);
    with_tree(d, tree, i.node)
}
