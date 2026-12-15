fn keyword(v: u32) -> Option<IntrinsicSizeKeyword> {
    use IntrinsicSizeKeyword::*;
    [None, Some(MinContent), Some(MaxContent), Some(FitContent)][(v & 3) as usize]
}
fn unpack_item(node: NodeKey, final_id: Option<FragmentId>, v: &[u32]) -> Item {
    let mut keywords = FlexItemKeywords::default();
    keywords.set_preferred(0, keyword(v[39]));
    keywords.set_preferred(1, keyword(v[39] >> 2));
    keywords.set_basis(keyword(v[39] >> 4));
    let opt = |bit: u32, i: usize| (v[54] & bit != 0).then(|| u(v[i]));
    Item {
        node,
        final_id,
        keywords,
        metrics: BoxMetrics::read(v[..33].try_into().unwrap()),
        axis: v[33] as usize,
        margin: core::array::from_fn(|i| u(v[34 + i])),
        auto: core::array::from_fn(|i| v[38] & (1 << i) != 0),
        align: alignment(v[40]),
        stretch: v[41] != 0,
        single_line: v[42] != 0,
        base: opt(1, 43),
        basis_definite: v[44] != 0,
        minimum: opt(2, 45),
        deferred: v[46] != 0,
        cross: opt(4, 47),
        cross_size_suggestion: opt(8, 48),
        natural: u(v[49]),
        baseline: u(v[50]),
        natural_cross: v[51] != 0,
        relative: v[52] != 0,
        clips_overflow: v[53] != 0,
    }
}
fn unpack_available(tag: u32, value: u32) -> Available {
    [
        Available::MaxContent,
        Available::MinContent,
        Available::Definite(u(value)),
    ][tag as usize]
}
fn unpack_space(v: &[u32], writing: Writing, env: EnvRevision) -> ConstraintSpace {
    ConstraintSpace {
        writing,
        env,
        available: core::array::from_fn(|i| unpack_available(v[9 + i], v[11 + i])),
        fixed: core::array::from_fn(|i| {
            (v[7] & (1 << i) != 0).then(|| (u(v[5 + i]), Definite(v[8] & (1 << i) != 0)))
        }),
        percent_basis: core::array::from_fn(|i| (v[4] & (1 << i) != 0).then(|| u(v[2 + i]))),
        ignore_own_size: core::array::from_fn(|i| v[13] & (1 << i) != 0),
        ignore_own_bounds: core::array::from_fn(|i| v[14] & (1 << i) != 0),
        new_formatting_context: v[15] != 0,
        ..Default::default()
    }
}
fn unpack_input(
    v: &[u32],
    tree: &dyn LayoutTree,
    node: NodeKey,
    env: EnvRevision,
) -> IntrinsicInput {
    IntrinsicInput {
        writing: tree.style(node).writing,
        epoch: tree.epoch(node),
        env,
        percent_basis: core::array::from_fn(|i| (v[4] & (1 << i) != 0).then(|| u(v[2 + i]))),
        definite_block: (v[7] & 2 != 0).then(|| u(v[6])),
        ignore_preferred_inline_size: v[13] != 0,
        ignore_inline_bounds: v[14] != 0,
    }
}
fn unpack_question(
    v: &[u32],
    node: NodeKey,
    s: &BoxStyle,
    env: EnvRevision,
    tree: Option<&dyn LayoutTree>,
) -> Question {
    let kind = match v[0] {
        1 => QuestionKind::Measure(unpack_space(v, s.writing, env)),
        2 => QuestionKind::Layout(unpack_space(v, s.writing, env)),
        3 => QuestionKind::Intrinsic(unpack_input(v, tree.unwrap(), node, env)),
        _ => unreachable!(),
    };
    Question {
        node,
        solver: [Solver::Block, Solver::Flex, Solver::Grid, Solver::Table][v[1] as usize],
        kind,
    }
}
