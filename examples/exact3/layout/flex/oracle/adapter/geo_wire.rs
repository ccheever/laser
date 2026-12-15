// The adapter only projects inputs and repacks outputs. All lengths keep
// raw authored bits, including non-finite values and comparison headers.
type StyleWords = [u32; 100];
type MetricWords = [u32; 33];
fn bits(x: [bool; 2]) -> u32 {
    x[0] as u32 | (x[1] as u32) << 1
}
fn raw(x: Option<U>) -> u32 {
    x.unwrap_or_default().raw() as u32
}
fn sides_words(x: LayoutSides) -> [u32; 4] {
    [x.top, x.right, x.bottom, x.left].map(|v| v.raw() as u32)
}
fn len_words(v: LengthValue) -> [u32; 4] {
    match v {
        LengthValue::Auto => [0; 4],
        LengthValue::Px(x) => [1, x.to_bits(), 0, 0],
        LengthValue::Percent(x) => [2, x.to_bits(), 0, 0],
        LengthValue::AuthoredPercent(p) => {
            let [a, b, c] = p.fx_words();
            [3, a, b, c]
        }
        LengthValue::Calc(id) => [4, id.0, 0, 0],
        LengthValue::Keyword(k) => [5, k as u32, 0, 0],
    }
}
fn calc_words(calc: &CalcTable) -> Vec<u32> {
    let mut data = Vec::new();
    for v in calc.fx_entries().0 {
        let (x, y) = (v.px.to_bits(), v.fraction.to_bits());
        data.extend([x as u32, (x >> 32) as u32, y as u32, (y >> 32) as u32]);
        data.extend(v.percent.fx_words());
    }
    data
}
fn style_words(
    s: &BoxStyle,
    basis: [Option<U>; 2],
    inline: Option<U>,
    calc: &CalcTable,
    include: bool,
) -> StyleWords {
    let mut d = [0; 100];
    let [w, h] = s
        .aspect_ratio
        .map(AspectRatio::fx_words)
        .unwrap_or_default();
    d[..16].copy_from_slice(&[
        s.writing.mode as u32,
        s.writing.direction as u32,
        s.box_sizing as u32,
        s.display as u32,
        s.flex_direction as u32,
        s.flex_wrap as u32,
        s.aspect_ratio.is_some() as u32,
        w,
        h,
        s.aspect_ratio_content_box as u32,
        s.overflow[0] as u32,
        s.overflow[1] as u32,
        s.trimmed_margins
            .into_iter()
            .enumerate()
            .fold(0, |mask, (i, b)| mask | ((b as u32) << i)),
        include as u32,
        0,
        calc.fx_entries().1 as u32,
    ]);
    d[16..20].copy_from_slice(&sides_words(s.border));
    d[20..24].copy_from_slice(&sides_words(s.scrollbar_gutter));
    for (target, v) in d[24..88].chunks_exact_mut(4).zip(
        s.padding
            .into_iter()
            .chain(s.margin)
            .chain(s.min_size)
            .chain(s.size)
            .chain(s.max_size)
            .chain(s.gap),
    ) {
        target.copy_from_slice(&len_words(v));
    }
    d[88..92].copy_from_slice(&[
        raw(basis[0]),
        raw(basis[1]),
        bits(basis.map(|v| v.is_some())) | (inline.is_some() as u32) << 2,
        raw(inline),
    ]);
    d
}
fn container_words(s: &BoxStyle, space: &ConstraintSpace, calc: &CalcTable) -> StyleWords {
    let mut d = style_words(s, space.percent_basis, space.percent_basis[0], calc, true);
    d[92] = bits(space.ignore_own_size);
    d[93] = bits(space.ignore_own_bounds);
    for i in 0..2 {
        if let Some((v, b)) = space.fixed[i] {
            d[94 + i] = v.raw() as u32;
            d[96] |= 1 << i;
            d[97] |= (b.0 as u32) << i;
        }
    }
    if let Available::Definite(v) = space.available[0] {
        d[98] = 1;
        d[99] = v.raw() as u32;
    }
    d
}
fn metric_words(m: &BoxMetrics) -> MetricWords {
    let mut dst = [0; 33];
    dst[..4].copy_from_slice(&sides_words(m.padding));
    dst[4..8].copy_from_slice(&sides_words(m.border));
    for i in 0..2 {
        dst[8 + i] = m.edges[i].raw() as u32;
        dst[10 + i] = m.min[i].raw() as u32;
        dst[12 + i] = raw(m.size[i]);
        dst[14 + i] = raw(m.max[i]);
        dst[18 + i] = m.ratio_edges[i].raw() as u32;
    }
    dst[16] = bits(m.size.map(|x| x.is_some()));
    dst[17] = bits(m.max.map(|x| x.is_some()));
    if let Some(r) = m.ratio {
        dst[20] = 1;
        dst[31..].copy_from_slice(&r.fx_words());
    }
    dst
}
fn state_words(c: &Container) -> MetricWords {
    let mut dst = metric_words(&c.metrics);
    dst[21..31].copy_from_slice(&[
        raw(c.inner[0]),
        raw(c.inner[1]),
        bits(c.inner.map(|x| x.is_some())),
        bits(c.definite),
        c.ratio_axis.map_or(0, |i| 1 << i),
        c.main as u32,
        bits(c.reverse),
        bits(c.flex_reverse),
        c.gap[0].raw() as u32,
        c.gap[1].raw() as u32,
    ]);
    dst
}
fn cross_words(s: &BoxStyle, item: &BoxStyle, a: usize) -> [u32; 8] {
    let [tag, word, _, _] = len_words(item.size[a]);
    let mask = item.margin.into_iter().enumerate().fold(0, |m, (i, x)| {
        m | ((matches!(x, LengthValue::Auto) as u32) << i)
    });
    [
        s.align_items as u32,
        item.align_self as u32,
        a as u32,
        item.writing.mode as u32,
        tag,
        word,
        item.flex_item_keywords.preferred(a).map_or(0, |x| x as u32),
        mask,
    ]
}
