use crate::item::{kind_words, new_words, with_tree};
fn initial(ctx: &StepContext<'_>, input: &IntrinsicInput) -> Vec<u32> {
    let mut d = kind_words(&QuestionKind::Intrinsic(input.clone())).to_vec();
    let calc = ctx.tree.calc_table();
    d.extend(style_words(
        ctx.tree.style(ctx.node),
        [None; 2],
        None,
        calc,
        true,
    ));
    d.extend(calc_words(calc));
    d
}
fn event(
    ctx: &StepContext<'_>,
    c: &Container,
    child: Option<Option<NodeKey>>,
    resume: Option<NodeKey>,
    columns: bool,
) -> Vec<u32> {
    let tree = ctx.tree;
    let parent = tree.style(ctx.node);
    let n = resume.or(child.flatten()).unwrap_or(ctx.node);
    let s = tree.style(n);
    let (tag, x, y) = if resume.is_some() || columns {
        match child_answer(ctx) {
            FrameAnswer::Intrinsic(z) => (3, z.min_content.raw(), z.max_content.raw()),
            FrameAnswer::Layout(id) => ctx
                .arena
                .with(id, |f| (4, f.size.width.raw(), f.size.height.raw())),
        }
    } else {
        (
            match child {
                None => 0,
                Some(None) => 1,
                Some(Some(_)) => 2,
            },
            0,
            0,
        )
    };
    let mut d = vec![
        tag,
        n.index,
        n.generation,
        x as u32,
        y as u32,
        (s.leaf_sizing == LeafSizing::Intrinsic) as u32,
        tree.has_measured_leaf(n) as u32,
        (tree.hints(n).intrinsic_depends_on_block != 0) as u32,
        s.columns.as_deref().is_some_and(|v| v.count.is_some()) as u32,
        s.columns.as_deref().is_some_and(|v| v.width.is_some()) as u32,
        c.writing.mode as u32,
        c.writing.direction as u32,
    ];
    d.extend(with_tree(
        new_words(parent, s, c, tree.calc_table(), false),
        tree,
        n,
    ));
    d
}
