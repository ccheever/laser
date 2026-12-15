use crate::{
    document::{Element, Node},
    property::{Border, Extent, Length, Property as P, Size, Vertical},
};
use exact_layout::{
    Direction, Display, FloatSide, OverflowWrap, Position, TextAlign, WhiteSpace, WordBreak,
};
fn property(k: i32, value: i32) -> P {
    match (k, value) {
        (0, 0) => P::Display(Display::InlineBlock),
        (0, 1) => P::Display(Display::Contents),
        (1, 0) => P::Position(Position::Relative),
        (1, 1) => P::Position(Position::Absolute),
        (2, 0) => P::Direction(Direction::Ltr),
        (2, 1) => P::Direction(Direction::Rtl),
        (3, v) => P::Width(Size::Px(v.try_into().unwrap())),
        (4, v) => P::Width(Size::Units(v.try_into().unwrap())),
        (5, v) => P::Height(Size::Px(v.try_into().unwrap())),
        (6, v) => P::MarginTop(Length::Px(v.try_into().unwrap())),
        (7, v) => P::MarginRight(Length::Px(v.try_into().unwrap())),
        (8, v) => P::MarginBottom(Length::Px(v.try_into().unwrap())),
        (9, v) => P::MarginLeft(Length::Px(v.try_into().unwrap())),
        (10, v) => P::PaddingTop(Extent::Px(v.try_into().unwrap())),
        (11, v) => P::PaddingTop(Extent::Units(v.try_into().unwrap())),
        (12, v) => P::PaddingRight(Extent::Px(v.try_into().unwrap())),
        (13, v) => P::PaddingRight(Extent::Units(v.try_into().unwrap())),
        (14, v) => P::PaddingBottom(Extent::Px(v.try_into().unwrap())),
        (15, v) => P::PaddingLeft(Extent::Px(v.try_into().unwrap())),
        (16, v) => P::BorderTop(Border(v.try_into().unwrap())),
        (17, v) => P::BorderRight(Border(v.try_into().unwrap())),
        (18, v) => P::BorderBottom(Border(v.try_into().unwrap())),
        (19, v) => P::BorderLeft(Border(v.try_into().unwrap())),
        (20, v) => P::Top(Length::Px(v.try_into().unwrap())),
        (21, v) => P::Left(Length::Px(v.try_into().unwrap())),
        (22, 0) => P::Float(FloatSide::Left),
        (22, 1) => P::Float(FloatSide::Right),
        (23, v) => P::FontSize(v.try_into().unwrap()),
        (24, v) => P::LineHeight(v.try_into().unwrap()),
        (25, 0) => P::WhiteSpace(WhiteSpace::Normal),
        (25, 1) => P::WhiteSpace(WhiteSpace::Nowrap),
        (25, 2) => P::WhiteSpace(WhiteSpace::PreLine),
        (25, 3) => P::WhiteSpace(WhiteSpace::Pre),
        (25, 4) => P::WhiteSpace(WhiteSpace::PreWrap),
        (25, 5) => P::WhiteSpace(WhiteSpace::BreakSpaces),
        (26, 0) => P::TextAlign(TextAlign::Start),
        (26, 1) => P::TextAlign(TextAlign::End),
        (26, 2) => P::TextAlign(TextAlign::Center),
        (26, 3) => P::TextAlign(TextAlign::Justify),
        (27, 0) => P::OverflowWrap(OverflowWrap::Normal),
        (27, 1) => P::OverflowWrap(OverflowWrap::Anywhere),
        (27, 2) => P::OverflowWrap(OverflowWrap::BreakWord),
        (28, 0) => P::WordBreak(WordBreak::Normal),
        (28, 1) => P::WordBreak(WordBreak::BreakAll),
        (28, 2) => P::WordBreak(WordBreak::KeepAll),
        (28, 3) => P::WordBreak(WordBreak::BreakWord),
        (29, 0) => P::VerticalAlign(Vertical::Baseline),
        (29, 1) => P::VerticalAlign(Vertical::Sub),
        (29, 2) => P::VerticalAlign(Vertical::Super),
        (29, 3) => P::VerticalAlign(Vertical::Top),
        (29, 4) => P::VerticalAlign(Vertical::Bottom),
        (29, 5) => P::VerticalAlign(Vertical::Middle),
        (29, 6) => P::VerticalAlign(Vertical::TextTop),
        (29, 7) => P::VerticalAlign(Vertical::TextBottom),
        (30, v) => P::VerticalAlign(Vertical::Offset(v.try_into().unwrap())),
        (31, v) => P::VerticalAlign(Vertical::Percent(v.try_into().unwrap())),
        _ => panic!("invalid K property {k} {value}"),
    }
}
fn text(bytes: &[i32]) -> String {
    String::from_utf8(bytes.iter().map(|&b| b.try_into().unwrap()).collect()).unwrap()
}
fn decode(tape: &[i32], at: &mut usize, depth: i32) -> Node {
    let p = *at;
    assert_eq!(tape[p], depth);
    let element = match tape[p + 1] {
        0 => Element::Div,
        1 => Element::Span,
        _ => panic!("invalid element"),
    };
    let t = p + 4 + tape[p + 2] as usize;
    let mut n = Node {
        element,
        text: text(&tape[p + 4..t]),
        ..Node::default()
    };
    *at = t + 2 * tape[p + 3] as usize;
    for v in tape[t..*at].chunks_exact(2) {
        n.properties.push(property(v[0], v[1]));
    }
    while *at < tape.len() && tape[*at] == depth + 1 {
        n.children.push(decode(tape, at, depth + 1));
    }
    n
}
pub fn cases(id: u32) -> Vec<(String, Node)> {
    let mut w = [0; 512];
    let mut cases = Vec::new();
    for i in 0.. {
        let len = crate::lc_inline_abi::lc_inline_case(id, i, &mut w).unwrap();
        if len == 0 {
            break;
        }
        assert!(len > 0);
        let mut pos = w[1] as usize;
        let name = text(&w[3..pos]);
        let node = decode(&w[..len as usize], &mut pos, 0);
        assert_eq!(pos, len as usize);
        cases.push((name, node));
    }
    cases
}
pub fn span(text: &str) -> Node {
    let mut tape = vec![0; text.len() + 7];
    let n = crate::lc_inline_abi::lc_controls_inline_span(text.as_bytes(), &mut tape).unwrap();
    assert_eq!(n as usize, tape.len());
    let mut at = tape[1] as usize;
    decode(&tape, &mut at, 0)
}
