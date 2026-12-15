use super::{Align, CalcExpr, Direction, Display, FlexDirection, InsetLength, StyleValue as V};
pub(super) fn words(value: V) -> [u32; 4] {
    match value {
        V::Length(a) => [1, a as u32, 0, 0],
        V::Percent(a) => [2, a as u32, 0, 0],
        V::Auto => [3, 0, 0, 0],
        V::Color(a) => [4, a, 0, 0],
        V::Display(a) => [5, a as u32, 0, 0],
        V::FlexDirection(a) => [6, a as u32, 0, 0],
        V::Align(a) => [7, a as u32, 0, 0],
        V::Direction(a) => [8, a as u32, 0, 0],
        V::Calc(a) => [9, a.length as u32, a.basis_points as u32, 0],
        V::Keyword(a) => [12, a.into(), 0, 0],
        V::Factor(a) => [13, a, 0, 0],
        V::NamedFont(a) => [14, a.into(), 0, 0],
        V::HeadingWeight => [15, 0, 0, 0],
        V::Em(a) => [16, a, 0, 0],
        V::Points(a) => [17, a, 0, 0],
        V::ColorRole(a) => [18, a.into(), 0, 0],
        V::ColorPair([a, b]) => [19, a, b, 0],
        V::GridColumns(a) => [20, a, 0, 0],
        V::Integer(a) => [21, a, 0, 0],
        V::Inset(a) => [22, a.edge.into(), a.adjustment as u32, 0],
        V::Ratio([a, b]) => [23, a, b, 0],
        V::AutoRatio([a, b]) => [24, a, b, 0],
        V::Math(a) => [25, a, 0, 0],
        V::Rem(a) => [26, a, 0, 0],
        V::GridPlacement([a, b]) => [27, a, b, 0],
        V::CappedFont(a, b) => [28, a.into(), b, 0],
        V::LengthRamp(a) => [29, a.into(), 0, 0],
        V::ControllerMargin(a) => [30, a as u32, 0, 0],
        V::MathPx(a, b) => {
            let n = u64::from_le_bytes(b);
            [31, a.into(), n as u32, (n >> 32) as u32]
        }
        V::Hairline => [32, 0, 0, 0],
    }
}
pub(super) fn value([tag, a, b, c]: [u32; 4]) -> V {
    match tag {
        1 => V::Length(a as i32),
        2 => V::Percent(a as i32),
        3 => V::Auto,
        4 => V::Color(a),
        5 => V::Display([Display::Block, Display::Flex, Display::None, Display::Grid][a as usize]),
        6 => V::FlexDirection([FlexDirection::Row, FlexDirection::Column][a as usize]),
        7 => V::Align(
            [
                Align::Start,
                Align::Center,
                Align::End,
                Align::Stretch,
                Align::FlexStart,
                Align::FlexEnd,
                Align::Baseline,
            ][a as usize],
        ),
        8 => V::Direction([Direction::Ltr, Direction::Rtl][a as usize]),
        9 => V::Calc(CalcExpr {
            length: a as i32,
            basis_points: b as i32,
        }),
        12 => V::Keyword(a as u16),
        13 => V::Factor(a),
        14 => V::NamedFont(a as u16),
        15 => V::HeadingWeight,
        16 => V::Em(a),
        17 => V::Points(a),
        18 => V::ColorRole(a as u8),
        19 => V::ColorPair([a, b]),
        20 => V::GridColumns(a),
        21 => V::Integer(a),
        22 => V::Inset(InsetLength {
            edge: a as u8,
            adjustment: b as i32,
        }),
        23 => V::Ratio([a, b]),
        24 => V::AutoRatio([a, b]),
        25 => V::Math(a),
        26 => V::Rem(a),
        27 => V::GridPlacement([a, b]),
        28 => V::CappedFont(a as u16, b),
        29 => V::LengthRamp(a as u8),
        30 => V::ControllerMargin(a as i32),
        31 => V::MathPx(a as u16, (u64::from(c) << 32 | u64::from(b)).to_le_bytes()),
        32 => V::Hairline,
        _ => unreachable!(),
    }
}
