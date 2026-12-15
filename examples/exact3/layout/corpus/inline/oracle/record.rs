use crate::{
    document::{Element, Node},
    property::{Border, Extent, Length, Property as P, Size, Vertical},
};
use exact_layout::{
    Direction, Display, FloatSide, OverflowWrap, Position, TextAlign, WhiteSpace, WordBreak,
};
fn property(p: &P) -> [i32; 2] {
    match p {
        P::Display(Display::InlineBlock) => [0, 0],
        P::Display(Display::Contents) => [0, 1],
        P::Position(Position::Relative) => [1, 0],
        P::Position(Position::Absolute) => [1, 1],
        P::Direction(Direction::Ltr) => [2, 0],
        P::Direction(Direction::Rtl) => [2, 1],
        P::Width(Size::Px(v)) => [3, i32::from(*v)],
        P::Width(Size::Units(v)) => [4, i32::from(*v)],
        P::Height(Size::Px(v)) => [5, i32::from(*v)],
        P::MarginTop(Length::Px(v)) => [6, i32::from(*v)],
        P::MarginRight(Length::Px(v)) => [7, i32::from(*v)],
        P::MarginBottom(Length::Px(v)) => [8, i32::from(*v)],
        P::MarginLeft(Length::Px(v)) => [9, i32::from(*v)],
        P::PaddingTop(Extent::Px(v)) => [10, i32::from(*v)],
        P::PaddingTop(Extent::Units(v)) => [11, i32::from(*v)],
        P::PaddingRight(Extent::Px(v)) => [12, i32::from(*v)],
        P::PaddingRight(Extent::Units(v)) => [13, i32::from(*v)],
        P::PaddingBottom(Extent::Px(v)) => [14, i32::from(*v)],
        P::PaddingLeft(Extent::Px(v)) => [15, i32::from(*v)],
        P::BorderTop(Border(v)) => [16, i32::from(*v)],
        P::BorderRight(Border(v)) => [17, i32::from(*v)],
        P::BorderBottom(Border(v)) => [18, i32::from(*v)],
        P::BorderLeft(Border(v)) => [19, i32::from(*v)],
        P::Top(Length::Px(v)) => [20, i32::from(*v)],
        P::Left(Length::Px(v)) => [21, i32::from(*v)],
        P::Float(FloatSide::Left) => [22, 0],
        P::Float(FloatSide::Right) => [22, 1],
        P::FontSize(v) => [23, i32::from(*v)],
        P::LineHeight(v) => [24, i32::from(*v)],
        P::WhiteSpace(WhiteSpace::Normal) => [25, 0],
        P::WhiteSpace(WhiteSpace::Nowrap) => [25, 1],
        P::WhiteSpace(WhiteSpace::PreLine) => [25, 2],
        P::WhiteSpace(WhiteSpace::Pre) => [25, 3],
        P::WhiteSpace(WhiteSpace::PreWrap) => [25, 4],
        P::WhiteSpace(WhiteSpace::BreakSpaces) => [25, 5],
        P::TextAlign(TextAlign::Start) => [26, 0],
        P::TextAlign(TextAlign::End) => [26, 1],
        P::TextAlign(TextAlign::Center) => [26, 2],
        P::TextAlign(TextAlign::Justify) => [26, 3],
        P::OverflowWrap(OverflowWrap::Normal) => [27, 0],
        P::OverflowWrap(OverflowWrap::Anywhere) => [27, 1],
        P::OverflowWrap(OverflowWrap::BreakWord) => [27, 2],
        P::WordBreak(WordBreak::Normal) => [28, 0],
        P::WordBreak(WordBreak::BreakAll) => [28, 1],
        P::WordBreak(WordBreak::KeepAll) => [28, 2],
        P::WordBreak(WordBreak::BreakWord) => [28, 3],
        P::VerticalAlign(Vertical::Baseline) => [29, 0],
        P::VerticalAlign(Vertical::Sub) => [29, 1],
        P::VerticalAlign(Vertical::Super) => [29, 2],
        P::VerticalAlign(Vertical::Top) => [29, 3],
        P::VerticalAlign(Vertical::Bottom) => [29, 4],
        P::VerticalAlign(Vertical::Middle) => [29, 5],
        P::VerticalAlign(Vertical::TextTop) => [29, 6],
        P::VerticalAlign(Vertical::TextBottom) => [29, 7],
        P::VerticalAlign(Vertical::Offset(v)) => [30, i32::from(*v)],
        P::VerticalAlign(Vertical::Percent(v)) => [31, i32::from(*v)],
        other => panic!("unsupported {other:?}"),
    }
}
fn visit(n: &Node, d: i32, w: &mut Vec<i32>) {
    let t = match n.element {
        Element::Div => 0,
        Element::Span => 1,
        _ => panic!(),
    };
    w[2] = w.len() as i32;
    w.extend([d, t, n.text.len() as i32, n.properties.len() as i32]);
    w.extend(n.text.bytes().map(i32::from));
    for p in &n.properties {
        w.extend(property(p));
    }
    for c in &n.children {
        visit(c, d + 1, w);
    }
}
#[test]
fn lc_original_cases() {
    use super::*;
    use std::io::Write;
    let mut file = std::fs::File::create(std::env::var("LC_CASES").unwrap()).unwrap();
    let mut digests = std::fs::File::create(std::env::var("LC_DIGESTS").unwrap()).unwrap();
    let mut columns = std::fs::File::create(std::env::var("LC_COLUMNS").unwrap()).unwrap();
    for (group, cases) in [
        inline::pieces(),
        justify_spaces::controls(),
        leading::controls(),
        leading::mixed(Direction::Rtl),
        bidi_wrap::controls(),
        bidi_pieces::controls(),
        trailing_space::controls(),
        vertical_align::controls(),
        wrapping::pre_wrap(),
        wrapping::justify(),
        wrapping::long_words(),
        wrapping::last_space(),
        repairs::controls(),
        paragraph_edges::lc_cases(false),
        paragraph_edges::lc_cases(true),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, (name, node)) in cases.into_iter().enumerate() {
            if i == 0 && matches!(group, 0 | 13 | 14) {
                let family = match group {
                    13 => paragraph_edges::FAMILY,
                    14 => paragraph_edges::PLACES,
                    _ => "inline-pieces",
                };
                let (page, extra): (&str, &[u8]) = if group == 0 {
                    (
                        include_str!("../browser.mjs"),
                        crate::scroll_hosts::OBSERVATION.as_bytes(),
                    )
                } else {
                    (
                        include_str!("../paragraph-page.mjs"),
                        include_bytes!("../../data/flow-square.ttf"),
                    )
                };
                writeln!(
                    digests,
                    "{}",
                    serde_json::json!([
                        family,
                        page,
                        extra,
                        node.browser_html(),
                        inline::control_digest(family, &node)
                    ])
                )
                .unwrap();
            }
            writeln!(
                columns,
                "{}",
                serde_json::json!([group, i, exchange(&name, &node)])
            )
            .unwrap();
            let mut tape = vec![0, 3 + name.len() as i32, 0];
            tape.extend(name.bytes().map(i32::from));
            visit(&node, 0, &mut tape);
            tape[0] = tape.len() as i32;
            writeln!(file, "{}", serde_json::json!([group, i, tape])).unwrap();
        }
    }
}
