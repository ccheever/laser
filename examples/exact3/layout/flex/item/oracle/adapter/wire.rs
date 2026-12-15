fn write_style(d: &mut [u32], s: &BoxStyle, calc: &CalcTable) {
    d[..100].copy_from_slice(&style_words(s, [None; 2], None, calc, false));
    d[100..104].copy_from_slice(&len_words(s.flex_basis));
    d[104..110].copy_from_slice(&[
        keyword_bits(s.flex_item_keywords),
        s.leaf_sizing.is_replaced() as u32,
        s.position as u32,
        s.flex_grow.to_bits(),
        s.flex_shrink.to_bits(),
        s.align_self as u32,
    ]);
    if let Some(x) = &s.flex_outset {
        d[110] = 1;
        d[111..115].copy_from_slice(&x.by.map(|u| u.raw() as u32));
        d[115] = x.fixed.raw() as u32;
    }
}
fn put_container(d: &mut [u32], c: &Container) {
    d[119] = c.writing.mode as u32;
    d[120] = c.writing.direction as u32;
    d[121..131].copy_from_slice(&state_words(c)[21..31]);
}
fn new_words(
    parent: &BoxStyle,
    s: &BoxStyle,
    c: &Container,
    calc: &CalcTable,
    empty: bool,
) -> Vec<u32> {
    let mut d = vec![0; 131];
    write_style(&mut d, s, calc);
    put_container(&mut d, c);
    d[116..119].copy_from_slice(&[
        parent.align_items as u32,
        parent.flex_wrap as u32,
        empty as u32,
    ]);
    d.extend(calc_words(calc));
    d
}
fn item_words(i: &Item) -> [u32; 55] {
    let mut v = [0; 55];
    v[..33].copy_from_slice(&metric_words(&i.metrics));
    v[33] = i.axis as u32;
    v[34..38].copy_from_slice(&i.margin.map(|x| x.raw() as u32));
    v[38..].copy_from_slice(&[
        i.auto
            .iter()
            .enumerate()
            .fold(0, |acc, (j, &b)| acc | ((b as u32) << j)),
        keyword_bits(i.keywords),
        i.align as u32,
        i.stretch as u32,
        i.single_line as u32,
        raw(i.base),
        i.basis_definite as u32,
        raw(i.minimum),
        i.deferred as u32,
        raw(i.cross),
        raw(i.cross_size_suggestion),
        i.natural.raw() as u32,
        i.baseline.raw() as u32,
        i.natural_cross as u32,
        i.relative as u32,
        i.clips_overflow as u32,
        i.base.is_some() as u32
            | (i.minimum.is_some() as u32) << 1
            | (i.cross.is_some() as u32) << 2
            | (i.cross_size_suggestion.is_some() as u32) << 3,
    ]);
    v
}
fn request(i: &Item, s: Option<&BoxStyle>, c: Option<&Container>, args: &[u32]) -> Vec<u32> {
    let mut d = vec![0; 186];
    if let Some(s) = s {
        write_style(&mut d, s, &CalcTable::default());
    }
    if let Some(c) = c {
        put_container(&mut d, c);
    }
    d[131..].copy_from_slice(&item_words(i));
    d.extend(args);
    d
}
fn size_args(offer: U, sizes: MinMaxSizes) -> [u32; 3] {
    [
        offer.raw() as u32,
        sizes.min_content.raw() as u32,
        sizes.max_content.raw() as u32,
    ]
}
fn baseline_args(writing: Writing, lines: Baselines) -> [u32; 4] {
    [
        writing.mode as u32,
        raw(lines.first),
        raw(lines.last),
        bits([lines.first.is_some(), lines.last.is_some()]),
    ]
}
fn answer_words(i: &Item, ctx: &StepContext<'_>, offer: Available, c: &Container) -> Vec<u32> {
    let mut args = match ctx.child.unwrap().unwrap() {
        FrameAnswer::Intrinsic(x) => [1, x.min_content.raw() as u32, x.max_content.raw() as u32, 0],
        FrameAnswer::Layout(id) => ctx.arena.with(id, |f| {
            [0, f.size.width.raw() as u32, f.size.height.raw() as u32, 0]
        }),
    };
    args[3] = (offer == Available::MinContent) as u32;
    request(i, Some(ctx.tree.style(i.node)), Some(c), &args)
}
