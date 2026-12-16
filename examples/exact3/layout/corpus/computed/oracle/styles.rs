fn record_styles() {
    use crate::{document::Node, property::Property};
    use GridTrackSize::*;
    let mut seen = std::collections::BTreeSet::new();
    let mut emit = |b: &BoxStyle, t: &TextStyle| {
        let bank = pack(b, t);
        let mut offsets = Vec::new();
        let mut cursor = 0;
        while cursor < bank.data.len() {
            offsets.push(cursor);
            cursor += bank.data[cursor] as usize + 1;
        }
        let mut boxes = offsets[..57].iter();
        let mut texts = offsets[57..].iter();
        for (row, value) in engine(b, t).into_iter().enumerate() {
            let at = *(if row == 4 || row >= 58 {
                texts.next()
            } else {
                boxes.next()
            })
            .unwrap() as usize;
            let f = &bank.data[at + 1..][..bank.data[at] as usize];
            let debug = if row == 48 { bank.ratio.as_str() } else { "" };
            if seen.insert((row, f.to_vec(), debug.to_owned())) {
                println!("{}", serde_json::json!(["field", row, f, debug, value]));
            }
        }
        assert!(boxes.next().is_none() && texts.next().is_none());
    };
    let mut b = BoxStyle::default();
    let mut t = TextStyle::default();
    emit(&b, &t);
    for p in Property::samples() {
        if p.has_engine_projection() {
            let (s, text) =
                Node::default()
                    .with(p)
                    .computed(Default::default(), &t, Display::Block);
            emit(&s, &text);
        }
    }
    for p in [1, 29, 100, 65535] {
        emit(&written_percentage(p), &t);
        emit(&binary_fraction_percentage(p), &t);
    }
    b.grid.columns = vec![
        Auto,
        MinMax(Box::new((
            MinContent,
            MinMax(Box::new((MaxContent, Fr(2.5)))),
        ))),
        FitContent(LengthValue::Percent(0.125)),
        MinLength([LengthValue::Px(-1.5), LengthValue::Calc(CalcId(u32::MAX))]),
    ];
    b.grid.rows = vec![Length(LengthValue::AuthoredPercent(
        "0.001".parse().unwrap(),
    ))];
    b.grid_container.auto_tracks[0] = b.grid.columns.clone();
    b.grid_container.auto_tracks[1] = b.grid.rows.clone();
    b.grid_container.auto_flow = GridAutoFlow {
        axis: GridFlowAxis::Column,
        packing: GridPacking::Dense,
    };
    b.order = i32::MIN;
    b.grid_item.placement = [
        [GridLine::Line(i32::MIN), GridLine::Span(u32::MAX)],
        [GridLine::Line(-1), GridLine::Auto],
    ];
    b.grid_item.justify_self = GridAlignment::Right { safe: true };
    b.grid_item.align_self = GridAlignment::SelfStart { safe: false };
    b.grid_container.justify_items = GridAlignment::Left { safe: false };
    b.grid_container.align_items = GridAlignment::SelfEnd { safe: true };
    t.vertical_align = VerticalAlign::Length(LengthValue::Px(4.5));
    t.letter_spacing = LayoutUnit::from_raw(-45);
    t.word_spacing = LayoutUnit::from_raw(50);
    t.font.weight = 900;
    t.line_height = Some(LayoutUnit::from_raw(345));
    t.text_wrap = TextWrap::Balance;
    t.unicode_bidi = UnicodeBidi::IsolateOverride;
    t.line_break = LineBreak::Anywhere;
    emit(&b, &t);
    for (i, k) in [
        SizeKeyword::MinContent,
        SizeKeyword::MaxContent,
        SizeKeyword::FitContent,
        SizeKeyword::Stretch,
        SizeKeyword::Content,
    ]
    .into_iter()
    .enumerate()
    {
        b.size = [LengthValue::Keyword(k), LengthValue::Calc(CalcId(437))];
        b.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: [0, 1, 3, 4, usize::MAX][i],
            fit: i % 2 == 0,
            tracks: vec![Auto, Fr(5.25)],
        });
        b.grid_container.auto_repeat[1] = Some(GridAutoRepeat {
            at: i,
            fit: false,
            tracks: vec![],
        });
        b.grid_item.align_self = GridAlignment::Safe(AlignSelf::LastBaseline);
        b.aspect_ratio = Some(AspectRatio::new([1.0, 1.1, 1e-8, -2.5, 1e20][i], 1.25));
        emit(&b, &t);
    }
    for (number, font) in [
        (1.25, 16.0),
        (0.25, 17.375),
        (-1.2345, 23.625),
        (f32::INFINITY, 2.0),
        (f32::NEG_INFINITY, 2.0),
        (f32::INFINITY, 0.0),
        (f32::NAN, 1.0),
        (-0.0, 18.0),
        (f32::MAX, f32::MAX),
    ] {
        t.font.size = font;
        t.properties_mut().line_height_number = Some(number);
        emit(&b, &t);
    }
}
