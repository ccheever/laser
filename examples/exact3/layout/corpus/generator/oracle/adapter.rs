use crate::{
    document::{Element, Node},
    lc_gen as k, property as p,
};
use exact_layout as l;
use std::num::{NonZeroU8, NonZeroU16};
fn extent(t: i32, a: i32) -> p::Extent {
    match t {
        1 => p::Extent::Px(a as u16),
        2 => p::Extent::Units(a as u16),
        3 => p::Extent::Percent(a as u16),
        _ => unreachable!(),
    }
}
fn floor(t: i32, a: i32) -> p::Floor {
    match t {
        0 => p::Floor::Auto,
        1 => p::Floor::MinContent,
        2 => p::Floor::MaxContent,
        _ => p::Floor::Length(extent(t - 2, a)),
    }
}
fn breadth(t: i32, a: i32) -> p::Breadth {
    if t == 6 {
        p::Breadth::fr(a as u16)
    } else {
        p::Breadth::Floor(floor(t, a))
    }
}
fn tracks(x: &[i32]) -> Vec<p::Track> {
    x.chunks_exact(5)
        .map(|v| match v[0] {
            0 => p::Track::Breadth(breadth(v[1], v[2])),
            1 => p::Track::MinMax(floor(v[1], v[2]), breadth(v[3], v[4])),
            2 => p::Track::FitContent(extent(v[1] - 2, v[2])),
            _ => unreachable!(),
        })
        .collect()
}
fn nonempty<T>(v: Vec<T>) -> p::NonEmpty<T> {
    let mut it = v.into_iter();
    p::NonEmpty(it.next().unwrap(), it.collect())
}
fn template(t: i32, a: i32, x: &[i32]) -> p::Template {
    if t == 0 {
        return p::Template::Tracks(tracks(x));
    }
    let (before, rest) = x[2..].split_at(5 * x[0] as usize);
    let (body, after) = rest.split_at(5 * x[1] as usize);
    if t == 1 {
        return p::Template::Repeat {
            before: tracks(before),
            count: NonZeroU8::new(a as u8).unwrap(),
            tracks: nonempty(tracks(body)),
            after: tracks(after),
        };
    }
    let lengths = |slice: &[i32]| {
        slice
            .chunks_exact(5)
            .map(|row| extent(row[1] - 2, row[2]))
            .collect()
    };
    p::Template::AutoRepeat {
        before: lengths(before),
        fit: a != 0,
        tracks: nonempty(lengths(body)),
        after: lengths(after),
    }
}
fn justify(t: i32, a: i32, b: i32) -> p::Justify {
    use p::Place::*;
    match t {
        0 => p::Justify::Normal,
        1 => p::Justify::Stretch,
        2 => p::Justify::Baseline,
        3 => p::Justify::Position {
            place: [
                Start, End, Center, FlexStart, FlexEnd, SelfStart, SelfEnd, Left, Right,
            ][a as usize],
            safe: b != 0,
        },
        _ => unreachable!(),
    }
}
fn literal(x: &[i32]) -> &'static str {
    for s in [
        "vertical",
        "-webkit-box",
        "[first] 20px [middle] 44px [last] 10px",
        "middle",
        "'head head side' 'main foot foot'",
        "head",
        "side",
        "main",
        "foot",
        "last",
    ] {
        if s.bytes().map(i32::from).eq(x.iter().copied()) {
            return s;
        }
    }
    unreachable!("unknown fixed string {x:?}")
}
fn unpack(key: i32, t: i32, a: i32, b: i32, x: &[i32]) -> p::Property {
    use p::Property as P;
    match key {
        0 => P::Display({
            use l::Display::*;
            [
                Inline,
                None,
                Block,
                FlowRoot,
                InlineBlock,
                Flex,
                InlineFlex,
                Grid,
                InlineGrid,
                GridLanes,
                InlineGridLanes,
                Table,
                TableRow,
                TableCell,
                Contents,
            ][t as usize]
        }),
        1 => P::Position({
            use l::Position::*;
            [Static, Relative, Absolute, Fixed, Sticky][t as usize]
        }),
        2 => P::WritingMode({
            use l::WritingMode::*;
            [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][t as usize]
        }),
        3 => P::Direction({
            use l::Direction::*;
            [Ltr, Rtl][t as usize]
        }),
        4 => P::BoxSizing({
            use l::BoxSizing::*;
            [ContentBox, BorderBox][t as usize]
        }),
        5 => P::Width({
            use p::Size::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        6 => P::Height({
            use p::Size::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        7 => P::MinWidth({
            use p::Size::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        8 => P::MinHeight({
            use p::Size::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        9 => P::MaxWidth(if t == 0 {
            p::Maximum::None
        } else {
            p::Maximum::Length(extent(t, a))
        }),
        10 => P::MaxHeight(if t == 0 {
            p::Maximum::None
        } else {
            p::Maximum::Length(extent(t, a))
        }),
        11 => P::MarginTop({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        12 => P::MarginRight({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        13 => P::MarginBottom({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        14 => P::MarginLeft({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        15 => P::PaddingTop(extent(t, a)),
        16 => P::PaddingRight(extent(t, a)),
        17 => P::PaddingBottom(extent(t, a)),
        18 => P::PaddingLeft(extent(t, a)),
        19 => P::BorderTop(p::Border(a as u16)),
        20 => P::BorderRight(p::Border(a as u16)),
        21 => P::BorderBottom(p::Border(a as u16)),
        22 => P::BorderLeft(p::Border(a as u16)),
        23 => P::Top({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        24 => P::Right({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        25 => P::Bottom({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        26 => P::Left({
            use p::Length::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        27 => P::Overflow({
            use l::Overflow::*;
            [Visible, Hidden, Clip, Scroll, Auto][t as usize]
        }),
        28 => P::OverflowX({
            use l::Overflow::*;
            [Visible, Hidden, Clip, Scroll, Auto][t as usize]
        }),
        29 => P::OverflowY({
            use l::Overflow::*;
            [Visible, Hidden, Clip, Scroll, Auto][t as usize]
        }),
        30 => P::Float({
            use l::FloatSide::*;
            [None, Left, Right, InlineStart, InlineEnd][t as usize]
        }),
        31 => P::Clear({
            use l::ClearSide::*;
            [None, Left, Right, Both, InlineStart, InlineEnd][t as usize]
        }),
        32 => P::FlexDirection({
            use l::FlexDirection::*;
            [Row, RowReverse, Column, ColumnReverse][t as usize]
        }),
        33 => P::FlexWrap({
            use l::FlexWrap::*;
            [Nowrap, Wrap, WrapReverse][t as usize]
        }),
        34 => P::FlexGrow(p::Factor(a as u16)),
        35 => P::FlexShrink(p::Factor(a as u16)),
        36 => P::FlexBasis({
            use p::Size::*;
            [Auto, Px(a as _), Units(a as _), Percent(a as _)][t as usize]
        }),
        37 => P::Order(a),
        38 => P::JustifyContent({
            use l::JustifyContent::*;
            [
                Normal,
                FlexStart,
                FlexEnd,
                Start,
                End,
                Center,
                SpaceBetween,
                SpaceAround,
                SpaceEvenly,
                Stretch,
            ][t as usize]
        }),
        39 => P::AlignItems({
            use l::AlignItems::*;
            [
                Normal,
                Stretch,
                Start,
                End,
                FlexStart,
                FlexEnd,
                Center,
                Baseline,
                LastBaseline,
            ][t as usize]
        }),
        40 => P::AlignSelf({
            use l::AlignSelf::*;
            [
                Auto,
                Normal,
                Stretch,
                Start,
                End,
                FlexStart,
                FlexEnd,
                Center,
                Baseline,
                LastBaseline,
            ][t as usize]
        }),
        41 => P::AlignContent({
            use l::AlignContent::*;
            [
                Normal,
                Stretch,
                Start,
                End,
                FlexStart,
                FlexEnd,
                Center,
                SpaceBetween,
                SpaceAround,
                SpaceEvenly,
                Baseline,
                LastBaseline,
            ][t as usize]
        }),
        42 => P::JustifyItems(justify(t, a, b)),
        43 => P::JustifySelf(if t == 4 {
            p::JustifySelf::Auto
        } else {
            p::JustifySelf::Justify(justify(t, a, b))
        }),
        44 => P::ColumnGap(extent(t, a)),
        45 => P::ColumnCount(p::ColumnCount(NonZeroU8::new(a as u8).unwrap())),
        46 => P::ColumnWidth(NonZeroU16::new(a as u16).unwrap()),
        47 => P::Columns(p::Columns(
            NonZeroU16::new(a as u16),
            NonZeroU8::new(b as u8).map(p::ColumnCount),
        )),
        48 => P::ColumnFill({
            use p::ColumnFill::*;
            [Auto, Balance][t as usize]
        }),
        49 => P::ColumnSpan({
            use p::ColumnSpan::*;
            [None, All][t as usize]
        }),
        50 => P::ColumnRule(p::ColumnRule(NonZeroU8::new(a as u8).unwrap())),
        51 => P::BreakBefore({
            use p::BreakBetween::*;
            [Auto, Avoid, AvoidColumn, Column][t as usize]
        }),
        52 => P::BreakAfter({
            use p::BreakBetween::*;
            [Auto, Avoid, AvoidColumn, Column][t as usize]
        }),
        53 => P::BreakInside({
            use p::BreakInside::*;
            [Auto, Avoid, AvoidColumn][t as usize]
        }),
        54 => P::Orphans(p::ColumnCount(NonZeroU8::new(a as u8).unwrap())),
        55 => P::Widows(p::ColumnCount(NonZeroU8::new(a as u8).unwrap())),
        56 => P::DecorationBreak({
            use p::DecorationBreak::*;
            [Slice, Clone][t as usize]
        }),
        57 => P::RowGap(extent(t, a)),
        58 => P::AspectRatio(p::Ratio::new(a as u16, b as u16)),
        59 => P::GridColumns(template(t, a, x)),
        60 => P::GridRows(template(t, a, x)),
        61 => P::GridAutoColumns(nonempty(tracks(x))),
        62 => P::GridAutoRows(nonempty(tracks(x))),
        63 => P::GridAutoFlow(l::GridAutoFlow {
            axis: [l::GridFlowAxis::Row, l::GridFlowAxis::Column][t as usize],
            packing: [l::GridPacking::Sparse, l::GridPacking::Dense][a as usize],
        }),
        64 => P::GridColumnStart(match t {
            0 => p::Line::Auto,
            1 => p::Line::line(a as i16),
            2 => p::Line::span(a as u16),
            _ => unreachable!(),
        }),
        65 => P::GridColumnEnd(match t {
            0 => p::Line::Auto,
            1 => p::Line::line(a as i16),
            2 => p::Line::span(a as u16),
            _ => unreachable!(),
        }),
        66 => P::GridRowStart(match t {
            0 => p::Line::Auto,
            1 => p::Line::line(a as i16),
            2 => p::Line::span(a as u16),
            _ => unreachable!(),
        }),
        67 => P::GridRowEnd(match t {
            0 => p::Line::Auto,
            1 => p::Line::line(a as i16),
            2 => p::Line::span(a as u16),
            _ => unreachable!(),
        }),
        68 => P::Clamp(NonZeroU8::new(a as u8).unwrap()),
        69 => P::LegacyClamp(NonZeroU8::new(a as u8).unwrap()),
        70 => P::LegacyVertical(literal(x)),
        71 => P::LegacyBox(literal(x)),
        72 => P::NamedColumns(literal(x)),
        73 => P::NamedColumn(literal(x)),
        74 => P::NamedColumnEnd(literal(x)),
        75 => P::NamedAreas(literal(x)),
        76 => P::NamedArea(literal(x)),
        77 => P::MathWidth(p::LengthMath(a as u8, b as u16)),
        78 => P::FontSize(a as u16),
        79 => P::LineHeight(a as u16),
        80 => P::WhiteSpace({
            use l::WhiteSpace::*;
            [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces][t as usize]
        }),
        81 => P::TextAlign({
            use l::TextAlign::*;
            [Start, End, Left, Right, Center, Justify][t as usize]
        }),
        82 => P::OverflowWrap({
            use l::OverflowWrap::*;
            [Normal, BreakWord, Anywhere][t as usize]
        }),
        83 => P::WordBreak({
            use l::WordBreak::*;
            [Normal, BreakAll, KeepAll, BreakWord][t as usize]
        }),
        84 => P::VerticalAlign({
            use p::Vertical::*;
            [
                Baseline,
                Sub,
                Super,
                Top,
                TextTop,
                Middle,
                Bottom,
                TextBottom,
                Offset(a as i16),
                Percent(a as i16),
            ][t as usize]
        }),
        85 => P::TextWrap({
            use l::TextWrap::*;
            [Wrap, Nowrap, Balance][t as usize]
        }),
        _ => unreachable!("unknown kind {key}"),
    }
}
fn read(row: &[i32], at: &mut usize) -> Node {
    let d = row[*at];
    let element = match row[*at + 1] {
        0 => Element::Div,
        1 => Element::Span,
        2 => Element::Button,
        3 => Element::image(row[*at + 2] as u16, row[*at + 3] as u16),
        #[cfg(test)]
        4 if row[*at + 2] == -1 => Element::Svg(None),
        #[cfg(test)]
        4 => Element::Svg(Some([row[*at + 2] as u16, row[*at + 3] as u16])),
        #[cfg(test)]
        5 => Element::EmptyImage,
        _ => unreachable!(),
    };
    let n = row[*at + 4] as usize;
    *at += 5;
    let text = String::from_utf8(row[*at..*at + n].iter().map(|&x| x as u8).collect()).unwrap();
    *at += n;
    let mut properties = vec![];
    while row[*at] != -1 {
        let v = &row[*at..];
        let size = v[4] as usize;
        properties.push(unpack(v[0], v[1], v[2], v[3], &v[5..5 + size]));
        *at += 5 + size;
    }
    *at += 1;
    let mut children = vec![];
    while *at < row.len() && row[*at] == d + 1 {
        children.push(read(row, at));
    }
    Node {
        element,
        text,
        properties,
        children,
        ..Node::default()
    }
}
pub fn generate(seed: u64) -> Node {
    let mut w = vec![0; 1024];
    let mut dst = vec![0; 1024];
    loop {
        let n = k::lc_generate_generate(seed, &mut w, &mut dst).unwrap();
        if n == -1 {
            w.resize(w.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert_ne!(n, -2, "seed belongs to a declared range");
        let mut at = 0;
        let node = read(&dst[..usize::try_from(n).unwrap()], &mut at);
        assert_eq!(at, n as usize);
        return node;
    }
}

// Rust lends disposable buffers. The K entry chooses the seed interval,
// produces all three keys and publishes counts only for a complete set.
#[cfg(test)]
pub fn variety(corpus: crate::ranges::Corpus, set: crate::ranges::Set) -> [usize; 3] {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|&x| x == corpus)
        .unwrap() as u32;
    let mut words = 8192;
    let mut capacity = 1024 * 1024;
    let mut slots = 16384;
    let mut counts = [u32::MAX; 3];
    loop {
        let status = k::lc_generate_population(
            id,
            set as u32,
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words],
            &mut vec![0; words * 4],
            &mut vec![0; capacity],
            &mut vec![0; slots],
            &mut vec![0; slots],
            &mut vec![0; slots],
            &mut counts,
        )
        .unwrap();
        match status {
            0 => return counts.map(|v| v as usize),
            -1 => words *= 2,
            -3 => capacity *= 2,
            -4 => slots *= 2,
            _ => panic!("invalid K variety result {status}"),
        }
    }
}

pub fn family_text(f: crate::generate::Family) -> String {
    let mut name = [0; 64];
    let len = usize::try_from(k::lc_generate_family_name(f as u32, &mut name).unwrap()).unwrap();
    String::from_utf8(name[..len].to_vec()).unwrap()
}

pub fn family(seed: u64) -> crate::generate::Family {
    use crate::generate::Family::*;
    let values = [
        Block,
        Flex,
        Grid,
        Positioned,
        Mixed,
        Text,
        Wrapping,
        Inline,
        Floats,
        Scroll,
        Margins,
        Sizing,
        Replaced,
        Deep,
        Columns,
        LineClamp,
        ButtonContent,
        GridStyle,
        LengthMath,
    ];
    *values
        .get(k::lc_generate_family(seed).unwrap() as usize)
        .expect("seed belongs to a declared range")
}

pub fn refusal(f: crate::generate::Family) -> Option<&'static str> {
    static NAMES: [std::sync::OnceLock<String>; 19] = [const { std::sync::OnceLock::new() }; 19];
    let name = NAMES[f as usize].get_or_init(|| {
        let mut buf = [0; 64];
        let n = usize::try_from(k::lc_generate_refusal(f as u32, &mut buf).unwrap()).unwrap();
        String::from_utf8(buf[..n].to_vec()).unwrap()
    });
    (!name.is_empty()).then_some(name.as_str())
}

pub fn strata(f: crate::generate::Family) -> &'static [&'static str] {
    static LABELS: [std::sync::OnceLock<Vec<String>>; 19] =
        [const { std::sync::OnceLock::new() }; 19];
    static VIEWS: [std::sync::OnceLock<Vec<&'static str>>; 19] =
        [const { std::sync::OnceLock::new() }; 19];
    let labels = LABELS[f as usize].get_or_init(|| {
        (0..k::lc_generate_strata(f as u32).unwrap())
            .map(|slot| {
                let mut buf = [0; 128];
                let len =
                    usize::try_from(k::lc_generate_label_at(f as u32, slot, &mut buf).unwrap())
                        .unwrap();
                String::from_utf8(buf[..len].to_vec()).unwrap()
            })
            .collect()
    });
    VIEWS[f as usize].get_or_init(|| labels.iter().map(String::as_str).collect())
}

pub fn stratum(seed: u64) -> Option<&'static str> {
    let f = family(seed);
    strata(f)
        .get(k::lc_generate_scenario(seed).unwrap() as usize)
        .copied()
}
