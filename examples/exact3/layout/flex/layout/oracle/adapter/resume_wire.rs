type Input = [u32; 64];
type Reply = [u32; 16];

fn column_request(c: &Container, s: &BoxStyle) -> Input {
    let mut d = [0; 64];
    d[..33].copy_from_slice(&state_words(c));
    d[33..39].copy_from_slice(&[
        s.writing.mode as u32,
        s.flex_direction as u32,
        s.flex_wrap as u32,
        s.overflow[0] as u32,
        s.overflow[1] as u32,
        s.justify_content as u32,
    ]);
    d
}
fn item_data(d: &mut [u32], s: &BoxStyle, p: &BoxStyle) {
    d[..11].copy_from_slice(&[
        s.display as u32,
        s.position as u32,
        s.order as u32,
        s.flex_grow.to_bits(),
        s.writing.mode as u32,
        s.writing.direction as u32,
        p.writing.mode as u32,
        p.writing.direction as u32,
        s.flex_outset.is_some() as u32,
        s.align_self as u32,
        p.align_items as u32,
    ]);
    for j in 0..4 {
        d[11 + j * 4..15 + j * 4].copy_from_slice(&len_words(s.margin[j]));
    }
}
fn item_request(s: &BoxStyle, p: &BoxStyle) -> Input {
    let mut d = [0; 64];
    item_data(&mut d, s, p);
    d
}
fn overflow_data(d: &mut [u32], f: &Fragment, s: &BoxStyle, c: &Container) {
    d[..15].copy_from_slice(&[
        s.writing.mode as u32,
        s.overflow[0] as u32,
        s.overflow[1] as u32,
        f.out_of_flow.len() as u32,
        f.provisional.is_some() as u32,
        f.proof as u32,
        f.size.width.raw() as u32,
        f.size.height.raw() as u32,
        f.overflow.x.raw() as u32,
        f.overflow.y.raw() as u32,
        f.overflow.width.raw() as u32,
        f.overflow.height.raw() as u32,
        c.metrics.padding.left.raw() as u32,
        c.metrics.border.left.raw() as u32,
        raw(c.inner[0]),
    ]);
}
fn overflow_request(f: &Fragment, s: &BoxStyle, x: U, c: &Container) -> Input {
    let mut d = [0; 64];
    overflow_data(&mut d, f, s, c);
    d[15] = x.raw() as u32;
    d
}
fn start_request(ctx: &ChildResume<'_>, c: &Container) -> Input {
    let mut d = [0; 64];
    d[..7].copy_from_slice(&[
        ctx.first as u32,
        ctx.end as u32,
        ctx.children.len() as u32,
        ctx.tree.children(ctx.node).len() as u32,
        c.metrics.padding.top.raw() as u32,
        c.metrics.border.top.raw() as u32,
        c.gap[1].raw() as u32,
    ]);
    if let Some(p) = ctx.first.checked_sub(1).and_then(|i| ctx.children.get(i)) {
        d[7] = p.offset.y.raw() as u32;
        d[8] = ctx.arena.with(p.fragment, |f| f.size.height.raw() as u32);
    }
    d
}
fn check_request(
    ctx: &StepContext<'_>,
    c: &Container,
    state: &[u32; 7],
    index: usize,
) -> (Input, Option<FragmentId>) {
    let mut d = [0; 64];
    d[..7].copy_from_slice(state);
    let Some(&key) = ctx.tree.children(ctx.node).get(index) else {
        return (d, None);
    };
    let s = ctx.tree.style(key);
    item_data(&mut d[7..], s, ctx.tree.style(ctx.node));
    let prev = ctx.previous_child(key);
    if let Some(id) = prev {
        d[34] = 1;
        ctx.arena.with(id, |f| overflow_data(&mut d[35..], f, s, c));
    }
    d[51] = c.inner[0].is_some() as u32;
    d[52] = key.index;
    d[53] = key.generation;
    (d, prev)
}
fn place_request(
    ctx: &StepContext<'_>,
    c: &Container,
    state: &[u32; 7],
    list: &ChildList,
    rows: &[Option<PlacedChild>],
    solved: &ChildList,
) -> (Input, [Option<PlacedChild>; 3]) {
    let mut d = [0; 64];
    d[..7].copy_from_slice(state);
    d[7..10].copy_from_slice(&[
        ctx.tree.children(ctx.node).len() as u32,
        list.len() as u32,
        c.gap[1].raw() as u32,
    ]);
    let i = state[3] as usize;
    let choices = [
        list.get(i).copied(),
        rows.get(i.wrapping_sub(state[0] as usize))
            .copied()
            .flatten(),
        solved.get(state[4] as usize).copied(),
    ];
    for (j, p) in choices.iter().enumerate() {
        if let Some(p) = p {
            d[10 + j * 4..14 + j * 4].copy_from_slice(&[
                1,
                p.offset.x.raw() as u32,
                p.offset.y.raw() as u32,
                ctx.arena.with(p.fragment, |f| f.size.height.raw() as u32),
            ]);
        }
    }
    (d, choices)
}
fn finish_request(ctx: &StepContext<'_>, c: &Container, list: &ChildList) -> Input {
    let mut d = [0; 64];
    d[..3].copy_from_slice(&[
        c.metrics.padding.top.raw() as u32,
        c.metrics.border.top.raw() as u32,
        c.metrics.edges[1].raw() as u32,
    ]);
    for (k, j) in [0, ctx.tree.children(ctx.node).len().wrapping_sub(1)]
        .into_iter()
        .enumerate()
    {
        if let Some(p) = list.get(j) {
            let (h, b) = ctx.arena.with(p.fragment, |f| {
                (f.size.height, [f.baselines.first, f.baselines.last][k])
            });
            d[3 + k * 5..8 + k * 5].copy_from_slice(&[
                1,
                p.offset.y.raw() as u32,
                h.raw() as u32,
                b.is_some() as u32,
                raw(b),
            ]);
        }
    }
    d
}
