// The public type exposes neither the private words nor a repr(C) layout.
// Transport its three named words without assuming a Rust memory layout.
fn parts(value: exact_layout::AuthoredPercentage) -> [u32; 3] {
    let debug = format!("{value:?}");
    let mut fields = debug.split(": ").skip(1).map(|field| {
        field
            .split([' ', ','])
            .next()
            .unwrap()
            .parse::<i64>()
            .unwrap() as u32
    });
    [
        fields.next().unwrap(),
        fields.next().unwrap(),
        fields.next().unwrap(),
    ]
}
use exact_layout::*;

fn length_words(v: LengthValue) -> [u32; 4] {
    match v {
        LengthValue::Auto => [0; 4],
        LengthValue::Px(n) => [1, n.to_bits(), 0, 0],
        LengthValue::Percent(n) => [2, n.to_bits(), 0, 0],
        LengthValue::AuthoredPercent(p) => {
            let [a, b, c] = parts(p);
            [3, a, b, c]
        }
        LengthValue::Calc(id) => [4, id.0, 0, 0],
        LengthValue::Keyword(k) => [5, k as u32, 0, 0],
    }
}

fn grid_words(list: &[GridTrackSize], words: &mut Vec<u32>) {
    use GridTrackSize::*;
    let mut pending: Vec<_> = list.iter().rev().collect();
    while let Some(t) = pending.pop() {
        match t {
            Auto => words.push(0),
            MinContent => words.push(1),
            MaxContent => words.push(2),
            Length(v) => {
                words.push(3);
                words.extend(length_words(*v));
            }
            Fr(x) => words.extend([4, x.to_bits()]),
            MinMax(pair) => {
                words.push(5);
                pending.extend([&pair.1, &pair.0]);
            }
            FitContent(v) => {
                words.push(6);
                words.extend(length_words(*v));
            }
            MinLength(pair) => {
                words.push(7);
                for v in pair {
                    words.extend(length_words(*v));
                }
            }
        }
    }
}

fn template_words(list: &[GridTrackSize], repeat: Option<&GridAutoRepeat>) -> Vec<u32> {
    let mut words = vec![list.len().try_into().unwrap(), 0, 0, 0, 0];
    grid_words(list, &mut words);
    words[4] = words.len().try_into().unwrap();
    if let Some(r) = repeat {
        words[1] = if r.fit { 2 } else { 1 };
        words[2] = r.at.try_into().unwrap_or(u32::MAX);
        words[3] = r.tracks.len().try_into().unwrap();
        grid_words(&r.tracks, &mut words);
    }
    words
}

fn alignment_words(v: GridAlignment) -> Vec<u32> {
    use GridAlignment::*;
    match v {
        Standard(a) => vec![0, a as u32],
        Safe(a) => vec![1, a as u32],
        SelfStart { safe } => vec![2, safe as u32],
        SelfEnd { safe } => vec![3, safe as u32],
        Left { safe } => vec![4, safe as u32],
        Right { safe } => vec![5, safe as u32],
    }
}

fn vertical_words(v: VerticalAlign) -> Vec<u32> {
    use VerticalAlign::*;
    match v {
        Baseline => vec![0],
        Sub => vec![1],
        Super => vec![2],
        Top => vec![3],
        TextTop => vec![4],
        Middle => vec![5],
        Bottom => vec![6],
        TextBottom => vec![7],
        Length(v) => {
            let mut f = vec![8];
            f.extend(length_words(v));
            f
        }
    }
}

struct Fields {
    boxes: Vec<u32>,
    text: Vec<u32>,
    data: Vec<u32>,
    ratio: String,
}

fn pack(b: &BoxStyle, t: &TextStyle) -> Fields {
    let mut boxes = Vec::new();
    let mut text = Vec::new();
    let mut data = Vec::new();
    let mut add = |bank: &mut Vec<u32>, v: &[u32]| {
        bank.push(data.len().try_into().unwrap());
        data.push(v.len().try_into().unwrap());
        data.extend_from_slice(v);
    };
    for x in [
        b.display as u32,
        b.position as u32,
        b.writing.direction as u32,
        b.writing.mode as u32,
        b.box_sizing as u32,
        b.float as u32,
        b.clear as u32,
    ] {
        add(&mut boxes, &[x]);
    }
    for v in b
        .size
        .into_iter()
        .chain(b.min_size)
        .chain(b.max_size)
        .chain(b.margin)
        .chain(b.padding)
    {
        add(&mut boxes, &length_words(v));
    }
    for v in [b.border.top, b.border.right, b.border.bottom, b.border.left] {
        add(&mut boxes, &[v.raw() as u32]);
    }
    for v in b.inset {
        add(&mut boxes, &length_words(v));
    }
    for x in [
        b.overflow[0] as u32,
        b.overflow[1] as u32,
        b.flex_direction as u32,
        b.flex_wrap as u32,
        b.flex_grow.to_bits(),
        b.flex_shrink.to_bits(),
    ] {
        add(&mut boxes, &[x]);
    }
    add(&mut boxes, &length_words(b.flex_basis));
    for x in [
        b.order as u32,
        b.justify_content as u32,
        b.align_items as u32,
    ] {
        add(&mut boxes, &[x]);
    }
    let grid = &b.grid_container;
    add(&mut boxes, &alignment_words(grid.align_items));
    add(&mut boxes, &[b.align_self as u32]);
    add(&mut boxes, &alignment_words(b.grid_item.align_self));
    add(&mut boxes, &[b.align_content as u32]);
    add(&mut boxes, &alignment_words(grid.justify_items));
    add(&mut boxes, &alignment_words(b.grid_item.justify_self));
    for v in b.gap {
        add(&mut boxes, &length_words(v));
    }
    let ratio = b.aspect_ratio.map(|r| format!("{r:?}")).unwrap_or_default();
    add(&mut boxes, &[]);
    for (axis, list) in [&b.grid.columns, &b.grid.rows].into_iter().enumerate() {
        add(
            &mut boxes,
            &template_words(list, grid.auto_repeat[axis].as_ref()),
        );
    }
    for list in &grid.auto_tracks {
        add(&mut boxes, &template_words(list, None));
    }
    add(
        &mut boxes,
        &[grid.auto_flow.axis as u32, grid.auto_flow.packing as u32],
    );
    for line in b.grid_item.placement.into_iter().flatten() {
        add(
            &mut boxes,
            &match line {
                GridLine::Auto => [0, 0],
                GridLine::Line(x) => [1, x as u32],
                GridLine::Span(n) => [2, n],
            },
        );
    }
    for x in [
        t.unicode_bidi as u32,
        t.font.size.to_bits(),
        t.font.weight as u32,
    ] {
        add(&mut text, &[x]);
    }
    add(
        &mut text,
        &match t.used_line_height() {
            None => [0, 0],
            Some(u) => [1, u.raw() as u32],
        },
    );
    for x in [
        t.white_space as u32,
        t.text_align as u32,
        t.overflow_wrap as u32,
        t.word_break as u32,
        t.text_wrap as u32,
        t.letter_spacing.raw() as u32,
        t.word_spacing.raw() as u32,
        t.line_break as u32,
        t.word_break as u32,
        t.overflow_wrap as u32,
    ] {
        add(&mut text, &[x]);
    }
    add(&mut text, &vertical_words(t.vertical_align));
    Fields {
        boxes,
        text,
        data,
        ratio,
    }
}
